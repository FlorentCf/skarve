"""Experimental, secondary schedules. None replace the registered series."""
from pathlib import Path
import random
import sys

from contract import HERE, SEED, SHAPES, TYPES, options
sys.path.insert(0, str(HERE.parent))
from agreement import CASES, MANIFEST, REG
from grid_reference import SHAPES as GRIDS

PRIMARY = tuple(REG["primary"]["workloads"])
SUMS = tuple(k for k in PRIMARY if CASES[k]["stats"] == "sum")
BANDS = {"belgium": ("brussels_20_three", "brussels_20_thirty", "brussels_20_stores"),
         "known": ("landsat", "weather", "stack"), "unseen": ("byte", "smooth", "noise")}
CASES_BY_GROUP = dict(primary=PRIMARY, coverage=SUMS, sparse=SUMS, fixed=SUMS,
                      arrivals=tuple(GRIDS), startup=("three","thirty","retail"), **BANDS)
CONTROLS = ("direct", "auto", "rc-direct", "rc-skv")
PLANS = ("plan", "plan-skv")
STANDARD = ("exact-feature", "exact-raster", "gdal-feature", "gdal-raster", "exactextractr",
            "terra-grid", "terrio", "cogzilla")
ROWS = ("gdal-feature-rows", "gdal-raster-rows")
RUST = ("controlledburn-rs", "controlledburn-033", "burnscars", "exactcover")
FIXED_RIVALS = ("terrio-reducer", "geohalo-ram", "extractrs-ram")
REUSE = ("plan", "plan-disk", *FIXED_RIVALS, "geohalo-npz")
EXTRA = ("pixtract", "geohalo", "extractrs", "burn-parquet", "burn-parquet-index", "geos-grid",
         "duck-spatial")
BUILDS = 3
NEW_SHAPE = (389, 647)


def readers(panel, n=1):
    if panel in BANDS:
        return (*CONTROLS, *PLANS, *(k for k in options(n) if k != "auto"), *STANDARD)
    if panel == "fixed":
        return (*CONTROLS, *REUSE, "plan-skv", "terrio", "geohalo", "extractrs")
    if panel in ("arrivals", "bundle"):
        return ("direct","rc-direct", *REUSE, "terrio", "exact-feature", "exact-raster",
                "gdal-feature", "gdal-raster", "exactextractr", "zonal-r")
    return (*CONTROLS, *PLANS, *{
        "primary": STANDARD+ROWS,
        "coverage": (*RUST, "controlledburn", "gridburn", "cbr", "terra-latest-grid", "terrio"),
        "sparse": (*EXTRA, "terrio"),
        "startup": (*STANDARD, *ROWS, "skarve-preload", "skarve-preload-skv")
    }[panel])


def recipes(panel, n):
    choices = options(n) if panel in BANDS else {"auto":{"predictor":"auto"}}
    return {**choices, "rc-skv":{}}


def order(panel, raster, n, cpus, rep):
    keys = list(recipes(panel, n))
    random.Random(f"{SEED}/builds/{panel}/{raster}/{cpus}/{rep}").shuffle(keys)
    return keys


def jobs(panel):
    if panel == "arrivals":
        return ("arrivals","bundle")
    return (panel,)


def shapes(panel):
    return SHAPES if panel in BANDS else ("all",)


def boundary(panel):
    return {"startup":"cold", "bundle":"bundle", "arrivals":"arrivals"}.get(panel, "warm-files")


def reps(panel):
    return 21 if panel in ("fixed","arrivals") else 13


def label(panel, name, shape):
    return f"{name}-{shape}" if panel in BANDS else name


def series(panel):
    return f"{SEED}/{panel}"


def cpu_order(panel):
    return (4,) if panel=="startup" else (4,1)


def family(panel, left, right, horizon):
    return panel in ("fixed","arrivals") and left=="plan" and right in FIXED_RIVALS and horizon==4
