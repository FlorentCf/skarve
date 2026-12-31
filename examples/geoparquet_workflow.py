#!/usr/bin/env python3
"""End-to-end GeoParquet 2.0 examples for Skarve.

Demonstrates:
1. Inspecting a GeoParquet 2.0 file's metadata, CRS, and spatial statistics.
2. Computing zonal statistics directly from GeoParquet -> Arrow / Polars.
3. Enriching building footprints and writing spec-conformant GeoParquet 2.0.
4. Bounded-memory streaming execution for large datasets.
"""
from __future__ import annotations

from pathlib import Path
import tempfile

import geopandas as gpd
import numpy as np
import polars as pl
import rasterio
from rasterio.transform import from_origin
from shapely.geometry import box

import skarve


def main():
    with tempfile.TemporaryDirectory(prefix="skarve_example_") as td:
        tmp = Path(td)

        # Create a small tiled GeoTIFF (e.g. population density)
        raster_path = tmp / "population.tif"
        data = np.arange(64 * 64, dtype=np.float32).reshape(1, 64, 64)
        with rasterio.open(
            raster_path,
            "w",
            driver="GTiff",
            width=64,
            height=64,
            count=1,
            dtype="float32",
            crs="EPSG:4326",
            transform=from_origin(0.0, 6.4, 0.1, 0.1),
            tiled=True,
            blockxsize=32,
            blockysize=32,
        ) as dst:
            dst.write(data)

        # Create a GeoParquet 2.0 file with building footprints + administrative attributes
        zones_path = tmp / "buildings.parquet"
        gdf = gpd.GeoDataFrame(
            {
                "municipality_id": ["MUN_001", "MUN_002", "MUN_003"],
                "name": ["North Ward", "Central Ward", "Far East (Outside)"],
            },
            geometry=[box(0.5, 0.5, 2.0, 2.0), box(2.5, 2.5, 4.5, 4.5), box(20.0, 20.0, 21.0, 21.0)],
            crs="EPSG:4326",
        )
        gdf.to_parquet(zones_path, schema_version="2.0.0", row_group_size=1)

        # 1. Inspect GeoParquet 2.0 metadata without decoding data pages
        info = skarve.inspect_geoparquet(zones_path)
        print("GeoParquet info:", info["primary_column"], "native_stats=", info["has_native_geospatial_stats"])

        # 2. Compute zonal statistics directly to Apache Arrow & Polars
        arrow_batch = skarve.cleave(
            raster=raster_path,
            zones=zones_path,
            id_column="municipality_id",
            stats=["sum", "mean", "min", "max", "count"],
        )
        print("Arrow rows:", arrow_batch.num_rows, "columns:", arrow_batch.schema.names[:6])

        polars_df = skarve.cleave(
            raster=raster_path,
            zones=zones_path,
            id_column="municipality_id",
            passthrough=["municipality_id", "name"],
            stats=["sum", "mean"],
            return_type="polars",
        )
        assert isinstance(polars_df, pl.DataFrame)
        print(polars_df.select(["municipality_id", "name", "status", "fractional_sum", "coverage_weighted_mean"]))

        # 3. Enrich and write directly to GeoParquet 2.0 (streaming bounded memory)
        enriched_path = tmp / "enriched_buildings.parquet"
        metrics = skarve.cleave(
            raster=raster_path,
            zones=zones_path,
            id_column="municipality_id",
            passthrough=["municipality_id", "name"],
            stats=["sum", "mean", "min", "max", "count"],
            include_geometry=True,
            strategy="streaming",
            batch_size=16384,
            output=enriched_path,
        )
        print(
            f"Wrote {enriched_path.name}: rows={metrics['output_rows']}, "
            f"row_groups_pruned={metrics['row_groups_pruned']}/{metrics['row_groups_total']}"
        )

        # 4. Standalone spatial vector extraction (independent of any raster!)
        subset_gdf, q_metrics = skarve.query_geoparquet(
            zones_path,
            bbox=(0.0, 0.0, 5.0, 5.0),
            columns=["municipality_id", "name"],
            return_type="geopandas",
            return_metrics=True,
        )
        print(
            f"Standalone vector query matched {len(subset_gdf)} features "
            f"(row_groups_pruned={q_metrics['row_groups_pruned']})"
        )


if __name__ == "__main__":
    main()
