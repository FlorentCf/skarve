# Skarve GeoParquet 2.0 Developer Guide & Examples

*All examples below execute against Skarve's implemented Rust, CLI, and Python APIs (built with `--features geoparquet`, with or without `--no-default-features` / GDAL).*

---

## 1. Building with GeoParquet Support

```sh
# Standard Rust build with GDAL + GeoParquet 2.0
cargo build --release --features geoparquet

# Pure-Rust build without GDAL + GeoParquet 2.0
cargo build --release --no-default-features --features geoparquet

# Helper script
python3 scripts/build.py --geoparquet
python3 scripts/build.py --pure-rust --geoparquet

# Python or Node source installation from registry archives
SKARVE_GEOPARQUET=1 pip install --no-binary skarve-engine skarve-engine
SKARVE_PURE_RUST=1 SKARVE_GEOPARQUET=1 pip install --no-binary skarve-engine skarve-engine
SKARVE_GEOPARQUET=1 npm install @skarve/engine
```

---

## 2. Inspecting a GeoParquet 2.0 / 1.x File

Inspect schema, CRS, edge semantics, and per-row-group spatial statistics from the footer alone (zero data pages decoded):

**CLI:**
```sh
skarve inspect-geoparquet zones.parquet
```

**Python:**
```python
import skarve

info = skarve.inspect_geoparquet("zones.parquet")
print(info["primary_column"], info["has_native_geospatial_stats"], info["num_row_groups"])
```

---

## 3. Computing Zonal Statistics from a Local GeoParquet & COG

**CLI (attribute-only Parquet output):**
```sh
skarve cleave population.tif zones.parquet \
  --id municipality_id \
  --stats sum,mean,min,max,count \
  --output stats.parquet
```

**Python (zero-copy Apache Arrow `RecordBatch`):**
```python
import skarve

batch = skarve.cleave(
    raster="population.tif",
    zones="zones.parquet",
    id_column="municipality_id",
    stats=["sum", "mean"],
)
print(batch.num_rows, batch.schema.names)
```

---

## 4. Returning Results Directly to Polars or Pandas

```python
import skarve

df = skarve.cleave(
    raster="population.tif",
    zones="zones.parquet",
    id_column="municipality_id",
    passthrough=["municipality_id", "name"],
    stats=["sum", "mean", "min", "max"],
    return_type="polars",
)
print(df.head())
```

---

## 5. Enriching Building Footprints & Writing Spec-Conformant GeoParquet 2.0

Retains the original geometry column as a native Parquet `GEOMETRY` logical type with per-row-group `GeospatialStatistics`, GeoParquet `2.0.0` metadata, and ZSTD compression (validated by `geoparquet-validator`):

**CLI:**
```sh
skarve cleave population_cog.tif buildings.parquet \
  --id building_id \
  --passthrough building_id,height_m \
  --stats sum,mean \
  --include-geometry \
  --output enriched_buildings.parquet
```

**Python:**
```python
import skarve

metrics = skarve.cleave(
    raster="population_cog.tif",
    zones="buildings.parquet",
    id_column="building_id",
    passthrough=["building_id", "height_m"],
    stats=["sum", "mean"],
    include_geometry=True,
    output="enriched_buildings.parquet",
)
print(metrics["output_rows"], metrics["row_groups_pruned"])
```

---

## 6. Enriching Administrative Boundaries with Explicit CRS Reprojection

Skarve never reprojects silently. Pass `--reproject` / `reproject=True` to explicitly reproject zone coordinates into the raster's native grid CRS (with conservative CRS-aware row-group spatial pruning):

```python
import skarve

metrics = skarve.cleave(
    raster="dem_utm31n.tif",          # EPSG:32631
    zones="admin_boundaries.parquet", # OGC:CRS84 / EPSG:4326
    id_column="admin_code",
    passthrough=["admin_code", "admin_name"],
    stats=["mean", "min", "max"],
    reproject=True,
    include_geometry=True,
    output="admin_dem_stats.parquet",
)
```

---

## 7. Processing Datasets Larger Than Available RAM (Bounded Streaming)

For 100k–10M+ zones, use `strategy="streaming"` with a bounded `batch_size` and direct Parquet `--output`. Skarve processes one bounded chunk at a time, reuses decoded raster tiles in its bounded `TileCache` across spatially adjacent batches, and streams enriched row groups directly to disk:

```sh
skarve cleave world_pop.tif continental_buildings.parquet \
  --id bldg_id \
  --stats sum,mean,count \
  --strategy streaming \
  --batch-size 16384 \
  --output continental_stats.parquet
```

---

## 8. Remote Cloud-Native Workflows (HTTP Range GeoParquet + Remote COG)

Both `raster` and `zones` accept `http://` / `https://` URLs. Skarve fetches only the Parquet footer and intersecting row-group column chunks via HTTP `Range` requests, skipping disjoint row groups before downloading their WKB bytes:

```python
import skarve

metrics = skarve.cleave(
    raster="https://example.org/rasters/region_cog.tif",
    zones="https://example.org/vectors/buildings_v20.parquet",
    id_column="building_id",
    stats=["sum", "mean"],
    output="region_building_stats.parquet",
)
print(
    f"Pruned {metrics['row_groups_pruned']}/{metrics['row_groups_total']} row groups; "
    f"fetched {metrics['vector_network_bytes']} vector bytes in {metrics['vector_network_requests']} requests"
)
```

---

## 9. Direct Rust Consumer API

```rust
use raster_engine::{Skarve, geoparquet::{ExecutionStrategy, GeoParquetJob}};

fn run() -> anyhow::Result<()> {
    let mut sk = Skarve::new();
    let job = GeoParquetJob {
        raster: "population.tif".into(),
        zones: "zones.parquet".into(),
        id_column: Some("municipality_id".into()),
        passthrough_columns: vec!["municipality_id".into()],
        include_geometry: true,
        output: Some("enriched.parquet".into()),
        strategy: ExecutionStrategy::Auto,
        ..Default::default()
    };
    let result = sk.cleave_geoparquet(&job)?;
    println!("Wrote {} rows ({} row groups pruned)", result.metrics.output_rows, result.metrics.row_groups_pruned);
    Ok(())
}
```

---

## 10. Standalone Spatial Vector Extraction (Independent of Rasters)

Use Skarve's reusable GeoParquet vector engine directly on local or remote HTTP(S) datasets supporting Points, MultiPoints, LineStrings, MultiLineStrings, Polygons, and MultiPolygons, with row-group pruning, Parquet Page Index bbox pruning, coalesced HTTP range reads, and exact topological `geo::Intersects` filtering:

**CLI:**
```sh
skarve query-geoparquet buildings.parquet \
  --bbox 4.36,50.71,4.41,50.75 \
  --columns id,class,height \
  --output brussels_subset.parquet

skarve query-geoparquet buildings.parquet \
  --polygon catchment.geojson \
  --filter-crs EPSG:4326 \
  --columns id,class \
  --output catchment_buildings.parquet
```

**Python (Arrow, Polars, or GeoPandas):**
```python
import skarve
from shapely.geometry import Polygon

# Bbox extraction directly from a local or remote HTTPS GeoParquet file
gdf, metrics = skarve.query_geoparquet(
    "https://example.org/buildings_v20.parquet",
    bbox=(4.36, 50.71, 4.41, 50.75),
    columns=["id", "class", "height"],
    return_type="geopandas",
    return_metrics=True,
)
print(
    f"Matched {metrics['features_matched']} features "
    f"(pruned {metrics['row_groups_pruned']}/{metrics['row_groups_total']} RGs, "
    f"{metrics['pages_pruned']}/{metrics['pages_total']} pages)"
)

# Exact concave polygon intersection with explicit CRS reprojection of filter
poly = Polygon([(4.36, 50.71), (4.41, 50.71), (4.41, 50.725), (4.38, 50.725), (4.38, 50.75), (4.36, 50.75)])
df_polars = skarve.query_geoparquet(
    "buildings_3857.parquet",
    polygon=poly,
    filter_crs="EPSG:4326",
    reproject_filter=True,
    columns=["id", "class"],
    include_geometry=False,
    return_type="polars",
)
```

**Rust:**
```rust
use raster_engine::{Skarve, vector_query::VectorQuerySpec};

let mut sk = Skarve::new();
let res = sk.query_geoparquet(&VectorQuerySpec {
    source: "buildings.parquet".into(),
    bbox: Some([4.36, 50.71, 4.41, 50.75]),
    columns: Some(vec!["id".into(), "class".into()]),
    include_geometry: true,
    output: Some("subset.parquet".into()),
    ..Default::default()
})?;
```

See also the runnable end-to-end script in [`examples/geoparquet_workflow.py`](../examples/geoparquet_workflow.py).
