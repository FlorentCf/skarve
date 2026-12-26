#!/usr/bin/env python3
"""Time programs that measure many zones, with the same raster, zones and computer.

    python benchmarks/many-zones/compare.py WORK [--rounds 4] [--statistics median] [--skarve COMMAND] [--gdal COMMAND]

This makes a raster of 10,000 x 10,000 pixels and several sets of zones in the folder WORK, if they are not there yet.
Then every program finds the mean, the smallest and the largest pixel of each zone, or other statistics. Each run is a
process of its own, which opens the raster itself. The programs take turns, so that a computer that becomes slower does
so for all of them, and the fastest run of each counts. A program is left out if it is not installed, or if it has no
such statistic.

There are two tables, because these are two different things:

- Python functions get a GeoDataFrame and return a DataFrame. Only the call is timed.
- Commands read a GeoPackage and write a CSV file. All of it is timed.

All of them count a pixel at the edge of a zone with exactly the part that lies inside. Programs that take or leave
whole pixels solve another problem, and are not compared here.
"""
from __future__ import annotations

import argparse
import importlib
import importlib.util
import json
import os
import platform
import shutil
import subprocess
import sys
import time
import warnings
from pathlib import Path

import numpy as np

EDGE = 10_000
# How many zones there are, and the radius of the largest in pixels.
ZONES = {"small": (10_000, 3.5), "medium": (10_000, 36), "large": (500, 350), "million": (1_000_000, 3.5)}
# exactextract and GDAL can go from zone to zone, or from block to block.
FUNCTIONS = {
    "skarve": {},
    "skarve, 1 thread": {"threads": 1},
    "exactextract, by zones": {"strategy": "feature-sequential"},
    "exactextract, by blocks": {"strategy": "raster-sequential"},
}
COMMANDS = {
    "skarve zonal-stats": [],
    "skarve zonal-stats, 1 thread": ["--threads", "1"],
    "gdal raster zonal-stats, by zones": ["--strategy", "feature"],
    "gdal raster zonal-stats, by blocks": ["--strategy", "raster"],
}


def make_raster(path):
    """Hills with some noise and a lake without data, in blocks as in most large files."""
    import rasterio

    random = np.random.default_rng(1)
    profile = {"driver": "GTiff", "width": EDGE, "height": EDGE, "count": 1, "dtype": "float32", "nodata": -9999.0,
               "crs": "EPSG:32631", "transform": rasterio.Affine(10, 0, 500_000, 0, -10, 6_000_000), "tiled": True,
               "blockxsize": 512, "blockysize": 512, "compress": "deflate", "predictor": 3, "num_threads": "all_cpus"}
    x = np.arange(EDGE)
    with rasterio.open(path, "w", **profile) as file:
        for top in range(0, EDGE, 512):
            y = np.arange(top, min(top + 512, EDGE))[:, None]
            hills = 500 + 300 * np.sin(x / 900) * np.cos(y / 700) + 40 * np.sin(x / 37 + y / 53)
            hills += random.normal(0, 2, hills.shape)
            hills[(x - 4000) ** 2 + (y - 6000) ** 2 < 300**2] = -9999
            file.write(hills.astype("float32"), 1, window=((top, top + len(y)), (0, EDGE)))


def make_zones(path, count, radius):
    """Outlines with 9 to 60 corners all over the raster. Some overlap."""
    import geopandas as gpd
    import shapely

    random = np.random.default_rng(2)
    corners = int(min(8 + radius / 2, 60))
    middle = random.uniform(radius, EDGE - radius, (count, 1, 2))
    size = radius * random.uniform(0.3, 1, (count, 1)) * random.uniform(0.7, 1, (count, corners))
    angle = 2 * np.pi * np.arange(corners) / corners
    points = middle + size[..., None] * np.stack([np.cos(angle), np.sin(angle)], axis=-1)
    points = points * [10, -10] + [500_000, 6_000_000]
    frame = gpd.GeoDataFrame({"id": np.arange(count)}, geometry=shapely.polygons(points), crs="EPSG:32631")
    frame.to_file(path)


def peak():
    """The most memory that this process has had so far, in MiB."""
    try:
        import resource
    except ImportError:
        return float("nan")
    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (2**20 if sys.platform == "darwin" else 2**10)


def call(statistics, name, raster, zones, output):
    """Call a function in this process, which only does this."""
    import geopandas as gpd
    import pandas  # noqa: F401

    frame = gpd.read_file(zones)
    if name.startswith("skarve"):
        from skarve import zonal_stats

        function = lambda: zonal_stats(frame, raster, statistics, **FUNCTIONS[name])  # noqa: E731
    else:
        from exactextract import exact_extract

        function = lambda: exact_extract(raster, frame, statistics, output="pandas", **FUNCTIONS[name])  # noqa: E731
    before, start = peak(), time.perf_counter()
    table = function()
    seconds, memory = time.perf_counter() - start, peak() - before
    np.save(output, table[statistics].to_numpy(float))
    print(json.dumps({"seconds": seconds, "memory": memory}))


def run_function(name, options, raster, zones, output):
    command = [sys.executable, __file__, options.work, "--statistics", options.statistics]
    command += ["--call", name, raster, zones, output]
    found = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout)
    return found, np.load(output)


def run_command(name, options, raster, zones, output):
    import pandas as pd

    statistics, table = options.statistics.split(","), output.with_suffix(".csv")
    table.unlink(missing_ok=True)
    if name.startswith("skarve"):
        command = [options.skarve, "zonal-stats", zones, raster, "--stats", options.statistics, "--output", table]
    else:
        command = [options.gdal, "raster", "zonal-stats", "-q", "--zones", zones, "--pixels", "fractional"]
        command += [raster, table, *(word for statistic in statistics for word in ("--stat", statistic))]
    start = time.perf_counter()
    subprocess.run(command + COMMANDS[name], check=True, env={"GDAL_NUM_THREADS": "ALL_CPUS", **os.environ})
    seconds = time.perf_counter() - start
    return {"seconds": seconds}, pd.read_csv(table)[statistics].to_numpy(float)


def difference(one, other):
    """The largest relative difference between two tables. Zones without pixels must be the same in both."""
    if (np.isnan(one) != np.isnan(other)).any():
        return float("inf")
    return float(np.nanmax(np.abs(one - other) / np.maximum(np.abs(one), 1e-300)))


def versions(options, functions, commands):
    """The names of all programs that take part, with their versions."""
    for name in dict.fromkeys(name.split(",")[0] for name in functions):
        yield f"{name} {importlib.import_module(name).__version__}"
    if any(name.startswith("gdal") for name in commands):
        yield subprocess.run([options.gdal, "--version"], capture_output=True, text=True).stdout.split(",")[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("work", type=Path)
    parser.add_argument("--rounds", type=int, default=4)
    parser.add_argument("--sets", default="small,medium,large", help=f"any of {','.join(ZONES)}")
    parser.add_argument("--statistics", default="mean,min,max", help="names that all programs know, such as stdev")
    parser.add_argument("--only", default="", help="only programs whose names begin with this")
    parser.add_argument("--skarve", default=shutil.which("skarve"), help="the command of Skarve")
    parser.add_argument("--gdal", default=shutil.which("gdal"), help="the command of GDAL, version 3.12 or later")
    parser.add_argument("--call", nargs=4, help=argparse.SUPPRESS)
    options = parser.parse_args()
    warnings.simplefilter("ignore")
    if options.call:
        return call(options.statistics.split(","), *options.call)

    options.work.mkdir(parents=True, exist_ok=True)
    raster, output = options.work / "raster.tif", options.work / "result.npy"
    if not raster.exists():
        make_raster(raster)
    functions = [name for name in FUNCTIONS if importlib.util.find_spec(name.split(",")[0])]
    commands = [name for name in COMMANDS if getattr(options, name.split()[0])]
    if "median" in options.statistics:
        commands = [name for name in commands if not name.startswith("gdal")]
    kinds = [([name for name in names if name.startswith(options.only)], run)
             for names, run in ((functions, run_function), (commands, run_command))]
    sets, runs = options.sets.split(","), {}
    for set_name in sets:
        zones = options.work / f"{set_name}.gpkg"
        if not zones.exists():
            make_zones(zones, *ZONES[set_name])
        # After this, the system has the raster in its memory for all of them.
        with open(raster, "rb") as file:
            while file.read(1 << 20):
                pass
        expected = None
        for _ in range(options.rounds):
            for names, run in kinds:
                for name in names:
                    found, table = run(name, options, raster, zones, output)
                    expected = table if expected is None else expected
                    found["difference"] = difference(expected, table)
                    runs.setdefault((set_name, name), []).append(found)
                    print(json.dumps({"zones": set_name, "program": name, **found}), file=sys.stderr, flush=True)

    print(f"{platform.platform()}, {os.cpu_count()} cores; {', '.join(versions(options, functions, commands))}")
    for (names, _), title in zip(kinds, ("Python function", "Command")):
        if not names:
            continue
        print(f"\n| {title}, seconds | {' | '.join(sets)} |\n|---|{'---|' * len(sets)}")
        for name in names:
            print(f"| {name} |", " | ".join(f"{min(run['seconds'] for run in runs[s, name]):.2f}" for s in sets), "|")
    if kinds[0][0]:
        print(f"\n| Memory for the call, MiB | {' | '.join(sets)} |\n|---|{'---|' * len(sets)}")
        for name in kinds[0][0]:
            print(f"| {name} |", " | ".join(f"{max(run['memory'] for run in runs[s, name]):.0f}" for s in sets), "|")
    largest = max(run["difference"] for found in runs.values() for run in found)
    print(f"\nLargest relative difference between the results of two programs: {largest:.1e}")


if __name__ == "__main__":
    main()
