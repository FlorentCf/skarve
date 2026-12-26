"""Read the signed DuckDB Raster extension on the standard public Linux runner."""
from __future__ import annotations

import gzip
import json
from pathlib import Path
import platform
import shutil
import sys
import urllib.request

from discrete import SEMANTICS, analyze_discrete
from evidence import must, read_json, rows
from run import sha
from runner_review import notice


def standard_install(db, ext):
    """Use DuckDB's own signed extension resolver before trying direct HTTPS."""
    statement = {"spatial": "INSTALL spatial", "raster": "INSTALL raster FROM community"}[ext]
    db.execute(statement)
    db.execute("LOAD "+ext)
    version, path = db.execute(
        "SELECT extension_version, install_path FROM duckdb_extensions() WHERE extension_name=?", [ext]
    ).fetchone()
    return dict(method=statement, version=version, sha256=sha(path), bytes=Path(path).stat().st_size)


def install(root):
    import duckdb
    db = duckdb.connect()
    key, = db.execute("PRAGMA platform").fetchone()
    version = duckdb.__version__
    must(version=="2.0.1" and key=="linux_amd64","Select the locked Linux runner")
    records = {}
    for ext,domain in [("spatial","extensions.duckdb.org"),("raster","community-extensions.duckdb.org")]:
        url = f"https://{domain}/v{version}/{key}/{ext}.duckdb_extension.gz"
        path = root/f"{ext}.duckdb_extension"
        try:
            records[ext] = standard_install(db, ext)
            continue
        except Exception as exc:
            diagnostic = type(exc).__name__ + " " + str(exc).splitlines()[0][:170]
        try:
            with urllib.request.urlopen(url,timeout=80) as compressed, gzip.GzipFile(fileobj=compressed) as source:
                with path.open("xb") as target:
                    shutil.copyfileobj(source,target)
            # Install locally and let DuckDB check the signature before executing.
            db.execute("INSTALL '"+str(path).replace("'","''")+"'")
            db.execute("LOAD "+ext)
            installed, = db.execute("SELECT extension_version FROM duckdb_extensions() WHERE extension_name=?",
                                    [ext]).fetchone()
            records[ext] = dict(url=url,sha256=sha(path),version=installed,bytes=path.stat().st_size,
                                method="HTTPS",native_error=diagnostic.replace(str(Path.home()),"[home]"))
        except Exception as exc:
            records[ext] = dict(url=url,error=type(exc).__name__,reason=str(exc).replace(str(root),"[dir]")[:165],
                                native_error=diagnostic.replace(str(Path.home()),"[home]"))
    notice("Extension check",f"DuckDB {version} on {key} with default signature enforcement\n"+
           "\n".join(f"{e} {r.get('version')} {r.get('sha256',r.get('reason'))} {r.get('method','')} "
                     f"{r.get('native_error','')}" for e,r in records.items()))
    db.close()
    return dict(duckdb=version,extensions=records,platform=key,python=platform.python_version())


def report(folder):
    meta = read_json(folder/"host.json")
    result = analyze_discrete(folder,meta)
    records = list(rows(folder/"trials.jsonl"))
    text = [f"Host {meta['cpu_model']} • CPU IDs {meta['cpu_ids']}",
            f"Holdout {meta['holdout']}",f"Raw trials {sha(folder/'trials.jsonl')}"]
    for k,val in meta["reference"].items():
        text.append(f"{k} GEOS {val}")
    label = SEMANTICS[meta["rule"]]
    notice(label+" reference and host","\n".join(text))
    for name in meta["cases"]:
        lines = ["Engine | status | valid | peak MiB | median CPU ms | median logical bytes | "
                 "max scaled deviation | query ms in round order"]
        for c in result["cells"]:
            if c["case"]!=name:
                continue
            group = [r for r in records if r["engine"]==c["engine"] and r["workload"]==name and r["rep"]]
            times = " ".join(str(r.get("time_ms","-")) for r in sorted(group,key=lambda r:r["rep"]))
            note = c["status"]+(" "+str(c["reason"])[:180] if c["reason"] else "")
            lines.append(" | ".join([c["engine"],note.replace("|"," "),str(c["completed"]),
                        *(str(c.get(k) if c.get(k) is not None else "-")
                          for k in ("rss_mib","cpu_ms","logical_read","max_scaled")),times]))
        notice(label+" · "+name,"\n".join(lines))


if __name__=="__main__":
    action, base, out = sys.argv[1:]
    if action=="install":
        records = install(Path(base))
        (Path(out)/"signed.json").write_text(json.dumps(records,indent=2)+"\n")
        if not all(r.get("sha256") for r in records["extensions"].values()):
            raise SystemExit("Signed extension unavailable. See signed.json for both installation attempts.")
    elif action=="report":
        report(Path(out))
    else:
        raise ValueError(action)
