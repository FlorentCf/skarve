"""Comprehensive GeoParquet 2.0 & 1.x correctness, interoperability, and edge-case tests.

Validates:
- GeoParquet 2.0 (native Parquet GEOMETRY + GeospatialStatistics, with and without `geo` metadata)
- GeoParquet 1.0 / 1.1 (plain BYTE_ARRAY + `geo` metadata + `covering.bbox` row-group pruning)
- Official `geoparquet-validator` conformance on produced GeoParquet 2.0 outputs
- Cross-reader compatibility (PyArrow, DuckDB, GeoPandas, Polars)
- Numerical parity against `exactextract` and Skarve's existing GeoJSON/Arrow paths
- All 4 execution strategies (`auto`, `shared_scan`, `streaming`, `hybrid_spatial`)
- Edge cases: holes, MultiPolygons, null/empty geometries, duplicate IDs, null attributes,
  multiple geometry columns, mixed/non-polygon types, 3D WKB, GEOGRAPHY / non-planar edges,
  unknown/conflicting/mismatched CRS, reprojection, NoData, partial coverage, outside zones,
  multi-band rasters, SKV summary reuse, remote HTTP range reads, truncated/malformed input,
  and CLI ergonomics.
"""
from __future__ import annotations

import functools
import http.server
import json
import math
import os
from pathlib import Path
import socketserver
import subprocess
import sys
import threading

import numpy as np
import pytest
import rasterio
from rasterio.transform import from_origin
from shapely.geometry import LineString, MultiPolygon, Point, Polygon, box

import skarve

_REQUIRE_GP = os.environ.get("SKARVE_REQUIRE_GEOPARQUET", "").strip().lower() in ("1", "true", "yes")
if _REQUIRE_GP:
    import duckdb
    import geopandas as gpd
    import polars as pl
    import pyarrow as pa
    import pyarrow.parquet as pq
else:
    pa = pytest.importorskip("pyarrow")
    pq = pytest.importorskip("pyarrow.parquet")
    gpd = pytest.importorskip("geopandas")
    pl = pytest.importorskip("polars")
    duckdb = pytest.importorskip("duckdb")


REPO_ROOT = Path(__file__).resolve().parents[1]


@pytest.fixture(scope="module", autouse=True)
def _require_geoparquet_feature():
    try:
        skarve.inspect_geoparquet("__probe_nonexistent__.parquet")
    except skarve.EngineError as err:
        if "built without the 'geoparquet' Cargo feature" in str(err):
            if _REQUIRE_GP:
                pytest.fail("SKARVE_REQUIRE_GEOPARQUET=1 but native library was built without --features geoparquet")
            pytest.skip("native library built without --features geoparquet")


def _cli_binary() -> Path:
    candidates: list[Path] = []
    bin_names = ("skarve.exe", "raster-engine.exe") if sys.platform == "win32" else ("skarve", "raster-engine")
    if env_cli := os.environ.get("SKARVE_CLI"):
        candidates.append(Path(env_cli))
    if env_lib := os.environ.get("SKARVE_LIBRARY"):
        lib_dir = Path(env_lib).resolve().parent
        for name in bin_names:
            candidates.append(lib_dir / name)
    for profile in ("release", "debug"):
        for name in bin_names:
            candidates.append(REPO_ROOT / "target" / profile / name)
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    pytest.skip("skarve CLI binary not built")


def _make_geotiff(
    path: Path,
    *,
    width: int = 128,
    height: int = 128,
    origin_x: float = 0.0,
    origin_y: float = 128.0,
    pixel_size: float = 1.0,
    crs: str = "EPSG:3857",
    bands: int = 1,
    nodata: float | None = -9999.0,
    tiled: bool = True,
    block_size: int = 64,
) -> Path:
    rng = np.random.default_rng(42)
    data = rng.uniform(1.0, 100.0, size=(bands, height, width)).astype(np.float32)
    if nodata is not None:
        # Inject deterministic NoData block in top-left corner
        data[:, 0:8, 0:8] = nodata
    profile = {
        "driver": "GTiff",
        "height": height,
        "width": width,
        "count": bands,
        "dtype": "float32",
        "crs": crs,
        "transform": from_origin(origin_x, origin_y, pixel_size, pixel_size),
        "nodata": nodata,
    }
    if tiled:
        profile.update(tiled=True, blockxsize=block_size, blockysize=block_size)
    with rasterio.open(path, "w", **profile) as dst:
        dst.write(data)
    return path


def _make_zones_gdf(crs: str = "EPSG:3857") -> gpd.GeoDataFrame:
    geoms = [
        # Simple interior square
        box(10.5, 10.5, 25.25, 25.75),
        # Polygon with a hole
        Polygon(
            [(30, 30), (60, 30), (60, 60), (30, 60), (30, 30)],
            [[(40, 40), (50, 40), (50, 50), (40, 50), (40, 40)]],
        ),
        # MultiPolygon
        MultiPolygon([box(70.2, 10.3, 82.8, 22.7), box(85.0, 30.0, 95.5, 40.5)]),
        # Overlaps NoData corner (top-left in raster y=[120..128], x=[0..8])
        box(0.0, 118.0, 12.0, 128.0),
        # Partially outside raster
        box(120.0, 10.0, 140.0, 30.0),
        # Completely outside raster
        box(500.0, 500.0, 520.0, 520.0),
    ]
    return gpd.GeoDataFrame(
        {
            "municipality_id": ["m0", "m1", "m2", "m3", "m4", "m5"],
            "region": ["north", "south", None, "west", "east", "outside"],
            "pop_weight": [10, 20, 30, None, 50, 60],
        },
        geometry=geoms,
        crs=crs,
    )


def _write_geoparquet_20(gdf: gpd.GeoDataFrame, path: Path, row_group_size: int | None = None):
    kwargs = {"schema_version": "2.0.0"}
    if row_group_size is not None:
        kwargs["row_group_size"] = row_group_size
    gdf.to_parquet(path, **kwargs)


def _write_geoparquet_11(gdf: gpd.GeoDataFrame, path: Path, row_group_size: int | None = None):
    kwargs = {"schema_version": "1.1.0", "write_covering_bbox": True}
    if row_group_size is not None:
        kwargs["row_group_size"] = row_group_size
    gdf.to_parquet(path, **kwargs)


def _write_native_only_parquet_20(gdf: gpd.GeoDataFrame, path: Path):
    """Write a native Parquet 2.11 GEOMETRY file WITHOUT any `geo` KV metadata using DuckDB 2.0."""
    tmp = path.with_suffix(".tmp.parquet")
    gdf.to_parquet(tmp, schema_version="2.0.0")
    con = duckdb.connect()
    con.execute("INSTALL spatial; LOAD spatial;")
    con.execute(
        f"COPY (SELECT * FROM read_parquet('{tmp}')) TO '{path}' (FORMAT parquet, GEOPARQUET_VERSION 'NONE')"
    )
    tmp.unlink()


class _RangeHTTPHandler(http.server.SimpleHTTPRequestHandler):
    def do_HEAD(self):
        path = self.translate_path(self.path)
        if not os.path.isfile(path):
            self.send_error(404)
            return
        size = os.path.getsize(path)
        self.send_response(200)
        self.send_header("Content-Length", str(size))
        self.send_header("Accept-Ranges", "bytes")
        self.end_headers()

    def do_GET(self):
        path = self.translate_path(self.path)
        if not os.path.isfile(path):
            self.send_error(404)
            return
        size = os.path.getsize(path)
        rng = self.headers.get("Range")
        if rng and rng.startswith("bytes="):
            s_str, e_str = rng[6:].split("-", 1)
            start = int(s_str)
            end = int(e_str) if e_str else size - 1
            end = min(end, size - 1)
            length = end - start + 1
            with open(path, "rb") as f:
                f.seek(start)
                body = f.read(length)
            self.send_response(206)
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
            self.send_header("Content-Length", str(length))
            self.end_headers()
            self.wfile.write(body)
        else:
            with open(path, "rb") as f:
                body = f.read()
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    def log_message(self, format, *args):
        pass


def test_geoparquet_20_11_native_only_and_exactextract_parity(tmp_path: Path):
    raster = _make_geotiff(tmp_path / "pop.tif", crs="EPSG:3857")
    gdf = _make_zones_gdf(crs="EPSG:3857")

    gp20 = tmp_path / "zones_v20.parquet"
    gp11 = tmp_path / "zones_v11.parquet"
    gp_native = tmp_path / "zones_native_only.parquet"
    _write_geoparquet_20(gdf, gp20)
    _write_geoparquet_11(gdf, gp11)
    _write_native_only_parquet_20(gdf, gp_native)

    # Inspect metadata
    info20 = skarve.inspect_geoparquet(gp20)
    assert info20["primary_column"] == "geometry"
    assert info20["has_native_geospatial_stats"] is True
    assert info20["geometry_columns"][0]["native_logical_type"] == "GEOMETRY"

    info_native = skarve.inspect_geoparquet(gp_native)
    assert info_native["geoparquet_version"] is None
    assert info_native["primary_column"] == "geometry"
    assert info_native["geometry_columns"][0]["native_logical_type"] == "GEOMETRY"

    # Run all three input variants
    res20 = skarve.cleave(raster=raster, zones=gp20, id_column="municipality_id", stats=["sum", "mean", "min", "max", "count"])
    res11 = skarve.cleave(raster=raster, zones=gp11, id_column="municipality_id", stats=["sum", "mean", "min", "max", "count"])
    res_native = skarve.cleave(raster=raster, zones=gp_native, id_column="municipality_id", stats=["sum", "mean", "min", "max", "count"])

    assert isinstance(res20, pa.RecordBatch)
    assert res20.num_rows == len(gdf)
    assert res20.column("zone_id").to_pylist() == gdf["municipality_id"].tolist()

    # Exact bit-for-bit parity across GeoParquet 2.0, 1.1, and native-only 2.0!
    for col in ("zone_id", "status", "fractional_sum", "coverage_weighted_mean", "min", "max", "valid_cell_count"):
        assert res20.column(col).to_pylist() == res11.column(col).to_pylist()
        assert res20.column(col).to_pylist() == res_native.column(col).to_pylist()

    # Independent parity against Skarve zonal_stats (separate direct zonal engine path)
    zs_df = skarve.zonal_stats(
        gdf,
        raster,
        stats=["sum", "mean", "min", "max"],
        include=["municipality_id"],
        output="records",
    )
    for i in range(len(gdf)):
        s_sum = res20.column("fractional_sum")[i].as_py()
        z_sum = float(zs_df[i]["sum"])
        assert math.isclose(s_sum, z_sum, rel_tol=1e-12, abs_tol=1e-12), f"row {i} sum: {s_sum} vs {z_sum}"
        s_mean = res20.column("coverage_weighted_mean")[i].as_py()
        z_mean = zs_df[i]["mean"]
        if z_mean is None or (isinstance(z_mean, float) and math.isnan(z_mean)):
            assert s_mean is None
        else:
            assert math.isclose(s_mean, float(z_mean), rel_tol=1e-12, abs_tol=1e-12)

    # Independent external oracle parity against exactextract when installed
    try:
        import exactextract
    except ImportError:
        exactextract = None
    if exactextract is not None:
        ee_df = exactextract.exact_extract(
            str(raster),
            gdf,
            ["sum", "mean", "min", "max"],
            include_cols=["municipality_id"],
            output="pandas",
        )
        for i in range(len(gdf)):
            s_sum = res20.column("fractional_sum")[i].as_py()
            e_sum = float(ee_df["sum"].iloc[i])
            assert math.isclose(s_sum, e_sum, rel_tol=1e-6, abs_tol=1e-5), f"row {i} sum: {s_sum} vs {e_sum}"
            s_mean = res20.column("coverage_weighted_mean")[i].as_py()
            e_mean = ee_df["mean"].iloc[i]
            if np.isnan(e_mean):
                assert s_mean is None
            else:
                assert math.isclose(s_mean, float(e_mean), rel_tol=1e-6, abs_tol=1e-5)


def test_enriched_geoparquet_20_output_validated_by_official_validator_and_readers(tmp_path: Path):
    raster = _make_geotiff(tmp_path / "pop.tif", crs="EPSG:4326", origin_x=0.0, origin_y=12.8, pixel_size=0.1)
    geoms = [
        box(1.0, 1.0, 3.0, 3.0),
        box(4.0, 4.0, 6.0, 6.0),
        MultiPolygon([box(7.0, 7.0, 8.0, 8.0), box(9.0, 9.0, 10.0, 10.0)]),
    ]
    gdf = gpd.GeoDataFrame(
        {"municipality_id": ["a", "b", "c"], "label": ["Alpha", None, "Gamma"]},
        geometry=geoms,
        crs="EPSG:4326",
    )
    zones_in = tmp_path / "zones.parquet"
    _write_geoparquet_20(gdf, zones_in)

    out_geo = tmp_path / "enriched_v20.parquet"
    metrics = skarve.cleave(
        raster=raster,
        zones=zones_in,
        id_column="municipality_id",
        passthrough=["municipality_id", "label"],
        stats=["sum", "mean", "min", "max", "count"],
        include_geometry=True,
        output=out_geo,
    )
    assert metrics["output_rows"] == 3
    assert out_geo.is_file()

    # 1. Official geoparquet-validator conformance check (when installed on PATH)
    import shutil
    if shutil.which("geoparquet-validator"):
        val_proc = subprocess.run(
            ["geoparquet-validator", "check", str(out_geo)],
            capture_output=True,
            text=True,
            check=False,
        )
        assert val_proc.returncode == 0, f"geoparquet-validator failed:\n{val_proc.stdout}\n{val_proc.stderr}"

    # 2. Verify native Parquet GEOMETRY + GeospatialStatistics via PyArrow!
    pf = pq.ParquetFile(out_geo)
    assert pf.metadata.row_group(0).column(
        pf.schema_arrow.get_field_index("geometry")
    ).geo_statistics is not None

    # 3. Verify readable by GeoPandas 1.2, Polars 2.2, and DuckDB 2.0!
    import pandas as pd
    read_gdf = gpd.read_parquet(out_geo)
    assert len(read_gdf) == 3
    assert read_gdf["municipality_id"].tolist() == ["a", "b", "c"]
    assert pd.isna(read_gdf["label"].iloc[1])

    # Polars 2.2's native Thrift reader does not yet decode Parquet 2.11 LogicalType::Geometry;
    # zero-copy import via PyArrow succeeds cleanly:
    read_pl = pl.from_arrow(pq.read_table(out_geo))
    assert read_pl.height == 3

    con = duckdb.connect()
    rows = con.execute(f"SELECT municipality_id, fractional_sum FROM read_parquet('{out_geo}')").fetchall()
    assert len(rows) == 3
    assert [r[0] for r in rows] == ["a", "b", "c"]


def test_row_group_pruning_and_all_four_strategies_bit_exact(tmp_path: Path):
    raster = _make_geotiff(tmp_path / "r.tif", width=256, height=256, origin_x=0.0, origin_y=256.0, pixel_size=1.0, crs="EPSG:3857")
    # Build 6 row groups of 50 zones each: 2 inside, 4 completely outside raster extent!
    geoms = []
    ids = []
    for rg in range(6):
        for j in range(50):
            if rg in (1, 4):
                x0 = 10.0 + (j % 10) * 20.0
                y0 = 10.0 + (j // 10) * 40.0
                geoms.append(box(x0, y0, x0 + 15.0, y0 + 15.0))
            else:
                x0 = 5000.0 + rg * 1000.0 + j * 10.0
                geoms.append(box(x0, 5000.0, x0 + 5.0, 5005.0))
            ids.append(f"rg{rg}_z{j}")
    gdf = gpd.GeoDataFrame({"zid": ids}, geometry=geoms, crs="EPSG:3857")
    zones_path = tmp_path / "multi_rg.parquet"
    _write_geoparquet_20(gdf, zones_path, row_group_size=50)

    baseline, m_noprune = skarve.cleave(
        raster=raster,
        zones=zones_path,
        id_column="zid",
        strategy="shared_scan",
        prune_row_groups=False,
        return_metrics=True,
    )
    assert m_noprune["row_groups_total"] == 6
    assert m_noprune["row_groups_pruned"] == 0

    for strat in ("auto", "shared_scan", "streaming", "hybrid_spatial"):
        res, m = skarve.cleave(
            raster=raster,
            zones=zones_path,
            id_column="zid",
            strategy=strat,
            batch_size=32,
            prune_row_groups=True,
            return_metrics=True,
        )
        assert m["row_groups_pruned"] == 4, f"strategy={strat} metrics={m}"
        assert m["zones_pruned"] == 200
        assert m["zones_evaluated"] == 100
        assert res.num_rows == 300
        assert res.column("zone_id").to_pylist() == ids
        for col in ("status", "fractional_sum", "coverage_weighted_mean", "min", "max", "valid_cell_count"):
            assert res.column(col).to_pylist() == baseline.column(col).to_pylist(), f"mismatch in {strat}.{col}"


def test_edge_cases_null_empty_dup_ids_multigeom_3d_geography_crs(tmp_path: Path):
    raster = _make_geotiff(tmp_path / "r.tif", crs="EPSG:3857")

    # 1. Null geometries, empty geometries, outside polygons, duplicate IDs, null attributes
    gdf_nulls = gpd.GeoDataFrame(
        {"id": ["dup", "dup", "empty", "null_geom", "out_poly"], "attr": ["a", None, "c", "d", "e"]},
        geometry=[box(10, 10, 20, 20), box(20, 20, 30, 30), Polygon(), None, box(5000, 5000, 5010, 5010)],
        crs="EPSG:3857",
    )
    p_nulls = tmp_path / "nulls.parquet"
    _write_geoparquet_20(gdf_nulls, p_nulls)
    for prune in (True, False):
        for strat in ("shared_scan", "streaming", "hybrid_spatial"):
            res_nulls = skarve.cleave(
                raster=raster,
                zones=p_nulls,
                id_column="id",
                passthrough=["id", "attr"],
                strategy=strat,
                prune_row_groups=prune,
            )
            assert res_nulls.num_rows == 5
            assert res_nulls.column("id").to_pylist() == ["dup", "dup", "empty", "null_geom", "out_poly"]
            assert res_nulls.column("status").to_pylist() == [
                "ok",
                "ok",
                "empty",
                "empty",
                "outside",
            ], f"status mismatch for prune={prune}, strategy={strat}"

    # Sub-batch inside an active row group containing ONLY empty/null/outside zones
    # (exercises execute_zones_bounded fast short-circuit with batch_size=2!)
    res_short = skarve.cleave(
        raster=raster,
        zones=p_nulls,
        id_column="id",
        strategy="streaming",
        batch_size=2,
        prune_row_groups=True,
    )
    assert res_short.column("status").to_pylist() == ["ok", "ok", "empty", "empty", "outside"]

    # Completely off-raster row group with null/empty: unpruned distinguishes "empty" vs "outside"
    gdf_only_out = gpd.GeoDataFrame(
        {"id": ["empty_only", "null_only", "far_box"]},
        geometry=[Polygon(), None, box(5000, 5000, 5010, 5010)],
        crs="EPSG:3857",
    )
    p_only_out = tmp_path / "only_out.parquet"
    _write_geoparquet_20(gdf_only_out, p_only_out)
    res_only_out = skarve.cleave(
        raster=raster,
        zones=p_only_out,
        id_column="id",
        prune_row_groups=False,
    )
    assert res_only_out.column("status").to_pylist() == ["empty", "empty", "outside"]

    # 2. GEOGRAPHY / non-planar edges MUST fail closed!
    gdf_planar = gpd.GeoDataFrame({"id": ["a"]}, geometry=[box(10, 10, 20, 20)], crs="EPSG:4326")
    p_sph = tmp_path / "spherical.parquet"
    gdf_planar.to_parquet(p_sph, schema_version="1.1.0")
    tbl = pq.read_table(p_sph)
    meta = dict(tbl.schema.metadata)
    geo = json.loads(meta[b"geo"].decode("utf-8"))
    geo["columns"]["geometry"]["edges"] = "spherical"
    meta[b"geo"] = json.dumps(geo).encode("utf-8")
    pq.write_table(tbl.replace_schema_metadata(meta), p_sph)
    with pytest.raises(skarve.EngineError, match="non-planar|GEOGRAPHY|spherical"):
        skarve.cleave(raster=raster, zones=p_sph)

    # 3. Unknown CRS (crs: null / srid:0) MUST fail closed unless explicit crs override is passed!
    gdf_nocrs = gpd.GeoDataFrame({"id": ["a"]}, geometry=[box(10, 10, 20, 20)], crs=None)
    p_nocrs = tmp_path / "nocrs.parquet"
    gdf_nocrs.to_parquet(p_nocrs, schema_version="2.0.0")
    with pytest.raises(skarve.EngineError, match="unknown|undefined CRS"):
        skarve.cleave(raster=raster, zones=p_nocrs)
    res_override = skarve.cleave(raster=raster, zones=p_nocrs, crs="EPSG:3857")
    assert res_override.num_rows == 1
    assert res_override.column("status")[0].as_py() == "ok"

    # 4. CRS mismatch fails closed without reproject=True, succeeds with reproject=True!
    raster_utm = _make_geotiff(
        tmp_path / "utm31n.tif",
        width=64,
        height=64,
        origin_x=500000.0,
        origin_y=5500640.0,
        pixel_size=10.0,
        crs="EPSG:32631",
    )
    # Transform a small box in UTM31N to WGS84 (EPSG:4326)
    gdf_utm = gpd.GeoDataFrame({"id": ["u0"]}, geometry=[box(500100, 5500100, 500300, 5500300)], crs="EPSG:32631")
    gdf_4326 = gdf_utm.to_crs("EPSG:4326")
    p_4326 = tmp_path / "zones_4326.parquet"
    _write_geoparquet_20(gdf_4326, p_4326)
    with pytest.raises(skarve.EngineError, match="does not match|reproject"):
        skarve.cleave(raster=raster_utm, zones=p_4326)
    res_reproj = skarve.cleave(raster=raster_utm, zones=p_4326, id_column="id", reproject=True)
    assert res_reproj.num_rows == 1
    assert res_reproj.column("status")[0].as_py() == "ok"
    assert res_reproj.column("valid_cell_count")[0].as_py() > 0

    # 5. Multiple geometry columns -> explicit geometry_column selection
    gdf_multi = gpd.GeoDataFrame(
        {"id": ["x"], "alt_geom": gpd.GeoSeries([box(40, 40, 50, 50)], crs="EPSG:3857")},
        geometry=[box(10, 10, 20, 20)],
        crs="EPSG:3857",
    )
    p_multi = tmp_path / "multi_geom.parquet"
    _write_geoparquet_20(gdf_multi, p_multi)
    r1 = skarve.cleave(raster=raster, zones=p_multi, geometry_column="geometry")
    r2 = skarve.cleave(raster=raster, zones=p_multi, geometry_column="alt_geom")
    assert r1.column("fractional_sum")[0].as_py() != r2.column("fractional_sum")[0].as_py()

    # 6. Mixed non-polygon geometry (Point) and 3D WKB fail clearly
    gdf_pt = gpd.GeoDataFrame({"id": ["p"]}, geometry=[Point(15, 15)], crs="EPSG:3857")
    p_pt = tmp_path / "point.parquet"
    _write_geoparquet_20(gdf_pt, p_pt)
    with pytest.raises(skarve.EngineError, match="Polygon|MultiPolygon"):
        skarve.cleave(raster=raster, zones=p_pt)

    poly_3d = Polygon([(10, 10, 5), (20, 10, 5), (20, 20, 5), (10, 20, 5), (10, 10, 5)])
    gdf_3d = gpd.GeoDataFrame({"id": ["z3d"]}, geometry=[poly_3d], crs="EPSG:3857")
    p_3d = tmp_path / "poly3d.parquet"
    _write_geoparquet_20(gdf_3d, p_3d)
    with pytest.raises(skarve.EngineError, match="2D WKB"):
        skarve.cleave(raster=raster, zones=p_3d)

    # 7. Truncated / malformed Parquet fails cleanly
    p_bad = tmp_path / "truncated.parquet"
    p_bad.write_bytes(b"PAR1truncated_garbage")
    with pytest.raises(skarve.EngineError):
        skarve.cleave(raster=raster, zones=p_bad)


def test_multiband_skv_remote_http_and_cli(tmp_path: Path):
    # Multi-band GeoTIFF + SKV compilation
    raster = _make_geotiff(tmp_path / "mb.tif", width=128, height=128, bands=3, crs="EPSG:3857")
    skv_path = tmp_path / "mb.skv"
    with skarve.Engine() as eng:
        src = eng.infuse(raster)
        src.compile(skv_path, chunk_edge=64)

    gdf = _make_zones_gdf(crs="EPSG:3857")
    zones_p = tmp_path / "zones.parquet"
    _write_geoparquet_20(gdf, zones_p, row_group_size=2)

    # Multi-band TIFF vs SKV parity
    res_tif = skarve.cleave(raster=raster, zones=zones_p, id_column="municipality_id", bands=[0, 2])
    res_skv, m_skv = skarve.cleave(
        raster=skv_path,
        zones=zones_p,
        id_column="municipality_id",
        bands=[0, 2],
        return_metrics=True,
    )
    assert res_tif.num_rows == len(gdf) * 2
    assert res_tif.column("fractional_sum").to_pylist() == res_skv.column("fractional_sum").to_pylist()
    assert res_tif.column("band").to_pylist() == [0, 2] * len(gdf)

    # Polars return_type
    df_pl = skarve.cleave(raster=raster, zones=zones_p, id_column="municipality_id", return_type="polars")
    assert isinstance(df_pl, pl.DataFrame)
    assert df_pl.height == len(gdf) * 3

    # Remote HTTP GeoParquet + local/remote raster via RangeHTTPHandler
    handler = functools.partial(_RangeHTTPHandler, directory=str(tmp_path))
    with socketserver.TCPServer(("127.0.0.1", 0), handler) as httpd:
        port = httpd.server_address[1]
        t = threading.Thread(target=httpd.serve_forever, daemon=True)
        t.start()
        try:
            url_zones = f"http://127.0.0.1:{port}/zones.parquet"
            info_remote = skarve.inspect_geoparquet(url_zones)
            assert info_remote["num_rows"] == len(gdf)
            res_remote, m_remote = skarve.cleave(
                raster=raster,
                zones=url_zones,
                id_column="municipality_id",
                bands=[0],
                return_metrics=True,
            )
            assert m_remote["vector_network_requests"] >= 2
            assert m_remote["vector_network_bytes"] > 0
            assert res_remote.num_rows == len(gdf)
        finally:
            httpd.shutdown()

    # CLI workflow: `skarve inspect-geoparquet` & `skarve cleave RASTER ZONES.parquet --output ...`
    cli = _cli_binary()
    p_inspect = subprocess.run([str(cli), "inspect-geoparquet", str(zones_p)], capture_output=True, text=True, check=True)
    inspect_json = json.loads(p_inspect.stdout)
    assert inspect_json["ok"] is True
    assert inspect_json["result"]["primary_column"] == "geometry"

    cli_out = tmp_path / "cli_enriched.parquet"
    p_cleave = subprocess.run(
        [
            str(cli),
            "cleave",
            str(raster),
            str(zones_p),
            "--id",
            "municipality_id",
            "--passthrough",
            "municipality_id,region",
            "--stats",
            "sum,mean",
            "--bands",
            "0",
            "--include-geometry",
            "--output",
            str(cli_out),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    cleave_json = json.loads(p_cleave.stdout)
    assert cleave_json["ok"] is True
    assert cleave_json["result"]["output_rows"] == len(gdf)
    assert cli_out.is_file()


class _InstrumentedETagRangeHandler(http.server.SimpleHTTPRequestHandler):
    """HTTP Range handler with strong ETag, If-Match enforcement, and request/byte counters."""

    stats_lock = threading.Lock()
    head_count = 0
    get_count = 0
    bytes_sent = 0
    etag_value = '"skarve-test-v1"'
    flip_etag_after_head = False

    def do_HEAD(self):
        path = self.translate_path(self.path)
        if not os.path.isfile(path):
            self.send_error(404)
            return
        size = os.path.getsize(path)
        with self.stats_lock:
            type(self).head_count += 1
            etag = type(self).etag_value
            if type(self).flip_etag_after_head:
                type(self).etag_value = '"skarve-test-v2-mutated"'
        self.send_response(200)
        self.send_header("Content-Length", str(size))
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("ETag", etag)
        self.end_headers()

    def do_GET(self):
        path = self.translate_path(self.path)
        if not os.path.isfile(path):
            self.send_error(404)
            return
        with self.stats_lock:
            cur_etag = type(self).etag_value
        if_match = self.headers.get("If-Match")
        if if_match and if_match.strip() != cur_etag:
            self.send_response(412)
            self.send_header("ETag", cur_etag)
            self.end_headers()
            return
        size = os.path.getsize(path)
        rng = self.headers.get("Range")
        if rng and rng.startswith("bytes="):
            s_str, e_str = rng[6:].split("-", 1)
            start = int(s_str)
            end = int(e_str) if e_str else size - 1
            end = min(end, size - 1)
            length = end - start + 1
            with open(path, "rb") as f:
                f.seek(start)
                body = f.read(length)
            with self.stats_lock:
                type(self).get_count += 1
                type(self).bytes_sent += len(body)
            self.send_response(206)
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
            self.send_header("Content-Length", str(length))
            self.send_header("ETag", cur_etag)
            self.end_headers()
            self.wfile.write(body)
        else:
            with open(path, "rb") as f:
                body = f.read()
            with self.stats_lock:
                type(self).get_count += 1
                type(self).bytes_sent += len(body)
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("ETag", cur_etag)
            self.end_headers()
            self.wfile.write(body)

    def log_message(self, format, *args):
        pass


def test_priority1_bounded_execution_stress_and_arrow_passthrough(tmp_path: Path):
    raster = _make_geotiff(tmp_path / "stress.tif", width=128, height=128, crs="EPSG:3857")
    # Build 200 pathological polygons: 500 vertices each, heavily overlapping, plus 12 KiB attributes.
    angles = np.linspace(0, 2 * np.pi, 500, endpoint=False)
    geoms = []
    ids = []
    payloads = []
    big_attr = "A" * 12_000
    for i in range(200):
        cx = 30.0 + (i % 15) * 4.0
        cy = 30.0 + (i // 15) * 4.0
        r = 25.0
        coords = [(cx + r * math.cos(a), cy + r * math.sin(a)) for a in angles]
        coords.append(coords[0])
        geoms.append(Polygon(coords))
        ids.append(f"p_{i}")
        payloads.append(f"{i}:{big_attr}")

    gdf = gpd.GeoDataFrame({"id": ids, "blob": payloads}, geometry=geoms, crs="EPSG:3857")
    zones_p = tmp_path / "pathological.parquet"
    _write_geoparquet_20(gdf, zones_p, row_group_size=50)

    # Generous SharedScan baseline (also verifies zero-temp-file Arrow C passthrough + GeoPandas return!)
    base_gdf, m_base = skarve.cleave(
        raster=raster,
        zones=zones_p,
        id_column="id",
        passthrough=["id", "blob"],
        include_geometry=True,
        strategy="shared_scan",
        return_type="geopandas",
        return_metrics=True,
    )
    assert isinstance(base_gdf, gpd.GeoDataFrame)
    assert len(base_gdf) == 200
    assert base_gdf["id"].tolist() == ids
    assert base_gdf["blob"].iloc[0].startswith("0:AAA")
    assert m_base["peak_tracked_bytes"] > 0
    assert m_base["process_peak_rss_bytes"] is not None
    assert m_base["adaptive_fallbacks"] == 0

    # Impossible working_bytes (< 16 MiB GeoTIFF source reserve) fails closed cleanly
    with pytest.raises(skarve.EngineError, match="minimum feasible budget"):
        skarve.cleave(
            raster=raster,
            zones=zones_p,
            id_column="id",
            budget={"working_bytes": 6 << 20},
        )

    # Tight budget (22 MiB working = ~4 MiB headroom above 16 MiB GeoTIFF reserve, 1 MiB geometry):
    # Auto MUST pick Streaming, clamp batch size, never exceed working_bytes in peak_tracked_bytes,
    # and match SharedScan bit-for-bit!
    tight = {"working_bytes": 22 << 20, "geometry_bytes": 1 << 20, "tile_bytes": 2 << 20, "output_bytes": 512 * 1024}
    bounded_rb, m_bounded = skarve.cleave(
        raster=raster,
        zones=zones_p,
        id_column="id",
        passthrough=["id", "blob"],
        strategy="auto",
        batch_size=16384,
        budget=tight,
        return_metrics=True,
    )
    assert m_bounded["strategy_used"] == "streaming"
    assert m_bounded["experimental_strategy"] is False
    assert m_bounded["effective_batch_size"] < 200
    assert m_bounded["peak_tracked_bytes"] <= tight["working_bytes"]
    assert bounded_rb.column("id").to_pylist() == ids
    assert bounded_rb.column("fractional_sum").to_pylist() == base_gdf["fractional_sum"].tolist()

    # Forced SharedScan under tiny geometry budget (256 KiB) triggers safe adaptive fallback
    tiny_geom = dict(tight, geometry_bytes=256 * 1024)
    fb_rb, m_fb = skarve.cleave(
        raster=raster,
        zones=zones_p,
        id_column="id",
        strategy="shared_scan",
        budget=tiny_geom,
        return_metrics=True,
    )
    assert m_fb["adaptive_fallbacks"] > 0
    assert fb_rb.column("fractional_sum").to_pylist() == base_gdf["fractional_sum"].tolist()


def test_priority2_remote_coalescing_footer_cache_etag_and_page_pruning(tmp_path: Path):
    raster = _make_geotiff(tmp_path / "r.tif", width=128, height=128, crs="EPSG:3857")

    # 1. Build a 20,000-zone GeoParquet 2.0 across 20 row groups where only RG 0..1 intersect raster [0..128]
    # and RG 2..19 are far outside [500..2500] — verifies coalesced range reads NEVER over-download!
    geoms = []
    ids = []
    for rg in range(20):
        base = 10.0 + rg * 50.0 if rg < 2 else 500.0 + rg * 100.0
        for j in range(1000):
            x = base + (j % 25) * 1.5
            y = 10.0 + (j // 25) * 1.5
            geoms.append(box(x, y, x + 1.0, y + 1.0))
            ids.append(f"z_{rg}_{j}")
    gdf_rg = gpd.GeoDataFrame({"id": ids}, geometry=geoms, crs="EPSG:3857")
    p_remote = tmp_path / "remote_pruned.parquet"
    _write_geoparquet_20(gdf_rg, p_remote, row_group_size=1000)
    file_bytes = p_remote.stat().st_size

    # 2. Build a single-row-group GeoParquet 1.1 with covering.bbox + small data pages (page index!)
    # spatially sorted so query [0..128] touches only first ~15% of data pages inside the single RG.
    geoms_pg = []
    ids_pg = []
    for i in range(4000):
        x = float(i) * 0.5  # spans 0..2000; raster covers 0..128 (first ~256 rows!)
        geoms_pg.append(box(x, 10.0, x + 0.4, 20.0))
        ids_pg.append(f"pg_{i}")
    gdf_pg = gpd.GeoDataFrame({"id": ids_pg}, geometry=geoms_pg, crs="EPSG:3857")
    p_pages = tmp_path / "page_pruned.parquet"
    # Write GeoParquet 1.1 with covering.bbox AND tiny 2 KiB data pages + Parquet Page Index!
    gdf_pg.to_parquet(
        p_pages,
        schema_version="1.1.0",
        write_covering_bbox=True,
        row_group_size=4000,
        data_page_size=2048,
        write_page_index=True,
    )

    info_pg = skarve.inspect_geoparquet(p_pages)
    assert info_pg["num_row_groups"] == 1
    assert info_pg["has_bbox_covering"] is True
    assert info_pg["has_page_index"] is True

    # Test page-level pruning on cleave_geoparquet & exact parity with prune_pages=False
    rb_pp, m_pp = skarve.cleave(
        raster=raster, zones=p_pages, id_column="id", prune_pages=True, return_metrics=True
    )
    rb_nopp, m_nopp = skarve.cleave(
        raster=raster, zones=p_pages, id_column="id", prune_pages=False, return_metrics=True
    )
    assert m_pp["pages_total"] > 1
    assert m_pp["pages_pruned"] > 0
    assert m_pp["zones_page_pruned"] > 2000
    assert rb_pp.column("fractional_sum").to_pylist() == rb_nopp.column("fractional_sum").to_pylist()
    assert rb_pp.column("zone_id").to_pylist() == rb_nopp.column("zone_id").to_pylist()
    # Without page pruning, conservative per-zone WKB bbox rejection should still catch outside zones!
    assert m_nopp["zones_bbox_rejected"] > 3000

    # Serve over HTTP with strong ETag + If-Match validation + byte/request counters
    class Handler(_InstrumentedETagRangeHandler):
        head_count = 0
        get_count = 0
        bytes_sent = 0
        etag_value = '"skarve-v1"'
        flip_etag_after_head = False

    handler = functools.partial(Handler, directory=str(tmp_path))
    with socketserver.TCPServer(("127.0.0.1", 0), handler) as httpd:
        port = httpd.server_address[1]
        t = threading.Thread(target=httpd.serve_forever, daemon=True)
        t.start()
        try:
            url = f"http://127.0.0.1:{port}/remote_pruned.parquet"
            with skarve.Engine() as eng:
                # 1st query: cold footer read + coalesced active & pruned column fetches
                r1, m1 = eng.cleave_geoparquet(
                    raster=raster, zones=url, id_column="id", return_metrics=True
                )
                assert m1["row_groups_pruned"] == 18
                assert m1["zones_pruned"] == 18_000
                # Crucial regression check for Bug #9: MUST fetch far less than full file size!
                assert m1["vector_network_bytes"] < file_bytes, (
                    f"remote read over-fetched: {m1['vector_network_bytes']} >= file size {file_bytes}"
                )
                assert m1["vector_remote_io"]["metadata_cache_hits"] == 0
                assert m1["vector_remote_io"]["coalesced_ranges"] <= m1["vector_remote_io"]["raw_column_chunks"]

                # 2nd query on SAME session: footer cache hit (0 metadata GETs!)
                r2, m2 = eng.cleave_geoparquet(
                    raster=raster, zones=url, id_column="id", return_metrics=True
                )
                assert m2["vector_remote_io"]["metadata_cache_hits"] == 1
                assert m2["vector_remote_io"]["metadata_requests"] == 0
                assert r1.column("fractional_sum").to_pylist() == r2.column("fractional_sum").to_pylist()

            # Version consistency check: mutate ETag after HEAD -> If-Match MUST fail closed with 412!
            Handler.flip_etag_after_head = True
            with pytest.raises(skarve.EngineError, match="412|version changed"):
                skarve.cleave(raster=raster, zones=url, id_column="id")
            Handler.flip_etag_after_head = False
        finally:
            httpd.shutdown()


def test_priority3_standalone_vector_engine_and_duckdb_parity(tmp_path: Path):
    from shapely.geometry import MultiLineString, MultiPoint

    # Build mixed geometry dataset (Points, MultiPoints, LineStrings, MultiLineStrings, Polygons, MultiPolygons)
    geoms = [
        Point(2.0, 2.0),                                         # inside L-shape
        Point(7.5, 7.5),                                         # inside L-shape concave notch (exact reject!)
        MultiPoint([(1.0, 8.0), (50.0, 50.0)]),                  # hits upper arm of L-shape
        LineString([(0.0, 0.0), (10.0, 10.0)]),                  # passes through lower-left arm
        LineString([(6.0, 6.0), (9.0, 9.0)]),                    # entirely inside notch (exact reject!)
        MultiLineString([[(2.0, 5.0), (2.0, 9.0)], [(90.0, 90.0), (95.0, 95.0)]]),  # hits upper arm
        box(1.0, 6.0, 3.5, 9.0),                                 # inside upper arm
        MultiPolygon([box(6.0, 1.0, 9.0, 3.0), box(80.0, 80.0, 85.0, 85.0)]),       # hits lower arm
        box(500.0, 500.0, 520.0, 520.0),                         # RG 1: pruned!
        Point(600.0, 600.0),                                     # RG 1: pruned!
    ]
    gdf = gpd.GeoDataFrame(
        {"fid": list(range(len(geoms))), "kind": [g.geom_type for g in geoms], "score": [float(i) * 1.5 for i in range(len(geoms))]},
        geometry=geoms,
        crs="EPSG:3857",
    )
    gp = tmp_path / "mixed_vector.parquet"
    _write_geoparquet_20(gdf, gp, row_group_size=8)

    l_poly = Polygon([(0, 0), (10, 0), (10, 4), (4, 4), (4, 10), (0, 10), (0, 0)])

    # 1. Standalone polygon query in Python (GeoPandas & Polars & Arrow returns)
    res_gpd, m_poly = skarve.query_geoparquet(
        gp,
        polygon=l_poly,
        columns=["fid", "kind", "score"],
        return_type="geopandas",
        return_metrics=True,
    )
    assert isinstance(res_gpd, gpd.GeoDataFrame)
    assert m_poly["row_groups_pruned"] == 1
    assert m_poly["features_exact_rejected"] >= 2

    # Independent oracle parity against DuckDB Spatial ST_Intersects!
    con = duckdb.connect()
    con.execute("INSTALL spatial; LOAD spatial;")
    duck_fids = [
        r[0]
        for r in con.execute(
            f"SELECT fid FROM read_parquet('{gp}') WHERE ST_Intersects(geometry, ST_GeomFromText('{l_poly.wkt}')) ORDER BY fid"
        ).fetchall()
    ]
    assert sorted(res_gpd["fid"].tolist()) == duck_fids

    # 2. Exact bbox query parity against DuckDB Spatial ST_Intersects(geometry, ST_MakeEnvelope(...))
    bbox = (0.0, 6.0, 2.5, 8.5)
    res_bb = skarve.query_geoparquet(gp, bbox=bbox, columns=["fid"], include_geometry=False, return_type="polars")
    assert isinstance(res_bb, pl.DataFrame)
    assert "geometry" not in res_bb.columns
    duck_bb_fids = [
        r[0]
        for r in con.execute(
            f"SELECT fid FROM read_parquet('{gp}') WHERE ST_Intersects(geometry, ST_MakeEnvelope({bbox[0]}, {bbox[1]}, {bbox[2]}, {bbox[3]})) ORDER BY fid"
        ).fetchall()
    ]
    assert sorted(res_bb["fid"].to_list()) == duck_bb_fids

    # 3. Output GeoParquet 2.0 validation via geoparquet-validator (when installed on PATH)
    import shutil
    out_vec = tmp_path / "extracted_v20.parquet"
    m_out = skarve.query_geoparquet(gp, polygon=l_poly, columns=["fid", "kind"], output=out_vec)
    assert m_out["features_matched"] == len(duck_fids)
    if shutil.which("geoparquet-validator"):
        val = subprocess.run(["geoparquet-validator", "check", str(out_vec)], capture_output=True, text=True)
        assert val.returncode == 0, f"geoparquet-validator failed:\n{val.stdout}\n{val.stderr}"

    # 4. Limit + explicit CRS mismatch fail-closed + reproject_filter=True
    res_lim = skarve.query_geoparquet(gp, polygon=l_poly, limit=2)
    assert res_lim.num_rows == 2
    with pytest.raises(skarve.EngineError, match="does not match"):
        skarve.query_geoparquet(gp, bbox=(0.0, 0.0, 0.001, 0.001), filter_crs="EPSG:4326")
    res_reproj, m_rep = skarve.query_geoparquet(
        gp,
        bbox=(0.0, 0.0, 0.001, 0.001),
        filter_crs="EPSG:4326",
        reproject_filter=True,
        return_metrics=True,
    )
    assert m_rep["filter_reprojected"] is True
    assert res_reproj.num_rows == 8

    # 5. CLI `skarve query-geoparquet`
    cli = _cli_binary()
    poly_file = tmp_path / "l_poly.json"
    poly_file.write_text(json.dumps(l_poly.__geo_interface__))
    cli_vec_out = tmp_path / "cli_vec.parquet"
    p_cli = subprocess.run(
        [
            str(cli),
            "query-geoparquet",
            str(gp),
            "--polygon",
            str(poly_file),
            "--columns",
            "fid,kind",
            "--output",
            str(cli_vec_out),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    cli_json = json.loads(p_cli.stdout)
    assert cli_json["ok"] is True
    assert cli_json["result"]["features_matched"] == len(duck_fids)
    assert pq.read_table(cli_vec_out).num_rows == len(duck_fids)

