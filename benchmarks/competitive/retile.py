"""Repack three striped or tiled TIFFs into a common COG layout, without overviews.

For the supplemental Eider, layout and already-tiled studies. Keep the originals.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

from agreement import CASES, MANIFEST, REG, ROOT

DRIVERS = ("skarve", "exact-feature", "exact-raster", "gdal-feature", "gdal-raster", "terrio", "cogzilla", "eider")
REPACKED = tuple(engine + "-cog" for engine in DRIVERS) + ("prefix-direct-cog",)
GRIDS = ("pop.tif", "rwanda_pop.tif", "night.tif")
SETTINGS = dict(driver="COG", blocksize=256, overviews="NONE", compress="DEFLATE",
                predictor="NO", bigtiff="NO")
PIXEL_SETTINGS = dict(driver="GTiff", tiled=True, blockxsize=256, blockysize=256,
                      compress="DEFLATE", predictor=1, bigtiff="NO")
# Release asset 449429383. Eider distributes this as a local build for the
# 1.5.2 ABI. Only this file and the matching Spatial wheel are loaded here.
EIDER = "4db965b0fef6c4e192ceec346c613b04caabe7b467d849908e3da14038f2e330"
SPATIAL = "bf819d0d2a721cff69e7fe1e6a6f9d1fa490cede58bac499dd1f4ce2cf61126c"


def sha(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def extensions(prefix):
    eider = prefix/"eider.duckdb_extension"
    spatial = prefix/"libs/duckdb_extension_spatial/extensions/v1.5.2/spatial.duckdb_extension"
    if sha(eider) != EIDER or sha(spatial) != SPATIAL:
        raise ValueError("Unexpected local extensions")
    return eider, spatial


def register(args, meta):
    if set(args.engines).intersection(("eider", "eider-cog")):
        paths = extensions(args.eider)
        binary, = (args.eider/"libs").glob("_duckdb*.so")
        meta["eider_sha256"] = {p.name:sha(p) for p in (*paths, binary)}
    meta["scripts"]["retile.py"] = sha(__file__)
    if set(args.engines).intersection(REPACKED) or getattr(args,"owned_cog",False):
        meta["cog_files"] = {f"{n}/{grid}":sha(args.cog/str(n)/grid)
                             for n in args.cpus for grid in {CASES[c]["raster"] for c in args.cases}}
        if getattr(args,"owned_cog",False):
            meta["owned_cog"] = True
            meta["scripts"]["build_index.py"] = sha(ROOT/"build_index.py")
            for entry in meta["cog_files"]:
                grid = entry.split("/")[1]
                check_copy(args.work/MANIFEST["rasters"][grid]["path"],args.cog/entry)


def check_copy(source, path):
    import numpy as np
    import rasterio

    with rasterio.open(source) as a, rasterio.open(path) as b:
        if not (a.crs == b.crs and a.transform == b.transform and a.dtypes == b.dtypes
                and a.shape == b.shape and a.nodatavals == b.nodatavals and b.count == 1
                and not b.overviews(1) and b.block_shapes == [(256,256)]
                and np.array_equal(a.read(), b.read(), equal_nan=True)
                and np.array_equal(a.read_masks(), b.read_masks())):
            raise ValueError("Repacking changed the raster or did not use the requested layout")


def replicate(work, dest, grid, cpus, rep, pixels_only=False):
    import rasterio.shutil
    from worker import counters, peak_mib

    source = work / MANIFEST["rasters"][grid]["path"]
    if sha(source) != MANIFEST["rasters"][grid]["sha256"]:
        raise ValueError("Wrong source raster")
    path = dest / str(cpus) / grid
    path.parent.mkdir(exist_ok=True, parents=True)
    io0 = counters()
    cpu0, start = time.process_time_ns(), time.perf_counter_ns()
    if pixels_only:
        # Retain grid, mask, CRS and values but omit incidental tags such as
        # TIFFTAG_DATETIME. Verify the resulting raster before accepting it.
        with rasterio.open(source) as src:
            profile = dict(src.profile)
            profile.update(PIXEL_SETTINGS, num_threads=cpus)
            with rasterio.open(path,"w",**profile) as out:
                out.write(src.read())
    else:
        rasterio.shutil.copy(source, path, num_threads=cpus, **SETTINGS)
    elapsed, cpu = time.perf_counter_ns()-start, time.process_time_ns()-cpu0
    io1, rss = counters(), peak_mib()
    check_copy(source, path)
    result = dict(raster=grid, cpus=cpus, rep=rep, source=sha(source), sha256=sha(path), bytes=path.stat().st_size,
                  ms=elapsed/1e6, cpu_ms=cpu/1e6, rss_mib=rss, status="ok")
    for col,name in (("rchar","logical_read"),("read_bytes","physical_read")):
        if col in io0 and col in io1:
            result[name] = io1[col]-io0[col]
    print(json.dumps(result,allow_nan=False))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--cog", type=Path, required=True)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--cpus", nargs="+", type=int, required=True)
    parser.add_argument("--one", choices=MANIFEST["rasters"])
    parser.add_argument("--rasters", nargs="+", choices=MANIFEST["rasters"])
    parser.add_argument("--rep", type=int)
    parser.add_argument("--pixels-only", action="store_true", help="Plain TIFF for discrete JVM controls")
    args = parser.parse_args()
    if args.rasters and (args.one or args.pixels_only or len(args.rasters) != len(set(args.rasters))):
        parser.error("Provide distinct single-band rasters for a complete COG conversion")
    cpus = sorted(os.sched_getaffinity(0))
    if len(set(args.cpus))!=len(args.cpus) or not all(1<=n<=len(cpus) for n in args.cpus):
        parser.error("Unavailable or repeated CPU budget")
    if args.one:
        if len(args.cpus)!=1 or not args.rep:
            parser.error("One conversion needs a single CPU budget and a repetition number")
        n = args.cpus[0]
        os.sched_setaffinity(0, cpus[:n])
        return replicate(args.work, args.cog, args.one, n, args.rep, args.pixels_only)
    if not args.output or args.cog.exists():
        parser.error("Supply --output and a fresh --cog directory")
    args.output.mkdir(exist_ok=False, parents=True)
    import rasterio
    meta = dict(cpu_ids=cpus, cpus=args.cpus, program=sha(__file__), holdout=sha(ROOT/"holdout.json"),
                settings=PIXEL_SETTINGS if args.pixels_only else SETTINGS,
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                rasterio=rasterio.__version__, gdal=rasterio.__gdal_version__)
    (args.output/"host.json").write_text(json.dumps(meta,indent=2)+"\n")
    with (args.output/"builds.jsonl").open("x") as stream:
        for grid in (("pop.tif","night.tif") if args.pixels_only else args.rasters or GRIDS):
            for n in args.cpus:
                for i in range(1, REG["secondary"]["compile_reps"]+1):
                    command = [sys.executable, __file__, "--work", str(args.work), "--cog", str(args.cog),
                               "--cpus", str(n), "--one", grid, "--rep", str(i)]
                    if args.pixels_only:
                        command.append("--pixels-only")
                    raw = subprocess.check_output(command,text=True,timeout=180)
                    result = json.loads(raw)
                    print(grid, n, i, result["bytes"], result["status"], flush=True)
                    print(raw.strip(),file=stream,flush=True)


if __name__ == "__main__":
    main()
