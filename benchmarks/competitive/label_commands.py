"""GRASS and WhiteboxTools label workflows, including conversion and process costs."""
from __future__ import annotations

import csv
import json
import math
from pathlib import Path
import subprocess
import tempfile

from discrete_api import remap


def grass_table(ids, path):
    with path.open(newline="") as stream:
        keys, values = [], []
        for record in csv.DictReader(stream):
            keys.append(int(record["zone"]))
            value = float(record["sum"])
            if int(record["non_null_cells"]) == 0:
                value = None
            elif not math.isfinite(value):
                raise ValueError("Nonfinite sum on nonempty support")
            values.append(value)
    return remap(ids, keys, values)


def whitebox_table(ids, labels, output):
    import numpy as np
    import rasterio
    # The tabular report prints four decimal places and internal (shifted)
    # identifiers. Use the Float32 total raster and original labels instead.
    with rasterio.open(labels) as zones, rasterio.open(output) as layer:
        if (layer.shape != zones.shape or
                not np.allclose(layer.transform[:6], zones.transform[:6], rtol=0, atol=1e-12)):
            raise ValueError("Zone grid and result misaligned")
        data = layer.read(1, masked=True)
        index = zones.read(1)
        keep = ~np.ma.getmaskarray(data) & (index > 0)
        keys = index[keep] - 1
        values = data.data[keep]
        totals = np.zeros(len(ids))
        totals[keys] = values
        if not np.array_equal(totals[keys], values):
            raise ValueError("Expected constant statistics within each zone")
        return ids, [totals.tolist()], []


def whitebox(cfg, folder):
    import rasterio
    from rasterio.shutil import copy

    # These are finite Float32 samples with a declared -99999 sentinel.
    # The original compressed population file failed in the median sort.
    src, dst = folder/"samples.tif", folder/"result.tif"
    with rasterio.open(cfg["raster"]) as grid:
        copy(grid, src, driver="GTiff", compress="NONE", tiled=False)
    return [cfg["whitebox"], "-v=false", "-r=ZonalStatistics", f"--wd={folder}/", f"-i={src}",
            "--features="+cfg["labels"], "--stat=total", f"-o={dst}"], dst


GRASS_STEPS = """
r.external --quiet input="$1" output=value
r.external --quiet input="$2" output=label
g.region raster=value
r.univar -t --quiet map=value zones=label separator=comma nprocs="$4" output="$3"
"""


def grass(cfg, folder, env):
    prefix = Path(cfg["grass"])
    env.update(GISBASE=str(prefix/"lib/grass86"), CONDA_PREFIX=str(prefix),
               LD_LIBRARY_PATH=str(prefix/"lib"), PATH=f"{prefix}/bin:/usr/bin:/bin",
               GDAL_DATA=str(prefix/"share/gdal"), PROJ_DATA=str(prefix/"share/proj"))
    dest = folder/"result.csv"
    command = [prefix/"bin/grass", "--tmp-project", cfg["raster"], "--exec",
               "/bin/sh", "-eu", "-c", GRASS_STEPS, "sh", cfg["raster"], cfg["labels"],
               dest, str(cfg["cpus"])]
    return command, dest


def label_command(cfg):
    using_grass = cfg["engine"] == "grass-label"
    if not using_grass:
        # Keep import costs outside the warmed Python wrapper.
        import numpy
        import rasterio
        import rasterio.shutil

    def run():
        with tempfile.TemporaryDirectory() as temp:
            ids = json.loads(Path(cfg["labels"]).with_suffix(".json").read_bytes())
            env = dict(HOME=temp, TMPDIR=temp, PATH="/usr/bin:/bin", LANG="C",
                       PROJ_NETWORK="OFF", OMP_NUM_THREADS=str(cfg["cpus"]), OPENBLAS_NUM_THREADS="1")
            folder = Path(temp)
            cmd, dst = grass(cfg, folder, env) if using_grass else whitebox(cfg, folder)
            proc = subprocess.run([cfg["meter"], *cmd], env=env, cwd=temp, capture_output=True,
                                  check=True, timeout=170)
            code, ns, cpu, rss, logical, physical = map(int, proc.stdout.split())
            if code:
                raise RuntimeError(f"{cfg['engine']} exit {code}")
            run.extra = dict(command_ms=ns/1e6, command_cpu_ms=cpu/1000, command_rss_mib=rss/1024,
                             command_logical_read=logical if logical >= 0 else None,
                             command_physical_read=physical if physical >= 0 else None)
            return grass_table(ids, dst) if using_grass else whitebox_table(ids, cfg["labels"], dst)
    return run
