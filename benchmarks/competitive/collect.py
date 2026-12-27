"""Package plain host records and explicitly selected data, with reproducible compressed JSONL."""
from __future__ import annotations

import argparse
import gzip
import json
from pathlib import Path
import re
from urllib.parse import urlparse

from evidence import analyze, read_json
from run import sha


def export_conda(prefix, output):
    entries = []
    for path in sorted((prefix / "conda-meta").glob("*.json")):
        pkg = read_json(path)
        url = urlparse(pkg["url"])
        if (url.scheme != "https" or url.netloc != "conda.anaconda.org"
                or not url.path.startswith("/conda-forge/") or url.query or url.fragment):
            raise ValueError(f"{path.name} is not a public conda-forge package")
        if not re.fullmatch("[0-9a-f]{64}", pkg["sha256"]):
            raise ValueError(f"{path.name} missing digest")
        entries.append(pkg["url"]+"#"+pkg["sha256"])
    if not entries:
        raise ValueError("Missing environment")
    output.write_text("@EXPLICIT\n"+"\n".join(sorted(entries))+"\n")


def check_fields(row, category):
    """Keep PostGIS build identifiers. Reject result tables and raw source fields."""
    if "table" in row:
        from agreement import MANIFEST
        raster = MANIFEST["rasters"].get(row.get("raster"),{})
        tile,rep = row.get("tile"),row.get("rep")
        key = raster.get("sha256","")
        if (category!="build" or not key or row.get("sha256")!=key
                or tile not in (32,64,128,256) or rep not in (1,2,3)
                or row["table"]!=f"bs_{key[:12]}_t{tile}_r{rep}"):
            raise ValueError("Unexpected table or identifier")
    if {"values","rows","geometry"} & row.keys():
        raise ValueError("Source data must not be published")


def publish(folder, out, category, build=None):
    info = read_json(folder/"host.json")
    file = "trials.jsonl"
    if category == "build":
        file = "builds.jsonl"
    elif category == "measured":
        analyze(folder,build)
    elif category == "diagnostic":
        if info.get("stage")!="diagnostic" or info.get("pairs")!=0:
            raise ValueError("An adapter diagnostic cannot contain measured pairs")
    elif category == "pilot":
        if not info.get("scripts") or info["commit"][:7] != "0d5a4f5":
            raise ValueError("Unrecognized pilot")
    else:
        raise ValueError(category)
    streams = {p.name:p.read_bytes() for p in (folder/"host.json", folder/file)}
    if any(re.search(rb"/(?:home|workspace|tmp)/|Bearer |://[^/ ]+@", raw) for raw in streams.values()):
        raise ValueError("Inspect local paths or authentication data before sharing")
    for line in streams[file].splitlines():
        # Reject corrupt lines, nonfinite numbers and accidental data dumps.
        row = json.loads(line)
        check_fields(row,category)
        json.dumps(row, allow_nan=False)
    dest = out / category / folder.name
    dest.mkdir(exist_ok=False, parents=True)
    (dest/"host.json").write_bytes(streams["host.json"])
    with (dest/(file+".gz")).open("wb") as buffer:
        with gzip.GzipFile(filename="", mode="wb", fileobj=buffer, mtime=0) as zipped:
            zipped.write(streams[file])
    if gzip.decompress((dest/(file+".gz")).read_bytes()) != streams[file]:
        raise IOError("Compressed data differ")
    return dict(records=len(streams[file].splitlines()), sha256=sha(folder/file))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("--build",type=Path)
    p.add_argument("--category",choices=["pilot","diagnostic","build","measured"],default="measured")
    p.add_argument("folder",type=Path,nargs="+")
    args = p.parse_args()
    for path in args.folder:
        print(path.name,publish(path,args.out,args.category,args.build))
