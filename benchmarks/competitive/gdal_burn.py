"""hypertidy/gdal-burn's sparse Parquet coverage directory, separate from GDAL zonal-stats.

The draft driver accepts an existing grid. A fixed burn may be reused on
other dates with exactly that grid. Do not let the driver resample values.
"""
from __future__ import annotations

from contextlib import closing
import csv
import hashlib
import io
import json
from pathlib import Path
import sqlite3
import tempfile

FRESH = "burn-parquet"
INDEX = "burn-parquet-index"
BURN = (FRESH, INDEX)


def inventory(directory):
    """Digest file names too. Replacing just one table invalidates the plan."""
    paths = sorted(p for p in directory.rglob("*") if p.is_file())
    if not paths or not directory.with_suffix(".json").is_file():
        raise ValueError("Incomplete BURN files")
    digest = hashlib.sha256()
    for path in paths:
        digest.update(path.relative_to(directory).as_posix().encode()+b"\0")
        with path.open("rb") as stream:
            digest.update(hashlib.file_digest(stream, "sha256").digest())
    names = directory.with_suffix(".json")
    return (sum(p.stat().st_size for p in paths)+names.stat().st_size,
            digest.hexdigest(), hashlib.sha256(names.read_bytes()).hexdigest())


def driver():
    from osgeo import gdal
    gdal.UseExceptions()
    if not gdal.GetDriverByName("BURN") or not gdal.GetDriverByName("Parquet"):
        raise ValueError("Install the BURN and Parquet drivers")
    return gdal


def signature(src):
    spatial_ref = src.GetSpatialRef()
    return [src.RasterXSize, src.RasterYSize, *src.GetGeoTransform(), spatial_ref.ExportToWkt()]


def create(cfg, directory):
    gdal = driver()
    # The driver passes through source FIDs, not arbitrary fields. Retain the
    # association explicitly. Do not assume FIDs are dense or file-ordered.
    with closing(sqlite3.connect(Path(cfg["zones"]).as_uri()+"?mode=ro", uri=True)) as db:
        rows = db.execute("SELECT fid,zone_id FROM zones").fetchall()
    mapping = {str(fid): name for fid, name in rows}
    if not rows or len(mapping) != len(rows) or len(set(mapping.values())) != len(rows):
        raise ValueError("Invalid feature keys")
    with gdal.Open(cfg["raster"]) as src:
        grid = signature(src)
        with gdal.Run("driver", "burn", "create", input=cfg["zones"], output=str(directory), like=src,
                      layout="runs-edges", mode="coverage", threads=cfg["cpus"], table_format="Parquet"):
            pass
    directory.with_suffix(".json").write_text(json.dumps([grid, mapping], separators=(",", ":"))+"\n")


def decode(names, output):
    result = {}
    for row in csv.DictReader(io.StringIO(output)):
        fid = row["fid"]
        if fid not in names or fid in result:
            raise ValueError("Invalid BURN feature ID")
        result[fid] = float(row["sum"])
    if result.keys() != names.keys():
        raise ValueError("Missing BURN feature ID")
    return [names[k] for k in result], [list(result.values())], []


def query(cfg, directory):
    gdal = driver()
    grid, names = json.loads(directory.with_suffix(".json").read_bytes())
    # One single-threaded caller per process. Let libgdal manage worker threads.
    dest = "/vsimem/burn-table.csv"
    try:
        with gdal.Open(cfg["raster"]) as src:
            if signature(src) != grid:
                raise ValueError("Refusing a mismatched grid")
            with gdal.Run("driver", "burn", "zonal", input=str(directory), raster=src, output=dest):
                pass
        output = bytes(gdal.VSIGetMemFileBuffer_unsafe(dest)).decode("utf-8")
    finally:
        if gdal.VSIStatL(dest):
            gdal.Unlink(dest)
    return decode(names, output)


def burn_api(cfg):
    driver()
    if cfg["boundary"] != "warm-files" or cfg["bands"] != 1 or cfg["fields"] != ["sum"]:
        raise ValueError("Unsupported BURN request")
    if cfg["engine"] == INDEX:
        return lambda: query(cfg, Path(cfg["operator"]))

    def run():
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)/"zones.burn"
            create(cfg, path)
            return query(cfg, path)
    return run
