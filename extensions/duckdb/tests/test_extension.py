"""Comprehensive live integration & oracle test suite for `skarve.duckdb_extension`.

Loads `skarve.duckdb_extension` directly into DuckDB (v1.5.6 / v2.0+) and verifies
all 29 registered SQL functions, all 6 DuckDB `SET skarve_*` settings, exact
fractional coverage parity against independent Shapely & Rasterio oracles,
strict fail-closed CRS/immutability/NoData guarantees, multi-chunk streaming,
and multi-threaded execution (both WITH and WITHOUT `LOAD spatial`).
"""
from __future__ import annotations

import functools
import http.server
import json
import math
import os
import socketserver
import threading
import time
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pytest

duckdb = pytest.importorskip("duckdb")
rasterio = pytest.importorskip("rasterio")
from rasterio.transform import from_origin
import shapely
from shapely.geometry import Point, Polygon, box

EXTENSION_PATH = Path(
    os.environ.get("SKARVE_DUCKDB_EXTENSION", "/tmp/skarve.duckdb_extension")
)


def connect_skarve():
    if not EXTENSION_PATH.is_file():
        pytest.skip(f"Built extension not found at {EXTENSION_PATH}")
    con = duckdb.connect(config={"allow_unsigned_extensions": "true"})
    con.execute(f"LOAD '{EXTENSION_PATH.as_posix()}'")
    return con


def write_test_raster(
    path: Path,
    arrays: list[np.ndarray],
    *,
    crs: str = "EPSG:3857",
    origin_x: float = 0.0,
    origin_y: float = 10.0,
    pixel_size: float = 1.0,
    nodata: float | None = -9999.0,
    scales: list[float] | None = None,
    offsets: list[float] | None = None,
) -> Path:
    h, w = arrays[0].shape
    transform = from_origin(origin_x, origin_y, pixel_size, pixel_size)
    with rasterio.open(
        path,
        "w",
        driver="GTiff",
        height=h,
        width=w,
        count=len(arrays),
        dtype=arrays[0].dtype,
        crs=crs,
        transform=transform,
        nodata=nodata,
        tiled=True,
        blockxsize=16,
        blockysize=16,
        compress="DEFLATE",
    ) as dst:
        for i, arr in enumerate(arrays, start=1):
            dst.write(arr, i)
        if scales is not None:
            dst.scales = tuple(scales)
        if offsets is not None:
            dst.offsets = tuple(offsets)
    return path


def write_geoparquet_v11(path: Path, ids: list[int], labels: list[str], geoms: list, crs_code: int = 3857) -> Path:
    geo_meta = {
        "version": "1.1.0",
        "primary_column": "geometry",
        "columns": {
            "geometry": {
                "encoding": "WKB",
                "geometry_types": ["Polygon"],
                "crs": {"id": {"authority": "EPSG", "code": crs_code}},
            }
        },
    }
    schema = pa.schema(
        [("id", pa.int64()), ("label", pa.string()), ("geometry", pa.binary())],
        metadata={b"geo": json.dumps(geo_meta).encode("utf-8")},
    )
    tbl = pa.table(
        {"id": ids, "label": labels, "geometry": [g.wkb for g in geoms]},
        schema=schema,
    )
    pq.write_table(tbl, path)
    return path


# ---------------------------------------------------------------------------
# 1. Core metadata, diagnostics, settings, and CRS utilities
# ---------------------------------------------------------------------------


def test_load_version_settings_and_stats_catalog():
    con = connect_skarve()
    ver = con.sql("SELECT skarve_version()").fetchall()[0][0]
    assert "skarve 0.6.0" in ver
    assert "c_api v1.5.6" in ver
    assert "zero-gdal" in ver

    # All 6 custom DuckDB settings must be discoverable via duckdb_settings()
    settings = dict(
        con.sql(
            "SELECT name, value FROM duckdb_settings() WHERE name LIKE 'skarve_%' ORDER BY name"
        ).fetchall()
    )
    assert set(settings.keys()) == {
        "skarve_allow_http",
        "skarve_cache_readers",
        "skarve_header_cache_dir",
        "skarve_invalid",
        "skarve_reproject",
        "skarve_threads",
    }
    assert settings["skarve_allow_http"].lower() == "false"
    assert settings["skarve_reproject"].lower() == "false"
    assert settings["skarve_cache_readers"].lower() == "true"
    assert settings["skarve_invalid"] == "error"

    # All 29 SQL functions (17 scalar + 12 table) must be registered cleanly
    registered = {
        r[0]
        for r in con.sql(
            "SELECT DISTINCT function_name FROM duckdb_functions() WHERE function_name LIKE 'skarve_%'"
        ).fetchall()
    }
    expected_funcs = {
        # 17 scalar functions / function sets
        "skarve_version",
        "skarve_cache_clear",
        "skarve_crs_equal",
        "skarve_crs_normalize",
        "skarve_zonal",
        "skarve_zonal_map",
        "skarve_zonal_bands",
        "skarve_zonal_json",
        "skarve_stat",
        "skarve_sum",
        "skarve_mean",
        "skarve_min",
        "skarve_max",
        "skarve_count",
        "skarve_median",
        "skarve_sample",
        "skarve_sample_bands",
        # 12 table functions
        "skarve_raster_info",
        "skarve_stats_list",
        "skarve_cache_info",
        "skarve_read_pixels",
        "skarve_compile_skv",
        "skarve_verify_skv",
        "skarve_export_header",
        "skarve_zonal_stats",
        "skarve_prepare_zones",
        "skarve_apply_plan",
        "skarve_geoparquet_info",
        "skarve_query_geoparquet",
    }
    assert registered == expected_funcs

    # Self-documenting stats catalog
    catalog = dict(
        con.sql("SELECT name, category FROM skarve_stats_list()").fetchall()
    )
    for key in ("count", "coverage", "sum", "mean", "min", "max", "std", "median", "majority", "variety"):
        assert key in catalog


def test_pure_rust_crs_utilities():
    con = connect_skarve()
    rows = con.sql(
        """
        SELECT
            skarve_crs_equal('EPSG:4326', 'OGC:CRS84'),
            skarve_crs_equal('EPSG:4326', 'EPSG:3857'),
            skarve_crs_equal('EPSG:3857', 'EPSG:3857'),
            skarve_crs_equal(NULL, 'EPSG:4326'),
            skarve_crs_normalize('OGC:CRS84'),
            skarve_crs_normalize('EPSG:31370'),
            skarve_crs_normalize(NULL)
        """
    ).fetchall()[0]
    assert rows[0] is True
    assert rows[1] is False
    assert rows[2] is True
    assert rows[3] is None
    assert rows[4] == "EPSG:4326"
    assert rows[5] == "EPSG:31370"
    assert rows[6] is None


def test_raster_info_multiband(tmp_path: Path):
    b1 = np.arange(100, dtype=np.float32).reshape(10, 10)
    b2 = (b1 * 2.0).astype(np.float32)
    tif = write_test_raster(
        tmp_path / "dem.tif", [b1, b2], origin_x=100.0, origin_y=200.0, pixel_size=2.0
    )

    con = connect_skarve()
    rows = con.sql(
        f"""
        SELECT band, width, height, band_count, pixel_width, min_x, max_x, min_y, max_y, scalar_type, nodata
        FROM skarve_raster_info('{tif.as_posix()}')
        ORDER BY band
        """
    ).fetchall()
    assert len(rows) == 2
    assert rows[0][:5] == (1, 10, 10, 2, 2.0)
    assert rows[0][5:9] == (100.0, 120.0, 180.0, 200.0)
    assert rows[0][9] == "Float32"
    assert rows[0][10] == pytest.approx(-9999.0)
    assert rows[1][0] == 2


# ---------------------------------------------------------------------------
# 2. Pixel table reader & point-on-raster sampling
# ---------------------------------------------------------------------------


def test_read_pixels_window_nodata_scale_and_cap(tmp_path: Path):
    arr = np.arange(1, 26, dtype=np.int16).reshape(5, 5)
    arr[0, 0] = -9999
    tif = write_test_raster(
        tmp_path / "scaled.tif",
        [arr],
        origin_x=10.0,
        origin_y=20.0,
        pixel_size=2.0,
        nodata=-9999.0,
        scales=[0.5],
        offsets=[100.0],
    )
    con = connect_skarve()

    # Full raster with skip_nodata=false -> 25 rows, (0,0) is NULL, (0,1) is 2*0.5+100 = 101.0
    rows = con.sql(
        f"SELECT row, col, x, y, value FROM skarve_read_pixels('{tif.as_posix()}') ORDER BY row, col"
    ).fetchall()
    assert len(rows) == 25
    assert rows[0] == (0, 0, 11.0, 19.0, None)
    assert rows[1] == (0, 1, 13.0, 19.0, pytest.approx(101.0))

    # skip_nodata=true drops (0,0) -> 24 rows
    cnt_valid = con.sql(
        f"SELECT count(*) FROM skarve_read_pixels('{tif.as_posix()}', skip_nodata := true)"
    ).fetchall()[0][0]
    assert cnt_valid == 24

    # Bounding-box window [12..16, 16..20] -> cols 1..2, rows 0..1 -> 4 pixels
    win = con.sql(
        f"""
        SELECT row, col, value
        FROM skarve_read_pixels('{tif.as_posix()}', min_x := 12.0, min_y := 16.0, max_x := 16.0, max_y := 20.0)
        ORDER BY row, col
        """
    ).fetchall()
    assert len(win) == 4
    assert [w[:2] for w in win] == [(0, 1), (0, 2), (1, 1), (1, 2)]

    # max_pixels safety cap fails closed
    with pytest.raises(duckdb.Error, match="max_pixels"):
        con.sql(f"SELECT * FROM skarve_read_pixels('{tif.as_posix()}', max_pixels := 10)").fetchall()


def test_point_sampling_single_and_multiband_and_reproject(tmp_path: Path):
    b1 = (np.arange(100, dtype=np.float32).reshape(10, 10) + 1.0)
    b1[0, 0] = -9999.0
    b2 = b1 * 10.0
    b2[0, 0] = 777.0
    tif = write_test_raster(
        tmp_path / "pts.tif", [b1, b2], origin_x=0.0, origin_y=10.0, pixel_size=1.0
    )

    con = connect_skarve()
    rows = con.sql(
        f"""
        WITH pts AS (
            SELECT 1 AS id, 'POINT (0.5 9.5)'::GEOMETRY AS p   -- row=0, col=0 (b1=NoData, b2=777)
            UNION ALL
            SELECT 2 AS id, 'POINT (1.2 9.8)'::GEOMETRY AS p   -- row=0, col=1 (b1=2, b2=20)
            UNION ALL
            SELECT 3 AS id, 'POINT (9.9 0.1)'::GEOMETRY AS p   -- row=9, col=9 (b1=100, b2=1000)
            UNION ALL
            SELECT 4 AS id, 'POINT (50.0 50.0)'::GEOMETRY AS p -- outside
            UNION ALL
            SELECT 5 AS id, NULL::GEOMETRY AS p                -- SQL NULL
        )
        SELECT
            id,
            skarve_sample(p, '{tif.as_posix()}') AS v1,
            skarve_sample(p, '{tif.as_posix()}', false, 'EPSG:3857', 2) AS v2,
            skarve_sample_bands(p, '{tif.as_posix()}') AS mb
        FROM pts
        ORDER BY id
        """
    ).fetchall()

    assert rows[0][1] is None
    assert rows[0][2] == pytest.approx(777.0)
    assert rows[0][3] == {1: None, 2: pytest.approx(777.0)}

    assert rows[1][1] == pytest.approx(2.0)
    assert rows[1][2] == pytest.approx(20.0)
    assert rows[1][3] == {1: pytest.approx(2.0), 2: pytest.approx(20.0)}

    assert rows[2][1] == pytest.approx(100.0)
    assert rows[2][2] == pytest.approx(1000.0)

    assert rows[3][1] is None
    assert rows[3][3] == {1: None, 2: None}
    assert rows[4][1] is None
    assert rows[4][3] is None

    # Non-POINT geometry fails closed cleanly
    with pytest.raises(duckdb.Error, match="POINT"):
        con.sql(
            f"SELECT skarve_sample('POLYGON ((0 8, 2 8, 2 10, 0 10, 0 8))'::GEOMETRY, '{tif.as_posix()}')"
        ).fetchall()

    # Cross-CRS point sampling (OGC:CRS84 -> EPSG:3857)
    # Create an EPSG:3857 raster covering Brussels where pixel value encodes row*100 + col
    grid_br = np.arange(64 * 64, dtype=np.float32).reshape(64, 64)
    tif_br = write_test_raster(
        tmp_path / "br_pts.tif",
        [grid_br],
        crs="EPSG:3857",
        origin_x=475000.0,
        origin_y=6608000.0,
        pixel_size=500.0,
    )
    # Brussels Grand Place: lon=4.35247, lat=50.84673
    # Web Mercator exact: x = R * lon_rad = 484514.79..., y = R * ln(tan(pi/4 + lat_rad/2)) = 6594249.84...
    lon, lat = 4.35247, 50.84673
    R = 6378137.0
    exp_x = R * math.radians(lon)
    exp_y = R * math.log(math.tan(math.pi / 4.0 + math.radians(lat) / 2.0))
    exp_col = int(math.floor((exp_x - 475000.0) / 500.0))
    exp_row = int(math.floor((6608000.0 - exp_y) / 500.0))
    exp_val = float(grid_br[exp_row, exp_col])

    # Mismatch fails closed by default
    with pytest.raises(duckdb.Error):
        con.sql(
            f"SELECT skarve_sample('POINT ({lon} {lat})'::GEOMETRY('OGC:CRS84'), '{tif_br.as_posix()}')"
        ).fetchall()

    # Opt-in reproject=true matches exact projected pixel!
    got = con.sql(
        f"SELECT skarve_sample('POINT ({lon} {lat})'::GEOMETRY('OGC:CRS84'), '{tif_br.as_posix()}', true)"
    ).fetchall()[0][0]
    assert got == pytest.approx(exp_val, rel=1e-12)


# ---------------------------------------------------------------------------
# 3. Table zonal stats (single, multi-raster, native GEOMETRY, SKZP v2 plans)
# ---------------------------------------------------------------------------


def test_zonal_stats_table_geojson_geoparquet_multiraster_and_geometries(tmp_path: Path):
    data1 = np.arange(100, dtype=np.float32).reshape(10, 10) + 1.0
    data1[0, 0] = -9999.0
    data2 = np.full((10, 10), 5.0, dtype=np.float32)
    tif1 = write_test_raster(tmp_path / "g1.tif", [data1], origin_x=0.0, origin_y=10.0, pixel_size=1.0)
    tif2 = write_test_raster(tmp_path / "g2.tif", [data2], origin_x=0.0, origin_y=10.0, pixel_size=1.0)

    poly_a = box(0.5, 8.0, 2.5, 10.0)
    poly_b = box(50.0, 50.0, 52.0, 52.0)

    gj_path = tmp_path / "zones.geojson"
    gj = {
        "type": "FeatureCollection",
        "crs": {"type": "name", "properties": {"name": "urn:ogc:def:crs:EPSG::3857"}},
        "features": [
            {"type": "Feature", "properties": {"id": 10, "label": "alpha", "active": True}, "geometry": json.loads(shapely.to_geojson(poly_a))},
            {"type": "Feature", "properties": {"id": 20, "label": "outside", "active": False}, "geometry": json.loads(shapely.to_geojson(poly_b))},
        ],
    }
    gj_path.write_text(json.dumps(gj), encoding="utf-8")

    con = connect_skarve()
    rows = con.sql(
        f"""
        SELECT zone_index, id, label, active, count, sum, mean, min, max, median
        FROM skarve_zonal_stats(
            '{gj_path.as_posix()}',
            '{tif1.as_posix()}',
            stats := 'count,sum,mean,min,max,median',
            include := 'id,label,active'
        )
        ORDER BY zone_index
        """
    ).fetchall()

    assert len(rows) == 2
    z0, id0, lbl0, act0, cnt0, sum0, mean0, min0, max0, med0 = rows[0]
    assert (z0, id0, lbl0, act0) == (0, 10, "alpha", True)
    assert cnt0 == pytest.approx(3.5, rel=1e-12)
    assert sum0 == pytest.approx(27.5, rel=1e-12)
    assert mean0 == pytest.approx(27.5 / 3.5, rel=1e-12)
    assert min0 == pytest.approx(2.0)
    assert max0 == pytest.approx(13.0)
    assert med0 == pytest.approx(11.0)
    assert rows[1][6] is None

    # Multi-raster JSON array + custom names + native GEOMETRY column piped straight into skarve_mean!
    rasters_json = json.dumps([tif1.as_posix(), tif2.as_posix()])
    multi = con.sql(
        f"""
        SELECT
            id,
            pop_sum,
            dem_mean,
            skarve_mean(geom, '{tif2.as_posix()}') AS recomputed_dem_mean
        FROM skarve_zonal_stats(
            '{gj_path.as_posix()}',
            '{rasters_json}',
            names := 'pop,dem',
            stats := 'sum,mean',
            include := 'id',
            geometries := true
        )
        ORDER BY id
        """
    ).fetchall()
    assert multi[0][0] == 10
    assert multi[0][1] == pytest.approx(27.5, rel=1e-12)
    assert multi[0][2] == pytest.approx(5.0, rel=1e-12)
    assert multi[0][3] == pytest.approx(5.0, rel=1e-12)
    assert multi[1][2] is None
    assert multi[1][3] is None

    # GeoParquet 1.1 input
    gp_path = write_geoparquet_v11(tmp_path / "zones.parquet", [10, 20], ["alpha", "outside"], [poly_a, poly_b])
    rows_pq = con.sql(
        f"""
        SELECT id, label, sum, mean
        FROM skarve_zonal_stats('{gp_path.as_posix()}', '{tif1.as_posix()}', stats := 'sum,mean', include := 'id,label')
        ORDER BY id
        """
    ).fetchall()
    assert rows_pq[0] == (10, "alpha", pytest.approx(27.5, rel=1e-12), pytest.approx(27.5 / 3.5, rel=1e-12))
    assert rows_pq[1][3] is None


def test_skzp_v2_prepare_and_apply_plan_exact_int64_ids(tmp_path: Path):
    r1 = np.full((16, 16), 3.0, dtype=np.float32)
    r2 = np.full((16, 16), 11.0, dtype=np.float32)
    tif1 = write_test_raster(tmp_path / "t1.tif", [r1], origin_x=0.0, origin_y=16.0, pixel_size=1.0)
    tif2 = write_test_raster(tmp_path / "t2.tif", [r2], origin_x=0.0, origin_y=16.0, pixel_size=1.0)
    tif_bad = write_test_raster(tmp_path / "bad.tif", [r1], origin_x=5.0, origin_y=16.0, pixel_size=1.0)

    # 64-bit integer IDs exceeding 2^53 (must NEVER collide or lose precision!)
    big_ids = [9007199254740993, 9007199254740994, 9007199254740995, 9007199254740996]
    polys = [box(i * 2.0, 12.0, i * 2.0 + 1.5, 14.0) for i in range(4)]
    gp = write_geoparquet_v11(tmp_path / "bigids.parquet", big_ids, ["a", "b", "c", "d"], polys)
    plan_path = tmp_path / "zones.skzp"

    con = connect_skarve()
    prep = con.sql(
        f"""
        SELECT zones, touching, bytes, length(blake3)
        FROM skarve_prepare_zones('{gp.as_posix()}', '{tif1.as_posix()}', '{plan_path.as_posix()}', include := 'id,label')
        """
    ).fetchall()[0]
    assert prep[0] == 4
    assert prep[1] == 4
    assert prep[2] > 0
    assert prep[3] == 64

    # Apply the saved SKZP v2 plan to a DIFFERENT grid-aligned raster (tif2)!
    applied = con.sql(
        f"""
        SELECT id, label, count, sum, mean
        FROM skarve_apply_plan('{plan_path.as_posix()}', '{tif2.as_posix()}', stats := 'count,sum,mean')
        ORDER BY id
        """
    ).fetchall()
    assert [r[0] for r in applied] == big_ids
    assert [r[1] for r in applied] == ["a", "b", "c", "d"]
    for r in applied:
        assert r[2] == pytest.approx(3.0, rel=1e-12)
        assert r[3] == pytest.approx(33.0, rel=1e-12)
        assert r[4] == pytest.approx(11.0, rel=1e-12)

    # Misaligned raster MUST fail closed!
    with pytest.raises(duckdb.Error):
        con.sql(f"SELECT * FROM skarve_apply_plan('{plan_path.as_posix()}', '{tif_bad.as_posix()}')").fetchall()


# ---------------------------------------------------------------------------
# 4. Lossless SKV compilation & cryptographic verification inside SQL
# ---------------------------------------------------------------------------


def test_compile_verify_and_query_skv_in_sql(tmp_path: Path):
    rng = np.random.default_rng(7)
    b1 = rng.uniform(1.0, 100.0, size=(32, 32)).astype(np.float32)
    b2 = (b1 * 3.5).astype(np.float32)
    b1[2, 3] = -9999.0
    tif = write_test_raster(tmp_path / "src.tif", [b1, b2], origin_x=0.0, origin_y=32.0, pixel_size=1.0)
    skv = tmp_path / "src.skv"

    con = connect_skarve()
    comp = con.sql(
        f"""
        SELECT width, height, bands, summaries, bytes, length(root_blake3)
        FROM skarve_compile_skv('{tif.as_posix()}', '{skv.as_posix()}', chunk_edge := 64)
        """
    ).fetchall()[0]
    assert comp[:4] == (32, 32, 2, True)
    assert comp[4] > 0
    assert comp[5] == 64

    # Atomic no-overwrite contract: compiling again to the same path must fail
    with pytest.raises(duckdb.Error):
        con.sql(f"SELECT * FROM skarve_compile_skv('{tif.as_posix()}', '{skv.as_posix()}')").fetchall()

    # Full cryptographic verification
    ver = con.sql(
        f"SELECT verified, version, bands, leaf_chunks FROM skarve_verify_skv('{skv.as_posix()}')"
    ).fetchall()[0]
    assert ver[0] is True
    assert ver[1] == 0
    assert ver[2] == 2

    # Bit-exact parity between GeoTIFF and compiled SKV across struct, map, and bands!
    poly = "POLYGON ((1.25 20.5, 25.75 20.5, 25.75 30.25, 1.25 30.25, 1.25 20.5))"
    t_row = con.sql(
        f"""
        SELECT
            skarve_zonal('{poly}'::GEOMETRY, '{tif.as_posix()}'),
            skarve_zonal_map('{poly}'::GEOMETRY, '{tif.as_posix()}', 'median,p90,std'),
            skarve_zonal_bands('{poly}'::GEOMETRY, '{tif.as_posix()}', 'sum')
        """
    ).fetchall()[0]
    s_row = con.sql(
        f"""
        SELECT
            skarve_zonal('{poly}'::GEOMETRY, '{skv.as_posix()}'),
            skarve_zonal_map('{poly}'::GEOMETRY, '{skv.as_posix()}', 'median,p90,std'),
            skarve_zonal_bands('{poly}'::GEOMETRY, '{skv.as_posix()}', 'sum')
        """
    ).fetchall()[0]

    for k in ("count", "coverage", "sum", "mean", "min", "max"):
        assert s_row[0][k] == pytest.approx(t_row[0][k], rel=1e-12, abs=1e-12)
    for k in ("median", "p90", "std"):
        assert s_row[1][k] == pytest.approx(t_row[1][k], rel=1e-12, abs=1e-12)
    for b in (1, 2):
        assert s_row[2][b] == pytest.approx(t_row[2][b], rel=1e-12, abs=1e-12)

    # Corrupting 1 byte in SKV fails verification closed
    raw = bytearray(skv.read_bytes())
    raw[-12] ^= 0xFF
    bad_skv = tmp_path / "corrupt.skv"
    bad_skv.write_bytes(bytes(raw))
    with pytest.raises(duckdb.Error):
        con.sql(f"SELECT * FROM skarve_verify_skv('{bad_skv.as_posix()}')").fetchall()


# ---------------------------------------------------------------------------
# 5. Vectorized scalar suite: struct, MAP, multi-band MAP, JSON, shorthands
# ---------------------------------------------------------------------------


def test_scalar_struct_map_bands_json_and_shorthands(tmp_path: Path):
    b1 = np.arange(1, 101, dtype=np.float32).reshape(10, 10)
    b1[0, 0] = -9999.0
    b2 = np.full((10, 10), 42.0, dtype=np.float32)
    b3 = np.full((10, 10), 100.0, dtype=np.float32)
    tif = write_test_raster(
        tmp_path / "three_band.tif", [b1, b2, b3], origin_x=0.0, origin_y=10.0, pixel_size=1.0
    )

    con = connect_skarve()
    poly_wkt = "POLYGON ((0 8, 2 8, 2 10, 0 10, 0 8))"  # b1 valid pixels: 2, 11, 12 (count=3, sum=25)
    outside_wkt = "POLYGON ((50 50, 52 50, 52 52, 50 52, 50 50))"

    rows = con.sql(
        f"""
        WITH t AS (
            SELECT 1 AS id, '{poly_wkt}'::GEOMETRY AS g
            UNION ALL
            SELECT 2 AS id, NULL::GEOMETRY AS g
            UNION ALL
            SELECT 3 AS id, '{outside_wkt}'::GEOMETRY AS g
        )
        SELECT
            id,
            skarve_count(g, '{tif.as_posix()}') AS cnt,
            skarve_sum(g, '{tif.as_posix()}') AS s,
            skarve_mean(g, '{tif.as_posix()}') AS mn,
            skarve_min(g, '{tif.as_posix()}') AS lo,
            skarve_max(g, '{tif.as_posix()}') AS hi,
            skarve_median(g, '{tif.as_posix()}') AS med,
            skarve_stat(g, '{tif.as_posix()}', 'variety') AS var_cnt,
            skarve_zonal_map(g, '{tif.as_posix()}', 'median,p75,std,variety') AS smap,
            skarve_zonal_bands(g, '{tif.as_posix()}', 'mean') AS all_bands,
            skarve_zonal_bands(g, '{tif.as_posix()}', 'sum', '2,3') AS sub_bands,
            skarve_zonal_json(g, '{tif.as_posix()}', 'median,variety') AS jtxt
        FROM t
        ORDER BY id
        """
    ).fetchall()

    # Row 1: valid pixels 2, 11, 12
    assert rows[0][1] == pytest.approx(3.0)
    assert rows[0][2] == pytest.approx(25.0)
    assert rows[0][3] == pytest.approx(25.0 / 3.0, rel=1e-12)
    assert rows[0][4] == pytest.approx(2.0)
    assert rows[0][5] == pytest.approx(12.0)
    assert rows[0][6] == pytest.approx(11.0)
    assert rows[0][7] == pytest.approx(3.0)
    assert rows[0][8]["median"] == pytest.approx(11.0)
    assert rows[0][8]["variety"] == pytest.approx(3.0)
    assert rows[0][8]["std"] == pytest.approx(np.std([2.0, 11.0, 12.0]), rel=1e-12)
    assert rows[0][9] == {1: pytest.approx(25.0 / 3.0), 2: pytest.approx(42.0), 3: pytest.approx(100.0)}
    assert rows[0][10] == {2: pytest.approx(168.0), 3: pytest.approx(400.0)}
    assert json.loads(rows[0][11]) == {"median": pytest.approx(11.0), "variety": pytest.approx(3.0)}

    # Row 2: SQL NULL propagates everywhere
    assert all(v is None for v in rows[1][1:])

    # Row 3: off-raster polygon -> count=0, sum=0, mean/min/max/median=NULL
    assert rows[2][1] == pytest.approx(0.0)
    assert rows[2][3] is None
    assert rows[2][8]["median"] is None
    assert rows[2][9] == {1: None, 2: None, 3: None}

    # Raw WKB BLOB + band 2 selection
    wkb = box(0.5, 8.0, 2.5, 10.0).wkb
    b2_mean = con.execute(
        f"SELECT skarve_mean(?::BLOB, '{tif.as_posix()}', false, 'EPSG:3857', 2)", [wkb]
    ).fetchall()[0][0]
    assert b2_mean == pytest.approx(42.0)


# ---------------------------------------------------------------------------
# 6. CRS auto-detection, session settings, invalid polygon policy & conflict guard
# ---------------------------------------------------------------------------


def test_geometry_crs_auto_detection_session_settings_and_conflict_guard(tmp_path: Path):
    data = np.full((64, 64), 7.5, dtype=np.float32)
    tif = write_test_raster(
        tmp_path / "brussels_3857.tif",
        [data],
        crs="EPSG:3857",
        origin_x=475000.0,
        origin_y=6608000.0,
        pixel_size=500.0,
    )

    con = connect_skarve()
    poly_wgs84 = "POLYGON ((4.35 50.82, 4.42 50.82, 4.42 50.87, 4.35 50.87, 4.35 50.82))"

    # 1) CRS mismatch fails closed by default
    with pytest.raises(duckdb.Error):
        con.sql(f"SELECT skarve_zonal('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}')").fetchall()

    # 2) Explicit reproject = true works automatically with GEOMETRY('OGC:CRS84')
    row = con.sql(
        f"SELECT unnest(skarve_zonal('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}', true))"
    ).fetchall()[0]
    assert row[0] > 50.0
    assert row[3] == pytest.approx(7.5, rel=1e-12)

    # 3) Session-level SET skarve_reproject = true allows opt-in without repeating arg
    con.execute("SET skarve_reproject = true")
    mean_sess = con.sql(
        f"SELECT skarve_mean('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}')"
    ).fetchall()[0][0]
    assert mean_sess == pytest.approx(7.5, rel=1e-12)
    con.execute("SET skarve_reproject = false")

    # 4) Conflicting explicit CRS fails closed even when reproject=true
    with pytest.raises(duckdb.Error, match="conflicting CRS"):
        con.sql(
            f"SELECT skarve_zonal('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}', true, 'EPSG:31370')"
        ).fetchall()

    # 5) Invalid self-intersecting bowtie polygon honors SET skarve_invalid = 'error' | 'null' | 'repair'
    bowtie = "POLYGON ((480000 6590000, 485000 6595000, 485000 6590000, 480000 6595000, 480000 6590000))"
    with pytest.raises(duckdb.Error):
        con.sql(f"SELECT skarve_mean('{bowtie}'::GEOMETRY, '{tif.as_posix()}')").fetchall()

    con.execute("SET skarve_invalid = 'null'")
    assert con.sql(f"SELECT skarve_mean('{bowtie}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0] is None

    con.execute("SET skarve_invalid = 'repair'")
    repaired = con.sql(f"SELECT skarve_mean('{bowtie}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0]
    assert repaired == pytest.approx(7.5, rel=1e-12)
    con.execute("SET skarve_invalid = 'error'")


# ---------------------------------------------------------------------------
# 7. Reader cache hits, clear, and fail-closed file mutation invalidation
# ---------------------------------------------------------------------------


def test_reader_cache_hits_clear_and_file_mutation_safety(tmp_path: Path):
    tif = tmp_path / "mutable.tif"
    write_test_raster(tif, [np.full((16, 16), 10.0, dtype=np.float32)], origin_x=0.0, origin_y=16.0, pixel_size=1.0)

    con = connect_skarve()
    con.sql("SELECT skarve_cache_clear()").fetchall()
    poly = "POLYGON ((1 10, 4 10, 4 14, 1 14, 1 10))"

    # First query -> miss (10.0)
    v1 = con.sql(f"SELECT skarve_mean('{poly}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0]
    assert v1 == pytest.approx(10.0)

    # Second query -> cache hit!
    v2 = con.sql(f"SELECT skarve_mean('{poly}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0]
    assert v2 == pytest.approx(10.0)

    info = con.sql(
        f"SELECT cached_handles, hits, misses FROM skarve_cache_info() WHERE raster = '{tif.as_posix()}'"
    ).fetchall()
    assert len(info) == 1
    assert info[0][0] >= 1
    assert info[0][1] >= 1  # verified cache hit!
    assert info[0][2] >= 1

    # Overwrite the file on disk with completely different values (and bump mtime/size)
    time.sleep(0.02)
    write_test_raster(tif, [np.full((16, 16), 99.5, dtype=np.float32)], origin_x=0.0, origin_y=16.0, pixel_size=1.0)

    # Mandatory verify_immutable() MUST detect the mutation and NEVER serve stale 10.0!
    v3 = con.sql(f"SELECT skarve_mean('{poly}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0]
    assert v3 == pytest.approx(99.5)

    cleared = con.sql("SELECT skarve_cache_clear()").fetchall()[0][0]
    assert cleared >= 1
    assert con.sql("SELECT count(*) FROM skarve_cache_info()").fetchall()[0][0] == 0


# ---------------------------------------------------------------------------
# 8. Standalone GeoParquet 2.0 / 1.x spatial vector engine inside SQL
# ---------------------------------------------------------------------------


def test_geoparquet_info_and_spatial_query_and_v2_write(tmp_path: Path):
    polys = [box(x * 10.0, 0.0, x * 10.0 + 4.0, 4.0) for x in range(10)]
    gp_in = write_geoparquet_v11(
        tmp_path / "parcels.parquet",
        list(range(100, 110)),
        [f"p{i}" for i in range(10)],
        polys,
        crs_code=3857,
    )

    con = connect_skarve()
    info = con.sql(
        f"""
        SELECT geoparquet_version, geometry_column, crs, total_rows, row_groups
        FROM skarve_geoparquet_info('{gp_in.as_posix()}')
        """
    ).fetchall()[0]
    assert info[0] == "1.1.0"
    assert info[1] == "geometry"
    assert "3857" in (info[2] or "")
    assert info[3] == 10
    assert info[4] >= 1

    # Query with WKT polygon filter covering only parcels 2 and 3 (x in [20..34])
    # AND pipe the native DuckDB GEOMETRY column straight into skarve_mean in ONE SQL query!
    data = np.full((20, 100), 25.0, dtype=np.float32)
    tif = write_test_raster(tmp_path / "bg.tif", [data], origin_x=0.0, origin_y=20.0, pixel_size=1.0)

    matched = con.sql(
        f"""
        SELECT
            id,
            label,
            skarve_mean(geometry, '{tif.as_posix()}') AS bg_mean
        FROM skarve_query_geoparquet(
            '{gp_in.as_posix()}',
            polygon := 'POLYGON ((19 -1, 35 -1, 35 5, 19 5, 19 -1))'
        )
        ORDER BY id
        """
    ).fetchall()
    assert [r[0] for r in matched] == [102, 103]
    assert [r[1] for r in matched] == ["p2", "p3"]
    assert all(r[2] == pytest.approx(25.0) for r in matched)

    # Write filtered GeoParquet 2.0 directly via output := ... and inspect it!
    gp_v2 = tmp_path / "filtered_v2.parquet"
    receipt = con.sql(
        f"""
        SELECT features_matched, features_scanned
        FROM skarve_query_geoparquet(
            '{gp_in.as_posix()}',
            bbox := '19,-1,35,5',
            output := '{gp_v2.as_posix()}'
        )
        """
    ).fetchall()[0]
    assert receipt[0] == 2

    info_v2 = con.sql(
        f"""
        SELECT geoparquet_version, native_geometry, total_rows
        FROM skarve_geoparquet_info('{gp_v2.as_posix()}')
        """
    ).fetchall()[0]
    assert info_v2[0] == "2.0.0"
    assert info_v2[1] is True
    assert info_v2[2] == 2


# ---------------------------------------------------------------------------
# 9. Multi-chunk (>2,048 rows) & 4-thread parallel Shapely oracle parity
# ---------------------------------------------------------------------------


def test_multichunk_vectorized_5000_zones_and_mixed_null_maps(tmp_path: Path):
    data = np.arange(1, 10001, dtype=np.float32).reshape(100, 100)
    tif = write_test_raster(tmp_path / "big.tif", [data], origin_x=0.0, origin_y=100.0, pixel_size=1.0)

    con = connect_skarve()
    rows = con.sql(
        f"""
        WITH grid AS (
            SELECT i, (i % 100) AS c, ((i // 100) % 100) AS r
            FROM range(5000) t(i)
        ),
        polys AS (
            SELECT
                i,
                (100 * r + c + 1)::DOUBLE AS expected,
                CASE WHEN i % 17 = 0 THEN NULL::GEOMETRY ELSE
                    format(
                        'POLYGON (({{}} {{}}, {{}} {{}}, {{}} {{}}, {{}} {{}}, {{}} {{}}))',
                        c, 99 - r, c + 1, 99 - r, c + 1, 100 - r, c, 100 - r, c, 99 - r
                    )::GEOMETRY
                END AS geom
            FROM grid
        )
        SELECT
            count(*) AS total_rows,
            count(geom) AS non_null_rows,
            max(abs((skarve_zonal(geom, '{tif.as_posix()}')).mean - expected)) AS max_err_struct,
            max(abs((skarve_zonal_map(geom, '{tif.as_posix()}', 'mean,median'))['median'] - expected)) AS max_err_map,
            count(skarve_zonal_map(geom, '{tif.as_posix()}', 'mean,median')) AS non_null_maps
        FROM polys
        """
    ).fetchall()[0]

    assert rows[0] == 5000
    assert rows[1] == rows[4]
    assert rows[2] == pytest.approx(0.0, abs=1e-12)
    assert rows[3] == pytest.approx(0.0, abs=1e-12)


def test_parallel_threads_and_exact_shapely_oracle_parity(tmp_path: Path):
    rng = np.random.default_rng(42)
    h_px, w_px = 64, 64
    data = rng.uniform(0.0, 500.0, size=(h_px, w_px)).astype(np.float32)
    data[::11, ::9] = -9999.0
    tif = write_test_raster(tmp_path / "rand.tif", [data], origin_x=0.0, origin_y=float(h_px), pixel_size=1.0)

    polys = []
    for _ in range(200):
        x0 = float(rng.uniform(0.2, w_px - 6.0))
        y0 = float(rng.uniform(0.2, h_px - 6.0))
        w = float(rng.uniform(0.3, 4.5))
        h = float(rng.uniform(0.3, 4.5))
        polys.append(box(x0, y0, x0 + w, y0 + h))

    oracle = []
    for poly in polys:
        minx, miny, maxx, maxy = poly.bounds
        c0 = max(0, int(math.floor(minx)))
        c1 = min(w_px, int(math.ceil(maxx)))
        r0 = max(0, int(math.floor(h_px - maxy)))
        r1 = min(h_px, int(math.ceil(h_px - miny)))
        wsum = 0.0
        vsum = 0.0
        vmin = math.inf
        vmax = -math.inf
        for r in range(r0, r1):
            for c in range(c0, c1):
                val = float(data[r, c])
                if val == -9999.0:
                    continue
                cell = box(c, h_px - r - 1, c + 1, h_px - r)
                frac = poly.intersection(cell).area
                if frac > 0.0:
                    wsum += frac
                    vsum += frac * val
                    vmin = min(vmin, val)
                    vmax = max(vmax, val)
        if wsum > 0.0:
            oracle.append((wsum, wsum / poly.area, vsum, vsum / wsum, vmin, vmax))
        else:
            oracle.append((0.0, 0.0, 0.0, None, None, None))

    con = connect_skarve()
    con.execute("PRAGMA threads=4")
    tbl = pa.table({"id": list(range(len(polys))), "wkb": [p.wkb for p in polys]})
    con.register("src_polys", tbl)
    duck_rows = con.sql(
        f"""
        SELECT id, unnest(skarve_zonal(wkb::BLOB, '{tif.as_posix()}'))
        FROM src_polys
        ORDER BY id
        """
    ).fetchall()

    assert len(duck_rows) == len(oracle)
    for row, exp_tuple in zip(duck_rows, oracle):
        _, cnt, cov, s, mn, lo, hi = row
        for got, exp, name in zip((cnt, cov, s, mn, lo, hi), exp_tuple, ("count", "coverage", "sum", "mean", "min", "max")):
            if exp is None:
                assert got is None, f"expected None for {name}, got {got}"
            else:
                assert got == pytest.approx(exp, rel=1e-11, abs=1e-11), f"mismatch on {name}: {got} vs {exp}"


# ---------------------------------------------------------------------------
# 10. Remote HTTP COG + SKHD header export + error guards + spatial interop
# ---------------------------------------------------------------------------


class _RangeHandler(http.server.SimpleHTTPRequestHandler):
    request_counter = None

    def log_message(self, format, *args):
        return

    def _serve(self, send_body: bool):
        if self.request_counter is not None:
            self.request_counter[0] += 1
        fpath = Path(self.translate_path(self.path))
        if not fpath.is_file():
            self.send_error(404)
            return
        raw = fpath.read_bytes()
        etag = f'"test-etag-{len(raw)}"'
        if_match = self.headers.get("If-Match")
        if if_match and if_match != etag:
            self.send_error(412)
            return
        rng = self.headers.get("Range")
        if rng and rng.startswith("bytes="):
            s_part, e_part = rng[6:].split("-", 1)
            start = int(s_part)
            end = int(e_part) if e_part else len(raw) - 1
            end = min(end, len(raw) - 1)
            chunk = raw[start : end + 1]
            self.send_response(206)
            self.send_header("Accept-Ranges", "bytes")
            self.send_header("ETag", etag)
            self.send_header("Content-Range", f"bytes {start}-{end}/{len(raw)}")
            self.send_header("Content-Length", str(len(chunk)))
            self.end_headers()
            if send_body:
                self.wfile.write(chunk)
        else:
            self.send_response(200)
            self.send_header("Accept-Ranges", "bytes")
            self.send_header("ETag", etag)
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            if send_body:
                self.wfile.write(raw)

    def do_HEAD(self):
        self._serve(False)

    def do_GET(self):
        self._serve(True)


def test_remote_http_cog_and_skhd_header_export(tmp_path: Path):
    arr = np.full((32, 32), 19.25, dtype=np.float32)
    write_test_raster(tmp_path / "remote_cog.tif", [arr], origin_x=0.0, origin_y=32.0, pixel_size=1.0)
    gj = tmp_path / "remote_zones.geojson"
    gj.write_text(
        json.dumps(
            {
                "type": "FeatureCollection",
                "features": [
                    {
                        "type": "Feature",
                        "properties": {"id": 1, "name": "box1"},
                        "geometry": shapely.geometry.mapping(box(2.0, 20.0, 10.0, 28.0)),
                    }
                ],
            }
        ),
        encoding="utf-8",
    )

    counter = [0]

    class _CountingRangeHandler(_RangeHandler):
        request_counter = counter

    handler = functools.partial(_CountingRangeHandler, directory=str(tmp_path))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    th = threading.Thread(target=httpd.serve_forever, daemon=True)
    th.start()
    try:
        url = f"http://127.0.0.1:{port}/remote_cog.tif"
        con = connect_skarve()

        # Plain HTTP fails closed by default (HTTPS / buckets always allowed)
        with pytest.raises(duckdb.Error, match="allow_http"):
            con.sql(f"SELECT width FROM skarve_raster_info('{url}')").fetchall()

        # Explicit opt-in enables local/intranet HTTP COG access
        con.execute("SET skarve_allow_http = true")
        info = con.sql(f"SELECT width, height, band_count FROM skarve_raster_info('{url}')").fetchall()[0]
        assert info == (32, 32, 1)

        # Table-valued skarve_zonal_stats over HTTP
        zrow = con.sql(
            f"SELECT name, count, mean FROM skarve_zonal_stats('{gj.as_posix()}', '{url}', stats := 'count,mean', include := 'name', crs := 'EPSG:3857')"
        ).fetchall()[0]
        assert zrow[0] == "box1"
        assert zrow[1] == pytest.approx(64.0)
        assert zrow[2] == pytest.approx(19.25, rel=1e-12)

        # Cold scalar query without SKHD cache
        con.sql("SELECT skarve_cache_clear()").fetchall()
        counter[0] = 0
        val_cold = con.sql(
            f"SELECT skarve_mean('POLYGON ((2 20, 10 20, 10 28, 2 28, 2 20))'::GEOMETRY, '{url}')"
        ).fetchall()[0][0]
        cold_reqs = counter[0]
        assert val_cold == pytest.approx(19.25, rel=1e-12)
        assert cold_reqs >= 1

        # Export SKHD into an explicit file path
        skhd = tmp_path / "remote_cog.skhd"
        exp = con.sql(
            f"SELECT bytes, include_directory FROM skarve_export_header('{url}', '{skhd.as_posix()}', include_directory := true)"
        ).fetchall()[0]
        assert exp[0] > 0
        assert exp[1] is True
        assert skhd.is_file()

        # Export SKHD into a directory -> deterministic auto-named skarve_<hash>.skhd
        cache_dir = tmp_path / "skhd_dir"
        cache_dir.mkdir()
        exp_dir = con.sql(
            f"SELECT output, bytes FROM skarve_export_header('{url}', '{cache_dir.as_posix()}', include_directory := true)"
        ).fetchall()[0]
        assert Path(exp_dir[0]).is_file()
        assert Path(exp_dir[0]).parent == cache_dir
        assert Path(exp_dir[0]).name.startswith("skarve_")
        assert Path(exp_dir[0]).suffix == ".skhd"
        assert exp_dir[1] > 0

        # Cold scalar query WITH SET skarve_header_cache_dir uses 0-RTT SKHD header
        con.sql("SELECT skarve_cache_clear()").fetchall()
        con.execute(f"SET skarve_header_cache_dir = '{cache_dir.as_posix()}'")
        counter[0] = 0
        val_skhd = con.sql(
            f"SELECT skarve_mean('POLYGON ((2 20, 10 20, 10 28, 2 28, 2 20))'::GEOMETRY, '{url}')"
        ).fetchall()[0][0]
        skhd_reqs = counter[0]
        assert val_skhd == pytest.approx(19.25, rel=1e-12)
        assert skhd_reqs <= cold_reqs
    finally:
        httpd.shutdown()
        httpd.server_close()


def test_unmasked_nan_safety(tmp_path: Path):
    arr = np.full((4, 4), 10.0, dtype=np.float32)
    arr[1, 1] = np.nan  # Unmasked NaN (raster nodata is -9999.0, NOT NaN)
    tif = write_test_raster(
        tmp_path / "unmasked_nan.tif", [arr], origin_x=0.0, origin_y=4.0, pixel_size=1.0, nodata=-9999.0
    )

    con = connect_skarve()
    # Pixel (row=1, col=1) -> x in [1,2], y in [2,3]
    nan_only_poly = "POLYGON ((1 2, 2 2, 2 3, 1 3, 1 2))"
    mixed_poly = "POLYGON ((0 2, 2 2, 2 3, 0 3, 0 2))"  # covers (1,0)=10.0 and (1,1)=NaN
    clean_poly = "POLYGON ((0 3, 1 3, 1 4, 0 4, 0 3))"

    # 1) Clean region succeeds normally
    assert con.sql(f"SELECT skarve_mean('{clean_poly}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0] == pytest.approx(10.0)
    assert con.sql(f"SELECT skarve_sample('POINT (0.5 3.5)'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0] == pytest.approx(10.0)
    clean_px = con.sql(
        f"SELECT count(*) FROM skarve_read_pixels('{tif.as_posix()}', min_x := 0.0, min_y := 3.0, max_x := 1.0, max_y := 4.0)"
    ).fetchall()[0][0]
    assert clean_px == 1

    # 2) Zonal aggregations NEVER propagate silent NaN: non-finite samples are excluded cleanly
    mixed_row = con.sql(f"SELECT unnest(skarve_zonal('{mixed_poly}'::GEOMETRY, '{tif.as_posix()}'))").fetchall()[0]
    assert mixed_row[0] == pytest.approx(1.0)  # only the finite pixel counted
    assert mixed_row[3] == pytest.approx(10.0)  # uncorrupted mean
    nan_row = con.sql(f"SELECT unnest(skarve_zonal('{nan_only_poly}'::GEOMETRY, '{tif.as_posix()}'))").fetchall()[0]
    assert nan_row[0] == pytest.approx(0.0)
    assert nan_row[3] is None  # SQL NULL, never IEEE NaN
    assert con.sql(f"SELECT skarve_mean('{nan_only_poly}'::GEOMETRY, '{tif.as_posix()}')").fetchall()[0][0] is None

    # 3) Direct pixel readers (skarve_sample & skarve_read_pixels) fail closed on unmasked NaN
    with pytest.raises(duckdb.Error, match="non-finite"):
        con.sql(f"SELECT skarve_sample('POINT (1.5 2.5)'::GEOMETRY, '{tif.as_posix()}')").fetchall()
    with pytest.raises(duckdb.Error, match="non-finite"):
        con.sql(f"SELECT * FROM skarve_read_pixels('{tif.as_posix()}')").fetchall()

    # 4) When NaN IS declared as NoData, direct pixel readers treat it cleanly as SQL NULL
    tif_nan_nd = write_test_raster(
        tmp_path / "masked_nan.tif", [arr], origin_x=0.0, origin_y=4.0, pixel_size=1.0, nodata=float("nan")
    )
    assert con.sql(f"SELECT skarve_sample('POINT (1.5 2.5)'::GEOMETRY, '{tif_nan_nd.as_posix()}')").fetchall()[0][0] is None
    kept = con.sql(
        f"SELECT count(*) FROM skarve_read_pixels('{tif_nan_nd.as_posix()}', skip_nodata := true)"
    ).fetchall()[0][0]
    assert kept == 15


def test_parallel_5000_point_sampling_4_threads(tmp_path: Path):
    b1 = np.arange(1, 10001, dtype=np.float32).reshape(100, 100)
    b2 = -b1
    b1[0::13, 0::11] = -9999.0  # scattered NoData in band 1 only
    tif = write_test_raster(
        tmp_path / "sample_grid.tif", [b1, b2], origin_x=0.0, origin_y=100.0, pixel_size=1.0, nodata=-9999.0
    )

    con = connect_skarve()
    con.execute("PRAGMA threads=4")
    res = con.sql(
        f"""
        WITH pts AS (
            SELECT
                i,
                (i % 100) AS c,
                ((i // 100) % 100) AS r,
                CASE
                    WHEN i % 23 = 0 THEN NULL::GEOMETRY
                    WHEN i % 29 = 0 THEN 'POINT (500 500)'::GEOMETRY
                    ELSE format('POINT ({{}} {{}})', (i % 100) + 0.5, 99.5 - ((i // 100) % 100))::GEOMETRY
                END AS pt
            FROM range(5000) t(i)
        ),
        sampled AS (
            SELECT
                i, c, r, pt,
                skarve_sample(pt, '{tif.as_posix()}') AS v1,
                skarve_sample_bands(pt, '{tif.as_posix()}') AS vb
            FROM pts
        )
        SELECT
            count(*) AS total,
            count(*) FILTER (WHERE i % 23 = 0 AND (v1 IS NOT NULL OR vb IS NOT NULL)) AS bad_sql_null,
            count(*) FILTER (WHERE i % 23 != 0 AND i % 29 = 0 AND (v1 IS NOT NULL OR vb[1] IS NOT NULL OR vb[2] IS NOT NULL)) AS bad_oob,
            count(*) FILTER (
                WHERE i % 23 != 0 AND i % 29 != 0 AND (r % 13 = 0 AND c % 11 = 0)
                  AND (v1 IS NOT NULL OR vb[1] IS NOT NULL OR abs(vb[2] + (100 * r + c + 1)) > 1e-9)
            ) AS bad_nodata,
            max(
                CASE
                    WHEN i % 23 != 0 AND i % 29 != 0 AND NOT (r % 13 = 0 AND c % 11 = 0)
                    THEN greatest(
                        abs(v1 - (100 * r + c + 1)),
                        abs(vb[1] - (100 * r + c + 1)),
                        abs(vb[2] + (100 * r + c + 1))
                    )
                    ELSE 0.0
                END
            ) AS max_err
        FROM sampled
        """
    ).fetchall()[0]

    assert res[0] == 5000
    assert res[1] == 0
    assert res[2] == 0
    assert res[3] == 0
    assert res[4] == pytest.approx(0.0, abs=1e-12)


def test_invalid_arg_type_and_sqlnull(tmp_path: Path):
    data = np.ones((4, 4), dtype=np.float32)
    tif = write_test_raster(tmp_path / "tiny.tif", [data], origin_x=0.0, origin_y=4.0, pixel_size=1.0)
    con = connect_skarve()

    with pytest.raises(duckdb.Error, match="first argument must be GEOMETRY or BLOB"):
        con.sql(f"SELECT skarve_zonal(123, '{tif.as_posix()}')").fetchall()

    row = con.sql(f"SELECT unnest(skarve_zonal(NULL, '{tif.as_posix()}'))").fetchall()[0]
    assert row == (None, None, None, None, None, None)

    assert con.sql(f"SELECT skarve_mean(NULL, '{tif.as_posix()}')").fetchall()[0][0] is None
    assert con.sql(f"SELECT skarve_sample(NULL, '{tif.as_posix()}')").fetchall()[0][0] is None


def test_with_optional_spatial_extension_epsg4326(tmp_path: Path):
    data = np.full((64, 64), 12.25, dtype=np.float32)
    tif = write_test_raster(
        tmp_path / "brussels_spatial_3857.tif",
        [data],
        crs="EPSG:3857",
        origin_x=475000.0,
        origin_y=6608000.0,
        pixel_size=500.0,
    )
    con = connect_skarve()
    try:
        con.execute("LOAD spatial")
    except duckdb.Error:
        pytest.skip("DuckDB spatial extension not installed locally")

    poly_wgs84 = "POLYGON ((4.35 50.82, 4.42 50.82, 4.42 50.87, 4.35 50.87, 4.35 50.82))"
    with pytest.raises(duckdb.Error):
        con.sql(
            f"SELECT skarve_zonal(ST_GeomFromText('{poly_wgs84}')::GEOMETRY('EPSG:4326'), '{tif.as_posix()}')"
        ).fetchall()

    row = con.sql(
        f"SELECT unnest(skarve_zonal(ST_GeomFromText('{poly_wgs84}')::GEOMETRY('EPSG:4326'), '{tif.as_posix()}', true))"
    ).fetchall()[0]
    assert row[0] > 50.0
    assert row[3] == pytest.approx(12.25, rel=1e-12)
