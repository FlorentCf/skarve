"""Self-contained DuckDB 1.5+/2.0+ <-> Skarve zero-file Arrow round-trip example.

Demonstrates:
1. Core DuckDB native `GEOMETRY('OGC:CRS84')` without loading the spatial extension.
2. Direct `DuckDBPyRelation -> Skarve zonal_stats (Arrow C Stream) -> Arrow Table -> DuckDB`
   round-trip with `geoarrow.wkb` CRS metadata preserved.
3. Reusable `prepare_zones()` stencil across multiple raster layers.
4. Direct `Engine.cleave_arrow()` execution on a DuckDB Arrow table.

Requires optional `duckdb`, `pyarrow`, `numpy`, and `rasterio` packages.
"""
from __future__ import annotations

import tempfile
from pathlib import Path

import duckdb
import numpy as np
import rasterio
from rasterio.transform import from_origin

import skarve


def main() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        pop_tif = root / "population.tif"
        elev_tif = root / "elevation.tif"

        # 1. Create two tiny synthetic GeoTIFF rasters in EPSG:4326.
        pop = np.arange(1, 101, dtype=np.float32).reshape(1, 10, 10)
        elev = (np.arange(100, dtype=np.float32).reshape(1, 10, 10) * 2.5) + 50.0
        for path, data in ((pop_tif, pop), (elev_tif, elev)):
            with rasterio.open(
                path,
                "w",
                driver="GTiff",
                height=10,
                width=10,
                count=1,
                dtype="float32",
                crs="EPSG:4326",
                transform=from_origin(0.0, 10.0, 1.0, 1.0),
            ) as dst:
                dst.write(data)

        # 2. Query native DuckDB GEOMETRY polygons (works even WITHOUT `LOAD spatial`!).
        con = duckdb.connect()
        zones_rel = con.sql("""
            SELECT
                1 AS zone_id,
                'North' AS name,
                'POLYGON ((1 6, 4 6, 4 9, 1 9, 1 6))'::GEOMETRY('OGC:CRS84') AS geom
            UNION ALL
            SELECT
                2 AS zone_id,
                'South' AS name,
                'POLYGON ((5 1, 9 1, 9 5, 5 5, 5 1))'::GEOMETRY('OGC:CRS84') AS geom
        """)

        # 3. Direct zero-file round-trip: DuckDB -> Skarve -> Arrow (with geoarrow.wkb CRS) -> DuckDB.
        enriched = skarve.zonal_stats(
            zones_rel,
            pop_tif,
            stats=["sum", "mean", "min", "max"],
            include=["zone_id", "name", "geom"],
            output="arrow",
        )
        con.register("enriched_zones", enriched)
        print("Schema seen back in DuckDB:")
        for col_name, col_type, *_ in con.sql("DESCRIBE SELECT * FROM enriched_zones").fetchall():
            print(f"  {col_name:<10} {col_type}")
        print("\nEnriched rows in DuckDB:")
        for row in con.sql("SELECT zone_id, name, sum, mean, min, max FROM enriched_zones ORDER BY zone_id").fetchall():
            print(" ", row)

        # 4. Compile zones once (`prepare_zones`) and reuse across multiple rasters on the same grid.
        zones_tbl = con.sql("""
            SELECT
                1 AS zone_id,
                'POLYGON ((1 6, 4 6, 4 9, 1 9, 1 6))'::GEOMETRY('OGC:CRS84') AS geom
            UNION ALL
            SELECT
                2 AS zone_id,
                'POLYGON ((5 1, 9 1, 9 5, 5 5, 5 1))'::GEOMETRY('OGC:CRS84') AS geom
        """).to_arrow_table()
        with skarve.prepare_zones(zones_tbl, pop_tif, include=["zone_id"]) as plan:
            pop_out = plan.zonal_stats(pop_tif, ["sum"], output="arrow")
            elev_out = plan.zonal_stats(elev_tif, ["mean"], output="arrow")
        print("\nReused ZonalPlan results:")
        print("  population sums:", pop_out.column("sum").to_pylist())
        print("  elevation means:", elev_out.column("mean").to_pylist())


if __name__ == "__main__":
    main()
