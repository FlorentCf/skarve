"""Eider 0.34.0 for bounding-box reads. DuckDB Spatial for overlaps.

Adapted method from dnf0/eider's zonal_stats.mdx and bench_zonal_headtohead.py.
Use the known affine cell size, not spacing inferred from non-NoData pixels.
Rebuild all geometry tables within each timed call.
"""
from pathlib import Path
import os

from retile import extensions


def session(root, cpus):
    import duckdb

    if duckdb.__version__ != "1.5.2":
        raise RuntimeError("The published Eider binary requires DuckDB 1.5.2")
    eider, spatial = extensions(root)
    # Eider's vendor-distributed local extension requires explicit opt-in.
    # This connection is private, with no automatic extension downloads.
    db = duckdb.connect(config={"threads":cpus, "allow_unsigned_extensions":True,
                                "autoinstall_known_extensions":False, "autoload_known_extensions":False})
    db.load_extension(str(spatial))
    db.load_extension(str(eider))
    db.execute("SET lock_configuration = true")
    return db


def api(cfg):
    import rasterio

    db = session(Path(cfg["eider"]),cfg["cpus"])
    # The worker handles one raster. Keep Eider's default CWD file restriction.
    os.chdir(Path(cfg["raster"]).parent)
    def run():
        with rasterio.open(cfg["raster"]) as src:
            crs, t = src.crs.to_string(), src.transform
            if (t.b or t.d or t.e>=0 or t.a<=0 or crs!="EPSG:4326"
                    or src.count!=1 or src.nodata is None):
                raise ValueError("Expected a single, north-up WGS84 grid with a NoData value")
            nodata = src.nodata
        dx, dy = t.a, -t.e
        db.execute("""CREATE TEMP TABLE shapes AS
                      SELECT zone_id, ST_CRS(geom) AS crs, CAST(geom AS GEOMETRY) AS g
                      FROM ST_Read(?, layer='zones')""",[cfg["zones"]])
        try:
            l,b,r,h,zone_crs = db.execute("""SELECT ST_XMin(e),ST_YMin(e),ST_XMax(e),ST_YMax(e),crs FROM (
                          SELECT ST_Extent_Agg(g) AS e,any_value(crs) AS crs FROM shapes)""").fetchone()
            if crs != zone_crs:
                raise ValueError("CRS mismatch")
            db.execute("""CREATE TEMP TABLE cells AS
                       SELECT value::DOUBLE AS v,
                              ST_MakeEnvelope(lon-?,lat-?,lon+?,lat+?) AS cell
                       FROM read_geo(?,lon_min:=?,lon_max:=?,lat_min:=?,lat_max:=?)
                       WHERE value IS NOT NULL AND value<>0 AND value<>?""",
                       [dx/2,dy/2,dx/2,dy/2,cfg["raster"],l-dx,r+dx,b-dy,h+dy,nodata])
            rows = db.execute("""
                    WITH totals AS (
                      SELECT zone_id, SUM(v * CASE WHEN ST_Covers(g,cell) THEN 1.0
                        ELSE ST_Area(ST_Intersection(g,cell)) / ? END) AS total
                      FROM cells JOIN shapes ON ST_Intersects(g,cell)
                      GROUP BY zone_id
                    )
                    SELECT s.zone_id, coalesce(total,0)
                    FROM shapes s LEFT JOIN totals USING (zone_id)
                    ORDER BY s.zone_id""",[dx*dy]).fetchall()
            return [x[0] for x in rows], [[x[1] for x in rows]], []
        finally:
            db.execute("DROP TABLE IF EXISTS cells; DROP TABLE shapes")
    return run
