"""Two file-to-table recipes using public grid, geometry and SQL primitives."""
from __future__ import annotations

import ctypes as ct
import os
from pathlib import Path


def geos_api(cfg):
    """Call GEOSGridIntersectionFractions, with GDAL for file I/O and OpenMP across features."""
    lib = ct.CDLL(cfg["grid_so"])
    lib.grid_init.restype = None
    lib.grid_init.argtypes = []
    lib.grid_init()
    receive = ct.CFUNCTYPE(None,ct.c_char_p,ct.c_double)
    lib.grid_sums.argtypes = [ct.c_char_p,ct.c_char_p,ct.c_int,receive]
    lib.grid_sums.restype = ct.c_int

    def run():
        keys, values = [], []
        def emit(key, total):
            keys.append(key)
            values.append(total)
        status = lib.grid_sums(os.fsencode(cfg["raster"]),os.fsencode(cfg["zones"]),cfg["cpus"],receive(emit))
        if status:
            raise ValueError(f"Native GEOS/GDAL grid adapter returned {status}")
        return [s.decode() for s in keys], [values], []
    return run


def tile_table(grid, edge):
    """Timed row-major block partition. Missing values have zero contribution to sums."""
    import numpy as np
    import pyarrow as pa
    h,w = grid.shape
    if not h or not w or edge <= 0:
        raise ValueError("Invalid grid")
    grid = np.pad(grid, ((0,-h%edge),(0,-w%edge)), constant_values=0)
    rows,cols = (k//edge for k in grid.shape)
    chunks = grid.reshape(rows,edge,cols,edge).transpose(0,2,1,3).reshape(rows*cols,edge*edge)
    blocks = np.arange(rows*cols,dtype=np.int32)
    return pa.table({"block_id":blocks, "x":blocks%cols*edge, "y":blocks//cols*edge,
                     "s":chunks.sum(axis=1,dtype=np.float64),
                     "pixels":pa.FixedSizeListArray.from_arrays(pa.array(chunks.ravel()),edge*edge)})


def spatial_query(edge):
    # Clip each boundary tile just once. The polygon may have many more
    # vertices than its local piece. Avoid making a box for every source cell.
    if type(edge) is not int or edge < 1:
        raise ValueError("Invalid tile size")
    return f"""
    WITH
    boxes AS (
        SELECT block_id, ST_MakeEnvelope(x,y,x+{edge},y+{edge}) AS tile FROM grid
    ),
    hits AS MATERIALIZED (
        SELECT zone_id, block_id,
               CASE WHEN ST_Covers(poly,tile) THEN NULL ELSE ST_Intersection(poly,tile) END AS part
        FROM regions JOIN boxes ON ST_Intersects(poly,tile)
    ),
    bulk AS (
        SELECT zone_id, sum(s) AS total FROM hits JOIN grid USING (block_id)
        WHERE part IS NULL GROUP BY zone_id
    ),
    candidates AS (
        SELECT zone_id, part, pixels[j+1] AS value,
               x+(j%{edge}) AS pixel_x, y+(j//{edge}) AS pixel_y
        FROM hits JOIN grid USING (block_id)
        CROSS JOIN range({edge*edge}) p(j) WHERE part IS NOT NULL
    ),
    edges AS (
        SELECT zone_id, value, part,
               ST_MakeEnvelope(pixel_x,pixel_y,pixel_x+1,pixel_y+1) AS cell
        FROM candidates WHERE value<>0
    ),
    boundary AS (
        SELECT zone_id, sum(value * CASE WHEN ST_Covers(part,cell) THEN 1.0
                                      ELSE ST_Area(ST_Intersection(part,cell)) END) AS total
        FROM edges WHERE ST_Intersects(part,cell) GROUP BY zone_id
    )
    SELECT r.zone_id, coalesce(bulk.total,0) + coalesce(boundary.total,0)
    FROM regions r LEFT JOIN bulk USING (zone_id) LEFT JOIN boundary USING (zone_id)
    ORDER BY r.fid
    """


def duck_api(cfg):
    import duckdb
    import numpy as np
    import pyarrow
    import rasterio
    from sparse_trials import image_window

    db = duckdb.connect(config={"threads":cfg["cpus"]})
    if "duck_file" in cfg:
        if duckdb.__version__ != "2.0.1":
            raise RuntimeError("The direct install study requires DuckDB 2.0.1")
        db.load_extension(cfg["duck_file"])
    else:
        import duckdb_extension_spatial
        root = Path(duckdb_extension_spatial.__file__).parent
        db.load_extension(str(root/"extensions"/("v"+duckdb.__version__)/"spatial.duckdb_extension"))
    if duckdb.__version__ == "2.0.0":
        # Upstream #27979. The default operator cache invalidated this
        # connection on a join in two separate versions of the query.
        db.execute("SET enable_caching_operators=false")
    edge = 8
    sql = spatial_query(edge)

    def run():
        # Keep a process and a connection, but no inputs, weights, tables,
        # GDAL handles or prepared raster data between requests.
        db.execute("""CREATE TEMP TABLE shapes AS
                      SELECT fid, zone_id, ST_CRS(geom) AS crs, CAST(geom AS GEOMETRY) AS g
                      FROM ST_Read(?, layer='zones')""",[cfg["zones"]])
        try:
            row = db.execute("""SELECT ST_XMin(b),ST_YMin(b),ST_XMax(b),ST_YMax(b),crs FROM (
                        SELECT ST_Extent_Agg(g) AS b,any_value(crs) AS crs FROM shapes)""").fetchone()
            with rasterio.open(cfg["raster"]) as src:
                if src.crs.to_string() != row[4]:
                    raise ValueError("CRS mismatch")
                window = image_window(row[:4],src)
                t = ~src.window_transform(window)
                data = src.read(1,window=window,masked=True).filled(0)
            grid = tile_table(np.asarray(data,dtype=np.float64),edge)
            db.execute("""CREATE TEMP TABLE regions AS
                          SELECT fid,zone_id,ST_Affine(g,?,?,?,?,?,?) AS poly FROM shapes""",
                       [t.a,t.b,t.d,t.e,t.c,t.f])
            db.register("grid",grid)
            try:
                result = db.execute(sql).fetchall()
                return [p[0] for p in result], [[p[1] for p in result]], []
            finally:
                db.unregister("grid")
        finally:
            db.execute("DROP TABLE IF EXISTS regions; DROP TABLE shapes")
    return run
