#!/usr/bin/env python3
"""Build the static Skarve documentation and interactive benchmark site for GitHub Pages.

Zero external Python dependencies (stdlib only). Produces:
  - <output>/index.html          Landing page (quickstart, install, performance visual, doc links)
  - <output>/benchmarks/         Interactive SOTA benchmark explorer (from benchmarks/sota/results/dashboard.html)
  - <output>/docs/*.html         Rendered documentation pages with sidebar navigation & search
  - <output>/assets/...          Brand SVGs and performance charts
"""
from __future__ import annotations

import argparse
import html
import json
import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO_URL = "https://github.com/FlorentCf/skarve"
VERSION = "0.6.0"

DOC_GROUPS = [
    (
        "Start Here",
        [
            ("getting-started.md", "Getting Started"),
            ("INSTALL.md", "Installation"),
            ("zonal-stats.md", "Zonal Statistics"),
            ("performance.md", "How Fast Skarve Is"),
        ],
    ),
    (
        "Ecosystem & Formats",
        [
            ("duckdb-interop.md", "DuckDB 1.5+ / 2.0+ & GeoArrow"),
            ("geoparquet-examples.md", "GeoParquet 2.0 Examples"),
            ("geoparquet-architecture.md", "GeoParquet Architecture"),
            ("geoparquet-benchmarks.md", "GeoParquet Benchmarks"),
            ("sources-and-caching.md", "Rasters, Buckets & Caching"),
        ],
    ),
    (
        "Languages & CLI",
        [
            ("python.md", "Python"),
            ("node.md", "Node.js / TypeScript"),
            ("rust.md", "Rust"),
            ("cli.md", "Command Line"),
            ("api.md", "Protocol & API Overview"),
        ],
    ),
    (
        "Scale & SKV",
        [
            ("batch.md", "Batch Execution (cleave)"),
            ("skv.md", "SKV Snapshots"),
            ("skv-format-v0.md", "SKV v0 Format Spec"),
            ("skv-workflows.md", "SKV Workflows"),
            ("source-windows.md", "Source Windows & HTTP Limits"),
        ],
    ),
    (
        "Correctness & Contracts",
        [
            ("NUMERICS.md", "Numerical Contracts"),
            ("polygons.md", "Polygons & Reprojection"),
            ("coordinate-systems.md", "Coordinate Systems"),
            ("limitations.md", "Limitations & Scope"),
            ("backends.md", "Backends & exactextract"),
            ("REGISTRY_PACKAGES.md", "Registry Packages"),
        ],
    ),
]


def slugify(text: str) -> str:
    plain = re.sub(r"`([^`]*)`", r"\1", text)
    plain = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", plain)
    plain = re.sub(r"[*_~]", "", plain).strip().lower()
    plain = re.sub(r"[^a-z0-9\s-]", "", plain)
    return re.sub(r"[\s-]+", "-", plain).strip("-")


def rewrite_href(href: str, known_docs: set[str]) -> str:
    if href.startswith(("http://", "https://", "mailto:", "#")):
        return href
    path_part, sep, frag = href.partition("#")
    suffix = f"#{frag}" if sep else ""
    clean = path_part.lstrip("./")
    if clean.startswith("docs/"):
        clean = clean[len("docs/") :]
    if clean in known_docs:
        return clean[:-3] + ".html" + suffix
    if path_part.startswith("../"):
        rel = path_part[3:]
        return f"{REPO_URL}/blob/main/{rel}{suffix}"
    if path_part.endswith(".md"):
        return f"{REPO_URL}/blob/main/docs/{path_part}{suffix}"
    return f"{REPO_URL}/blob/main/docs/{path_part}{suffix}"


def render_inline(text: str, known_docs: set[str]) -> str:
    tokens: list[str] = []

    def stash(html_frag: str) -> str:
        idx = len(tokens)
        tokens.append(html_frag)
        return f"\x00T{idx}\x00"

    # Inline code first so markdown inside backticks stays literal
    def repl_code(m: re.Match[str]) -> str:
        return stash(f"<code>{html.escape(m.group(1))}</code>")

    text = re.sub(r"`([^`]+)`", repl_code, text)

    # Images
    def repl_img(m: re.Match[str]) -> str:
        alt = html.escape(m.group(1))
        src = html.escape(rewrite_href(m.group(2), known_docs))
        return stash(f'<img src="{src}" alt="{alt}">')

    text = re.sub(r"!\[([^\]]*)\]\(([^)]+)\)", repl_img, text)

    # Links
    def repl_link(m: re.Match[str]) -> str:
        label_raw = m.group(1)
        href = rewrite_href(m.group(2), known_docs)
        inner = render_inline_formatting(html.escape(label_raw))
        # Restore any stashed code tokens inside link label
        inner = restore_tokens(inner, tokens)
        target = ' target="_blank" rel="noopener"' if href.startswith(("http://", "https://")) else ""
        return stash(f'<a href="{html.escape(href)}"{target}>{inner}</a>')

    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", repl_link, text)

    escaped = html.escape(text)
    escaped = render_inline_formatting(escaped)
    return restore_tokens(escaped, tokens)


def render_inline_formatting(escaped: str) -> str:
    escaped = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", escaped)
    escaped = re.sub(r"(?<!\w)\*([^*]+)\*(?!\w)", r"<em>\1</em>", escaped)
    return escaped


def restore_tokens(text: str, tokens: list[str]) -> str:
    def sub(m: re.Match[str]) -> str:
        return tokens[int(m.group(1))]

    # Two passes in case a link contained code
    for _ in range(2):
        text = re.sub(r"\x00T(\d+)\x00", sub, text)
    return text


def is_table_sep(line: str) -> bool:
    s = line.strip()
    if "|" not in s:
        return False
    cells = [c.strip() for c in s.strip("|").split("|")]
    return bool(cells) and all(re.fullmatch(r":?-{2,}:?", c) for c in cells)


def split_table_row(line: str) -> list[str]:
    s = line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|"):
        s = s[:-1]
    return [c.strip() for c in s.split("|")]


def markdown_to_html(md: str, known_docs: set[str]) -> tuple[str, str, list[tuple[int, str, str]]]:
    lines = md.splitlines()
    out: list[str] = []
    toc: list[tuple[int, str, str]] = []
    title = "Skarve Documentation"
    i = 0
    n = len(lines)

    while i < n:
        line = lines[i]
        stripped = line.strip()

        if not stripped:
            i += 1
            continue

        # Fenced code block
        fence = re.match(r"^(`{3,}|~{3,})(.*)$", stripped)
        if fence:
            marker = fence.group(1)
            lang = fence.group(2).strip().split()[0] if fence.group(2).strip() else ""
            code_lines: list[str] = []
            i += 1
            while i < n and not lines[i].strip().startswith(marker):
                code_lines.append(lines[i])
                i += 1
            i += 1
            cls = f' class="lang-{html.escape(lang)}"' if lang else ""
            out.append(f"<pre><code{cls}>{html.escape(chr(10).join(code_lines))}</code></pre>")
            continue

        # Horizontal rule
        if re.fullmatch(r"(-{3,}|\*{3,}|_{3,})", stripped):
            out.append("<hr>")
            i += 1
            continue

        # Headings
        hm = re.match(r"^(#{1,6})\s+(.*)$", stripped)
        if hm:
            level = len(hm.group(1))
            raw_h = hm.group(2).strip().rstrip("#").strip()
            hid = slugify(raw_h)
            if level == 1 and title == "Skarve Documentation":
                title = re.sub(r"`([^`]*)`", r"\1", raw_h)
            if level in (2, 3):
                toc.append((level, re.sub(r"`([^`]*)`", r"\1", raw_h), hid))
            out.append(
                f'<h{level} id="{html.escape(hid)}">{render_inline(raw_h, known_docs)}'
                f'<a class="anchor" href="#{html.escape(hid)}" aria-label="Link to section">#</a></h{level}>'
            )
            i += 1
            continue

        # GFM Table
        if "|" in line and i + 1 < n and is_table_sep(lines[i + 1]):
            headers = split_table_row(line)
            sep_cells = split_table_row(lines[i + 1])
            aligns: list[str] = []
            for c in sep_cells:
                if c.startswith(":") and c.endswith(":"):
                    aligns.append(' style="text-align:center"')
                elif c.endswith(":"):
                    aligns.append(' style="text-align:right"')
                else:
                    aligns.append("")
            i += 2
            rows: list[list[str]] = []
            while i < n and lines[i].strip() and "|" in lines[i]:
                rows.append(split_table_row(lines[i]))
                i += 1
            thead = "".join(
                f"<th{aligns[idx] if idx < len(aligns) else ''}>{render_inline(c, known_docs)}</th>"
                for idx, c in enumerate(headers)
            )
            tbody_rows = []
            for r in rows:
                tds = "".join(
                    f"<td{aligns[idx] if idx < len(aligns) else ''}>{render_inline(c, known_docs)}</td>"
                    for idx, c in enumerate(r)
                )
                tbody_rows.append(f"<tr>{tds}</tr>")
            out.append(
                f'<div class="table-wrap"><table><thead><tr>{thead}</tr></thead>'
                f'<tbody>{"".join(tbody_rows)}</tbody></table></div>'
            )
            continue

        # Blockquote
        if stripped.startswith(">"):
            q_lines: list[str] = []
            while i < n and lines[i].strip().startswith(">"):
                q_lines.append(re.sub(r"^>\s?", "", lines[i].strip()))
                i += 1
            inner_html, _, _ = markdown_to_html("\n".join(q_lines), known_docs)
            out.append(f"<blockquote>{inner_html}</blockquote>")
            continue

        # Unordered list
        if re.match(r"^[-*+]\s+", stripped):
            items: list[str] = []
            while i < n:
                s = lines[i].strip()
                if re.match(r"^[-*+]\s+", s):
                    items.append(re.sub(r"^[-*+]\s+", "", s))
                    i += 1
                elif lines[i].startswith(("  ", "\t")) and items and s:
                    items[-1] += " " + s
                    i += 1
                else:
                    break
            lis = "".join(f"<li>{render_inline(it, known_docs)}</li>" for it in items)
            out.append(f"<ul>{lis}</ul>")
            continue

        # Ordered list
        if re.match(r"^\d+\.\s+", stripped):
            items = []
            while i < n:
                s = lines[i].strip()
                if re.match(r"^\d+\.\s+", s):
                    items.append(re.sub(r"^\d+\.\s+", "", s))
                    i += 1
                elif lines[i].startswith(("  ", "\t")) and items and s:
                    items[-1] += " " + s
                    i += 1
                else:
                    break
            lis = "".join(f"<li>{render_inline(it, known_docs)}</li>" for it in items)
            out.append(f"<ol>{lis}</ol>")
            continue

        # Paragraph
        p_lines: list[str] = []
        while i < n:
            s = lines[i].strip()
            if not s:
                break
            if (
                re.match(r"^(#{1,6}\s+|`{3,}|~{3,}|[-*+]\s+|\d+\.\s+|>)", s)
                or re.fullmatch(r"(-{3,}|\*{3,}|_{3,})", s)
                or ("|" in lines[i] and i + 1 < n and is_table_sep(lines[i + 1]))
            ):
                break
            p_lines.append(s)
            i += 1
        out.append(f"<p>{render_inline(' '.join(p_lines), known_docs)}</p>")

    return "\n".join(out), title, toc


SHARED_CSS = """
:root {
  --bg: #ffffff;
  --bg-subtle: #f8fafc;
  --bg-code: #0f172a;
  --ink: #0f172a;
  --ink-2: #334155;
  --muted: #64748b;
  --border: #e2e8f0;
  --blue: #016cfc;
  --cyan: #01abfd;
  --orange: #fe8c1e;
  --blue-soft: #eff6ff;
  --orange-soft: #fff7ed;
  --radius: 12px;
  --font-sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, Helvetica, Arial, sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace;
}
* { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  margin: 0;
  font-family: var(--font-sans);
  color: var(--ink);
  background: var(--bg);
  line-height: 1.6;
  -webkit-font-smoothing: antialiased;
}
a { color: var(--blue); text-decoration: none; }
a:hover { text-decoration: underline; }
.topbar {
  position: sticky; top: 0; z-index: 40;
  background: rgba(255, 255, 255, 0.92);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid var(--border);
}
.topbar-inner {
  max-width: 1240px; margin: 0 auto; padding: 0 24px;
  height: 60px; display: flex; align-items: center; justify-content: space-between; gap: 20px;
}
.brand { display: inline-flex; align-items: center; gap: 10px; font-weight: 800; color: var(--ink); letter-spacing: -0.02em; font-size: 1.05rem; }
.brand:hover { text-decoration: none; }
.brand img { height: 26px; width: auto; display: block; }
.version-pill {
  font-size: 0.72rem; font-weight: 700; padding: 2px 8px; border-radius: 999px;
  background: var(--blue-soft); color: var(--blue); border: 1px solid #bfdbfe;
}
.nav-links { display: flex; align-items: center; gap: 20px; font-size: 0.9rem; font-weight: 500; }
.nav-links a { color: var(--ink-2); }
.nav-links a:hover, .nav-links a.active { color: var(--blue); text-decoration: none; }
.nav-cta {
  padding: 6px 13px; border-radius: 8px; background: var(--ink); color: #fff !important;
  font-weight: 600; font-size: 0.85rem;
}
.nav-cta:hover { background: #1e293b; }
@media (max-width: 720px) {
  .nav-links { gap: 12px; font-size: 0.82rem; }
  .hide-sm { display: none; }
}
"""


def build_topbar(prefix: str, active: str) -> str:
    def cls(key: str) -> str:
        return ' class="active"' if active == key else ""

    return f"""
<header class="topbar">
  <div class="topbar-inner">
    <a class="brand" href="{prefix}index.html">
      <img src="{prefix}assets/brand/SKARVE%20logo%20icon.svg" alt="">
      <span>SKARVE</span>
      <span class="version-pill">v{VERSION}</span>
    </a>
    <nav class="nav-links" aria-label="Main navigation">
      <a href="{prefix}docs/getting-started.html"{cls("docs")}>Docs</a>
      <a href="{prefix}docs/duckdb-interop.html"{cls("duckdb")}>DuckDB</a>
      <a href="{prefix}docs/geoparquet-examples.html" class="hide-sm">GeoParquet</a>
      <a href="{prefix}benchmarks/index.html"{cls("benchmarks")}>Benchmarks</a>
      <a class="nav-cta" href="{REPO_URL}" target="_blank" rel="noopener">GitHub</a>
    </nav>
  </div>
</header>
"""


LANDING_CSS = """
.hero {
  background: radial-gradient(1000px 420px at 85% -10%, rgba(1, 171, 253, 0.12), transparent 60%),
              radial-gradient(800px 360px at 10% -20%, rgba(254, 140, 30, 0.10), transparent 60%),
              var(--bg);
  border-bottom: 1px solid var(--border);
}
.wrap { max-width: 1180px; margin: 0 auto; padding: 0 24px; }
.hero-inner { padding: 52px 0 46px; display: grid; grid-template-columns: 0.98fr 1.02fr; gap: 36px; align-items: center; }
@media (max-width: 960px) { .hero-inner { grid-template-columns: 1fr; padding: 36px 0; } }
.eyebrow {
  display: inline-flex; align-items: center; gap: 8px;
  font-size: 0.78rem; font-weight: 700; letter-spacing: 0.04em; text-transform: uppercase;
  color: var(--blue); background: var(--blue-soft); border: 1px solid #bfdbfe;
  padding: 4px 11px; border-radius: 999px; margin-bottom: 16px;
}
.hero h1 {
  margin: 0 0 14px; font-size: clamp(2rem, 3.8vw, 2.85rem); line-height: 1.12;
  letter-spacing: -0.03em; font-weight: 800; color: var(--ink);
}
.hero h1 span {
  background: linear-gradient(90deg, var(--blue), var(--cyan));
  -webkit-background-clip: text; background-clip: text; color: transparent;
}
.hero p.lead { margin: 0 0 22px; font-size: 1.05rem; color: var(--ink-2); max-width: 56ch; }
.install-box {
  background: var(--bg-code); color: #f8fafc; border-radius: var(--radius);
  padding: 12px 14px; border: 1px solid #1e293b; max-width: 520px;
}
.install-tabs { display: flex; gap: 6px; margin-bottom: 10px; flex-wrap: wrap; }
.tab-btn {
  background: transparent; color: #94a3b8; border: 1px solid transparent;
  font: inherit; font-size: 0.78rem; font-weight: 600; padding: 4px 10px; border-radius: 6px; cursor: pointer;
}
.tab-btn.active { background: #1e293b; color: #fff; border-color: #334155; }
.install-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; font-family: var(--font-mono); font-size: 0.9rem; }
.install-row code { color: #e2e8f0; }
.install-row .prompt { color: var(--orange); user-select: none; margin-right: 6px; }
.copy-btn {
  background: #1e293b; color: #cbd5e1; border: 1px solid #334155; border-radius: 6px;
  padding: 5px 10px; font-size: 0.76rem; font-weight: 600; cursor: pointer;
}
.copy-btn:hover { background: #334155; color: #fff; }
.hero-actions { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 18px; }
.btn {
  display: inline-flex; align-items: center; gap: 6px; padding: 9px 16px; border-radius: 8px;
  font-weight: 600; font-size: 0.9rem; border: 1px solid var(--border); color: var(--ink); background: #fff;
}
.btn:hover { text-decoration: none; border-color: #cbd5e1; background: var(--bg-subtle); }
.btn.primary { background: var(--blue); border-color: var(--blue); color: #fff; }
.btn.primary:hover { background: #0058d4; }
.badges { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 18px; }
.badges a {
  font-size: 0.78rem; font-weight: 600; padding: 3px 10px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--ink-2); background: #fff;
}
.badges a:hover { border-color: var(--blue); color: var(--blue); text-decoration: none; }
.code-card {
  background: var(--bg-code); border-radius: 14px; border: 1px solid #1e293b;
  overflow: hidden; box-shadow: 0 18px 40px -24px rgba(15, 23, 42, 0.45);
  min-width: 0;
}
.code-tabs {
  display: flex; gap: 4px; padding: 10px 14px 0; background: #0b1120; border-bottom: 1px solid #1e293b;
  flex-wrap: wrap;
}
.code-tab {
  background: transparent; border: none; border-bottom: 2px solid transparent;
  color: #94a3b8; padding: 8px 11px; font: inherit; font-size: 0.8rem; font-weight: 600;
  cursor: pointer; white-space: nowrap;
}
.code-tab.active { color: #fff; border-bottom-color: var(--orange); }
.code-panel {
  display: none; margin: 0; padding: 18px 20px; overflow-x: auto;
  font-family: var(--font-mono); font-size: 0.8rem; line-height: 1.6; color: #e2e8f0;
}
.code-panel.active { display: block; }
section { padding: 48px 0; }
section.tinted { background: var(--bg-subtle); border-top: 1px solid var(--border); border-bottom: 1px solid var(--border); }
.sec-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; flex-wrap: wrap; margin-bottom: 22px; }
.sec-head h2 { margin: 0; font-size: 1.55rem; letter-spacing: -0.02em; }
.sec-head p { margin: 4px 0 0; color: var(--muted); font-size: 0.95rem; }
.kpi-strip { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 14px; margin-bottom: 24px; }
.kpi {
  background: #fff; border: 1px solid var(--border); border-radius: var(--radius); padding: 16px 18px;
}
.kpi .val { font-size: 1.55rem; font-weight: 800; letter-spacing: -0.02em; color: var(--ink); font-variant-numeric: tabular-nums; }
.kpi .val span { color: var(--blue); }
.kpi .lbl { font-size: 0.82rem; font-weight: 600; color: var(--ink-2); margin-top: 2px; }
.kpi .sub { font-size: 0.76rem; color: var(--muted); margin-top: 4px; }
.chart-frame img { width: 100%; height: auto; display: block; border-radius: 14px; }
.grid-3 { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 16px; }
.card {
  background: #fff; border: 1px solid var(--border); border-radius: var(--radius); padding: 20px;
  display: flex; flex-direction: column; gap: 8px;
}
.card h3 { margin: 0; font-size: 1.02rem; }
.card p { margin: 0; font-size: 0.9rem; color: var(--ink-2); }
.card a.more { margin-top: auto; padding-top: 8px; font-size: 0.86rem; font-weight: 600; }
footer {
  border-top: 1px solid var(--border); padding: 28px 0; color: var(--muted); font-size: 0.86rem;
}
.foot-inner { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; align-items: center; }
"""


def build_landing_page() -> str:
    snippets = {
        "python": (
            "Python + GeoParquet",
            """import skarve

# GeoParquet / GeoPackage -> local, HTTP, or s3:// COG/Zarr/SKV
df = skarve.zonal_stats(
    "counties.parquet",
    "s3://bucket/elevation.tif",
    ["mean", "max", "p90"],
    include="name",
)""",
        ),
        "duckdb": (
            "DuckDB + Arrow",
            """import duckdb, skarve

rel = duckdb.sql("SELECT id, geom FROM read_parquet('zones.parquet')")
out = skarve.zonal_stats(
    rel, "dem.tif", ["sum", "mean", "median"],
    include=["id", "geom"], output="arrow",
)
duckdb.sql("SELECT id, mean, median FROM out LIMIT 5").show()""",
        ),
        "node": (
            "Node.js / TS",
            """import { zonalStats } from '@skarve/engine';

const rows = await zonalStats(
  'counties.parquet',
  'elevation.tif',
  ['mean', 'max', 'median'],
  { include: ['name'] },
);""",
        ),
        "cli": (
            "CLI",
            """# Exact fractional zonal stats to CSV, JSON, or GeoJSON
skarve zonal-stats counties.parquet elevation.tif \\
  --stats mean,max,p90,median \\
  --include name \\
  --output result.csv""",
        ),
    }

    install_cmds = {
        "py": ("Python", "pip install skarve-engine"),
        "js": ("Node.js", "npm install @skarve/engine"),
        "rs": ("Rust", "cargo add skarve"),
        "cli": ("CLI (uv)", "uv tool install skarve-engine"),
    }

    install_tabs = "".join(
        f'<button class="tab-btn{" active" if i == 0 else ""}" data-install="{k}">{lbl}</button>'
        for i, (k, (lbl, _)) in enumerate(install_cmds.items())
    )
    code_tabs = "".join(
        f'<button class="code-tab{" active" if i == 0 else ""}" data-code="{k}">{title}</button>'
        for i, (k, (title, _)) in enumerate(snippets.items())
    )
    code_panels = "".join(
        f'<pre class="code-panel{" active" if i == 0 else ""}" data-panel="{k}"><code>{html.escape(code)}</code></pre>'
        for i, (k, (_, code)) in enumerate(snippets.items())
    )

    install_json = json.dumps({k: cmd for k, (_, cmd) in install_cmds.items()})

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Skarve — Exact Fractional-Coverage Raster Zonal Statistics in Rust</title>
<meta name="description" content="Exact fractional-coverage raster zonal statistics in Rust for Python, Node.js, Rust, and CLI — zero GDAL required, native GeoParquet 2.0, zero-copy DuckDB & Arrow.">
<link rel="icon" type="image/svg+xml" href="assets/brand/SKARVE%20logo%20icon.svg">
<style>
{SHARED_CSS}
{LANDING_CSS}
</style>
</head>
<body>
{build_topbar("", "home")}

<div class="hero">
  <div class="wrap hero-inner">
    <div>
      <div class="eyebrow">Rust Core · Zero GDAL · Apache-2.0</div>
      <h1>Exact raster zonal statistics, <span>at hardware speed.</span></h1>
      <p class="lead">
        Exact fractional pixel-intersection coverage for any number of polygons — in Python, Node.js, Rust, and CLI.
        Reads GeoTIFF/COG, Zarr v2/v3, SKV, GeoParquet 2.0, and DuckDB <code>GEOMETRY</code> zero-copy over Apache Arrow.
      </p>
      <div class="install-box">
        <div class="install-tabs">{install_tabs}</div>
        <div class="install-row">
          <div><span class="prompt">$</span><code id="install-cmd">pip install skarve-engine</code></div>
          <button class="copy-btn" id="copy-btn" type="button">Copy</button>
        </div>
      </div>
      <div class="hero-actions">
        <a class="btn primary" href="docs/getting-started.html">Read the Docs</a>
        <a class="btn" href="benchmarks/index.html">Benchmark Explorer</a>
        <a class="btn" href="docs/duckdb-interop.html">DuckDB 2.0 Guide</a>
      </div>
      <div class="badges">
        <a href="https://pypi.org/project/skarve-engine/" target="_blank" rel="noopener">PyPI · skarve-engine</a>
        <a href="https://www.npmjs.com/package/@skarve/engine" target="_blank" rel="noopener">npm · @skarve/engine</a>
        <a href="https://crates.io/crates/skarve" target="_blank" rel="noopener">crates.io · skarve</a>
        <a href="{REPO_URL}/releases/tag/v{VERSION}" target="_blank" rel="noopener">Release v{VERSION}</a>
      </div>
    </div>

    <div class="code-card">
      <div class="code-tabs">{code_tabs}</div>
      {code_panels}
    </div>
  </div>
</div>

<section class="tinted">
  <div class="wrap">
    <div class="sec-head">
      <div>
        <h2>Verified Benchmarks — Class 1 Exact Fractional Coverage</h2>
        <p>Every bar below computes exact pixel-intersection coverage (9-digit agreement on mean/min/max) on public or reproducible benchmarks.</p>
      </div>
      <a class="btn" href="benchmarks/index.html">Open 40-Workload SOTA Explorer →</a>
    </div>

    <div class="kpi-strip">
      <div class="kpi">
        <div class="val"><span>0.31 s</span></div>
        <div class="lbl">10,000 medium zones</div>
        <div class="sub">14.4× vs exactextract · 6.8× vs GDAL (100M px, 4c)</div>
      </div>
      <div class="kpi">
        <div class="val"><span>60×</span> faster</div>
        <div class="lbl">Exact medians (500 large zones)</div>
        <div class="sub">0.42 s vs 25.2 s exactextract · 130 MiB RAM</div>
      </div>
      <div class="kpi">
        <div class="val"><span>2.3 s</span></div>
        <div class="lbl">1,000,000 small zones</div>
        <div class="sub">47× vs exactextract · 5.8× lower peak RAM (343 MiB)</div>
      </div>
      <div class="kpi">
        <div class="val"><span>26.1 ms</span></div>
        <div class="lbl">DuckDB 2.0 Arrow round-trip</div>
        <div class="sub">2.54× faster than GeoPandas · preserves GEOMETRY(&lt;CRS&gt;)</div>
      </div>
    </div>

    <div class="chart-frame">
      <a href="benchmarks/index.html">
        <img src="assets/charts/skarve-performance-light.svg" alt="Skarve v0.6 benchmark overview">
      </a>
    </div>
  </div>
</section>

<section>
  <div class="wrap">
    <div class="sec-head">
      <div>
        <h2>Built for Production Geospatial Pipelines</h2>
        <p>No silent reprojection, no approximate rasterization, no unbounded memory spikes.</p>
      </div>
    </div>

    <div class="grid-3">
      <div class="card">
        <h3>Zero-GDAL Native Readers</h3>
        <p>Pure-Rust SIMD GeoTIFF/BigTIFF/COG, Zarr v2/v3, multi-file mosaics, and 11,500+ EPSG/Esri/WKT/PROJJSON CRSs baked into prebuilt wheels and npm packages.</p>
        <a class="more" href="docs/sources-and-caching.html">Rasters, buckets &amp; caching →</a>
      </div>
      <div class="card">
        <h3>Native GeoParquet 2.0 &amp; DuckDB</h3>
        <p>Stream GeoParquet 2.0/1.x directly with Page Index bbox pruning, or pass DuckDB 1.5+/2.0+ native <code>GEOMETRY</code> relations zero-copy over Arrow C Data Interface.</p>
        <a class="more" href="docs/duckdb-interop.html">DuckDB &amp; GeoArrow guide →</a>
      </div>
      <div class="card">
        <h3>Mathematical Precision</h3>
        <p>106-bit scanlines with exact rational fallback, exact <code>i128</code>/Knuth summation, interval-certified exact inverted-CDF medians/quantiles, and thread-invariant digits.</p>
        <a class="more" href="docs/NUMERICS.html">Numerical contracts →</a>
      </div>
      <div class="card">
        <h3>Cloud &amp; Object Storage Native</h3>
        <p>Read directly from HTTP(S), S3, GCS, Azure, and Cloudflare R2 with coalesced parallel range reads, strong <code>ETag</code>/<code>If-Match</code> safety, and 0-RTT <code>SKHD</code> header caches.</p>
        <a class="more" href="docs/sources-and-caching.html">Remote &amp; bucket access →</a>
      </div>
      <div class="card">
        <h3>Reusable Stencils &amp; SKV Snapshots</h3>
        <p>Compile fixed zones once into checksummed <code>ZonalPlan</code> stencils (<code>SKZP</code> v2), or compile rasters into lossless <code>.skv</code> snapshots with hierarchical tile summaries.</p>
        <a class="more" href="docs/skv.html">SKV snapshots →</a>
      </div>
      <div class="card">
        <h3>Four Languages + C ABI</h3>
        <p>Consistent API across Python, Node.js/TypeScript, Rust, unified <code>skarve</code> CLI, and a stable zero-dependency C / Apache Arrow ABI.</p>
        <a class="more" href="docs/zonal-stats.html">Explore the API →</a>
      </div>
    </div>
  </div>
</section>

<footer>
  <div class="wrap foot-inner">
    <div>Created by <strong>Florent Chif</strong> · Licensed under Apache-2.0</div>
    <div>
      <a href="docs/getting-started.html">Docs</a> ·
      <a href="benchmarks/index.html">Benchmarks</a> ·
      <a href="{REPO_URL}" target="_blank" rel="noopener">GitHub</a> ·
      <a href="{REPO_URL}/blob/main/CHANGELOG.md" target="_blank" rel="noopener">Changelog</a> ·
      <a href="https://github.com/sponsors/FlorentCf" target="_blank" rel="noopener">Sponsor Skarve</a>
    </div>
  </div>
</footer>

<script>
const installCmds = {install_json};
const cmdEl = document.getElementById('install-cmd');
const copyBtn = document.getElementById('copy-btn');
document.querySelectorAll('[data-install]').forEach(btn => {{
  btn.addEventListener('click', () => {{
    document.querySelectorAll('[data-install]').forEach(b => b.classList.remove('active'));
    btn.classList.add('active');
    cmdEl.textContent = installCmds[btn.dataset.install];
    copyBtn.textContent = 'Copy';
  }});
}});
copyBtn.addEventListener('click', async () => {{
  try {{
    await navigator.clipboard.writeText(cmdEl.textContent);
    copyBtn.textContent = 'Copied!';
    setTimeout(() => copyBtn.textContent = 'Copy', 1400);
  }} catch {{}}
}});
document.querySelectorAll('[data-code]').forEach(btn => {{
  btn.addEventListener('click', () => {{
    document.querySelectorAll('[data-code]').forEach(b => b.classList.remove('active'));
    document.querySelectorAll('[data-panel]').forEach(p => p.classList.remove('active'));
    btn.classList.add('active');
    document.querySelector(`[data-panel="${{btn.dataset.code}}"]`).classList.add('active');
  }});
}});
</script>
</body>
</html>
"""


def build_doc_page(
    filename: str,
    title: str,
    body_html: str,
    toc: list[tuple[int, str, str]],
    sidebar_groups: list[tuple[str, list[tuple[str, str]]]],
) -> str:
    sidebar_html_parts: list[str] = []
    for group_title, items in sidebar_groups:
        links = []
        for fname, label in items:
            href = fname[:-3] + ".html"
            cls = ' class="current"' if fname == filename else ""
            links.append(f'<li><a href="{href}"{cls}>{html.escape(label)}</a></li>')
        sidebar_html_parts.append(
            f'<div class="side-group"><div class="side-title">{html.escape(group_title)}</div>'
            f'<ul>{"".join(links)}</ul></div>'
        )
    sidebar_html = "\n".join(sidebar_html_parts)

    toc_html = ""
    if toc:
        items = "".join(
            f'<li class="toc-l{lvl}"><a href="#{html.escape(hid)}">{html.escape(lbl)}</a></li>'
            for lvl, lbl, hid in toc[:36]
        )
        toc_html = f'<aside class="toc"><div class="toc-title">On this page</div><ul>{items}</ul></aside>'

    active = "duckdb" if filename == "duckdb-interop.md" else "docs"
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{html.escape(title)} — Skarve Docs</title>
<link rel="icon" type="image/svg+xml" href="../assets/brand/SKARVE%20logo%20icon.svg">
<style>
{SHARED_CSS}
.doc-shell {{
  max-width: 1280px; margin: 0 auto; padding: 24px;
  display: grid; grid-template-columns: 240px minmax(0, 1fr) 210px; gap: 32px; align-items: start;
}}
@media (max-width: 1120px) {{
  .doc-shell {{ grid-template-columns: 220px minmax(0, 1fr); }}
  .toc {{ display: none; }}
}}
@media (max-width: 780px) {{
  .doc-shell {{ grid-template-columns: 1fr; padding: 16px; }}
  .sidebar {{ position: static !important; max-height: none !important; border-right: none !important; border-bottom: 1px solid var(--border); padding-bottom: 16px; }}
}}
.sidebar {{
  position: sticky; top: 78px; max-height: calc(100vh - 96px); overflow-y: auto;
  padding-right: 16px; border-right: 1px solid var(--border); font-size: 0.86rem;
}}
.side-filter {{
  width: 100%; padding: 7px 10px; border-radius: 8px; border: 1px solid var(--border);
  font: inherit; font-size: 0.84rem; margin-bottom: 14px; background: var(--bg-subtle);
}}
.side-group {{ margin-bottom: 16px; }}
.side-title {{ font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); margin-bottom: 6px; }}
.sidebar ul {{ list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }}
.sidebar li a {{ display: block; padding: 4px 8px; border-radius: 6px; color: var(--ink-2); }}
.sidebar li a:hover {{ background: var(--bg-subtle); color: var(--ink); text-decoration: none; }}
.sidebar li a.current {{ background: var(--blue-soft); color: var(--blue); font-weight: 600; }}
.doc-article {{ min-width: 0; max-width: 820px; }}
.doc-article h1 {{ margin-top: 0; font-size: 2rem; letter-spacing: -0.025em; line-height: 1.2; }}
.doc-article h2 {{ margin-top: 2rem; padding-top: 0.6rem; border-top: 1px solid var(--border); font-size: 1.32rem; letter-spacing: -0.015em; }}
.doc-article hr {{ border: none; border-top: 1px solid var(--border); margin: 1.6rem 0; }}
.doc-article hr + h2 {{ border-top: none; padding-top: 0; margin-top: 0.4rem; }}
.doc-article h3 {{ margin-top: 1.4rem; font-size: 1.08rem; }}
.doc-article .anchor {{ opacity: 0; margin-left: 8px; color: var(--muted); font-weight: 400; font-size: 0.85em; }}
.doc-article h1:hover .anchor, .doc-article h2:hover .anchor, .doc-article h3:hover .anchor {{ opacity: 1; text-decoration: none; }}
.doc-article code {{
  font-family: var(--font-mono); font-size: 0.86em;
  background: #f1f5f9; padding: 2px 5px; border-radius: 5px; color: #0f172a;
}}
.doc-article pre {{
  background: var(--bg-code); color: #e2e8f0; padding: 15px 18px; border-radius: 10px;
  overflow-x: auto; font-size: 0.84rem; line-height: 1.55; border: 1px solid #1e293b;
}}
.doc-article pre code {{ background: none; color: inherit; padding: 0; font-size: inherit; }}
.doc-article blockquote {{
  margin: 16px 0; padding: 10px 16px; border-left: 3px solid var(--orange);
  background: var(--orange-soft); border-radius: 0 8px 8px 0; color: var(--ink-2);
}}
.table-wrap {{ overflow-x: auto; margin: 16px 0; border: 1px solid var(--border); border-radius: 10px; }}
.doc-article table {{ width: 100%; border-collapse: collapse; font-size: 0.86rem; }}
.doc-article th, .doc-article td {{ padding: 8px 12px; border-bottom: 1px solid var(--border); text-align: left; }}
.doc-article th {{ background: var(--bg-subtle); font-weight: 600; color: var(--ink-2); }}
.doc-article tr:last-child td {{ border-bottom: none; }}
.doc-foot {{ margin-top: 36px; padding-top: 16px; border-top: 1px solid var(--border); font-size: 0.84rem; color: var(--muted); display: flex; justify-content: space-between; flex-wrap: wrap; gap: 10px; }}
.toc {{ position: sticky; top: 78px; font-size: 0.8rem; max-height: calc(100vh - 96px); overflow-y: auto; }}
.toc-title {{ font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); margin-bottom: 8px; }}
.toc ul {{ list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 5px; border-left: 1px solid var(--border); padding-left: 12px; }}
.toc li a {{ color: var(--muted); }}
.toc li a:hover {{ color: var(--blue); text-decoration: none; }}
.toc li.toc-l3 {{ padding-left: 10px; font-size: 0.76rem; }}
</style>
</head>
<body>
{build_topbar("../", active)}
<div class="doc-shell">
  <aside class="sidebar">
    <input class="side-filter" id="doc-filter" type="search" placeholder="Filter docs..." aria-label="Filter documentation pages">
    {sidebar_html}
  </aside>
  <article class="doc-article">
    {body_html}
    <div class="doc-foot">
      <span>Skarve v{VERSION} Documentation</span>
      <a href="{REPO_URL}/blob/main/docs/{html.escape(filename)}" target="_blank" rel="noopener">View source Markdown on GitHub →</a>
    </div>
  </article>
  {toc_html}
</div>
<script>
const input = document.getElementById('doc-filter');
if (input) {{
  input.addEventListener('input', () => {{
    const q = input.value.trim().toLowerCase();
    document.querySelectorAll('.sidebar li').forEach(li => {{
      li.style.display = !q || li.textContent.toLowerCase().includes(q) ? '' : 'none';
    }});
  }});
}}
</script>
</body>
</html>
"""


def build_benchmark_explorer(out_dir: Path) -> None:
    src = ROOT / "benchmarks" / "sota" / "results" / "dashboard.html"
    dst_dir = out_dir / "benchmarks"
    dst_dir.mkdir(parents=True, exist_ok=True)
    raw = src.read_text(encoding="utf-8")

    nav_banner = (
        '<div style="background:#020617;color:#cbd5e1;font-family:-apple-system,BlinkMacSystemFont,\'Segoe UI\',Inter,Roboto,sans-serif;'
        'font-size:13px;padding:8px 24px;display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:12px;'
        'border-bottom:1px solid #1e293b;">'
        '<div style="display:flex;align-items:center;gap:14px;">'
        '<a href="../index.html" style="color:#fff;font-weight:700;text-decoration:none;">← Skarve Home</a>'
        '<a href="../docs/performance.html" style="color:#94a3b8;text-decoration:none;">Many-Zones Report</a>'
        '<a href="../docs/getting-started.html" style="color:#94a3b8;text-decoration:none;">Docs</a>'
        "</div>"
        f'<a href="{REPO_URL}" target="_blank" rel="noopener" style="color:#38bdf8;text-decoration:none;font-weight:600;">GitHub · FlorentCf/skarve</a>'
        "</div>\n"
    )
    wrapped = raw.replace("<body>", f"<body>\n{nav_banner}", 1)
    (dst_dir / "index.html").write_text(wrapped, encoding="utf-8")


def build_site(out_dir: Path) -> None:
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    # Copy assets (brand SVGs + performance charts)
    shutil.copytree(ROOT / "assets", out_dir / "assets")
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")

    # Landing page
    (out_dir / "index.html").write_text(build_landing_page(), encoding="utf-8")

    # Interactive Benchmark Explorer
    build_benchmark_explorer(out_dir)

    # Docs
    docs_src = ROOT / "docs"
    docs_out = out_dir / "docs"
    docs_out.mkdir(parents=True, exist_ok=True)

    all_md = sorted(p.name for p in docs_src.glob("*.md"))
    known_docs = set(all_md)
    listed = {fname for _, items in DOC_GROUPS for fname, _ in items}
    extra = [fname for fname in all_md if fname not in listed]

    sidebar_groups = [
        (g, [(f, lbl) for f, lbl in items if f in known_docs]) for g, items in DOC_GROUPS
    ]
    if extra:
        sidebar_groups.append(
            ("Additional Reference", [(f, f[:-3].replace("-", " ").replace("_", " ").title()) for f in extra])
        )

    for fname in all_md:
        md_text = (docs_src / fname).read_text(encoding="utf-8")
        body_html, title, toc = markdown_to_html(md_text, known_docs)
        page_html = build_doc_page(fname, title, body_html, toc, sidebar_groups)
        (docs_out / (fname[:-3] + ".html")).write_text(page_html, encoding="utf-8")

    # Redirect docs/index.html -> getting-started.html
    (docs_out / "index.html").write_text(
        '<!DOCTYPE html><meta charset="utf-8"><meta http-equiv="refresh" content="0; url=getting-started.html">'
        '<title>Skarve Docs</title><a href="getting-started.html">Skarve Documentation</a>\n',
        encoding="utf-8",
    )

    print(f"Built Skarve Pages site in {out_dir} ({len(all_md)} doc pages + landing + benchmark explorer)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "_site")
    args = parser.parse_args()
    build_site(args.output.resolve())


if __name__ == "__main__":
    main()
