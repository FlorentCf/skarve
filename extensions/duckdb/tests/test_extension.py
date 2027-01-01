"""End-to-end live integration tests for the optional Skarve DuckDB loadable extension.

Loads `skarve.duckdb_extension` directly into DuckDB (v1.5.6 / v2.0+) and verifies:
  - Extension loading & `skarve_version()`
  - `skarve_raster_info(raster)` metadata accuracy (single-band & multi-band)
  - `skarve_zonal_stats(zones_file, raster, ...)` over GeoJSON & GeoParquet files
    with exact fractional coverage parity against `skarve.zonal_stats`
  - `skarve_zonal(geom, raster, ...)` vectorized scalar execution on DuckDB native
    `GEOMETRY`, `GEOMETRY('<CRS>')`, and `BLOB` (WKB) — both WITH and WITHOUT `LOAD spatial`
  - `skarve_zonal_json(geom, raster, stats, ...)` for exact median, quantiles, std, etc.
  - Strict fail-closed CRS mismatch & conflicting CRS detection
  - Multi-chunk (> 2,048 rows) vectorized batching, NULL propagation, empty/off-raster polygons
  - Explicit opt-in reprojection from `GEOMETRY('OGC:CRS84')` onto projected EPSG:3857 rasters
"""
from __future__ import annotations

import json
import math
import os
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pytest

duckdb = pytest.importorskip("duckdb")
rasterio = pytest.importorskip("rasterio")
from rasterio.transform import from_origin
import shapely
from shapely.geometry import box, Polygon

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
    return path


def test_load_and_version():
    con = connect_skarve()
    row = con.sql("SELECT skarve_version()").fetchall()
    assert len(row) == 1
    assert "skarve 0.6.0" in row[0][0]
    assert "c_api v1.5.6" in row[0][0]


def test_raster_info_multiband(tmp_path: Path):
    b1 = np.arange(100, dtype=np.float32).reshape(10, 10)
    b2 = (b1 * 2.0).astype(np.float32)
    tif = write_test_raster(tmp_path / "dem.tif", [b1, b2], origin_x=100.0, origin_y=200.0, pixel_size=2.0)

    con = connect_skarve()
    rows = con.sql(f"SELECT band, width, height, band_count, pixel_width, min_x, max_x, min_y, max_y, scalar_type, nodata FROM skarve_raster_info('{tif.as_posix()}') ORDER BY band").fetchall()
    assert len(rows) == 2
    assert rows[0][:5] == (1, 10, 10, 2, 2.0)
    assert rows[0][5:9] == (100.0, 120.0, 180.0, 200.0)
    assert rows[0][9] == "Float32"
    assert rows[0][10] == pytest.approx(-9999.0)
    assert rows[1][0] == 2


def test_zonal_stats_table_function_geojson_and_geoparquet(tmp_path: Path):
    # 10x10 raster: pixel (col c, row r) covers x in [c, c+1], y in [9-r, 10-r]
    # Value at row r, col c = 10*r + c + 1; put nodata at (row=0, col=0)
    data = (np.arange(100, dtype=np.float32).reshape(10, 10) + 1.0)
    data[0, 0] = -9999.0
    tif = write_test_raster(tmp_path / "grid.tif", [data], origin_x=0.0, origin_y=10.0, pixel_size=1.0)

    # Zone A: exact half-pixel overlap on x=[0.5, 2.5], y=[8.0, 10.0]
    #   Row 0 (y in [9,10]): col0=NoData (0.5 cov), col1=2.0 (1.0 cov), col2=3.0 (0.5 cov)
    #   Row 1 (y in [8,9]):  col0=11.0 (0.5 cov),   col1=12.0 (1.0 cov), col2=13.0 (0.5 cov)
    #   Valid count = 1.0 + 0.5 + 0.5 + 1.0 + 0.5 = 3.5
    #   Valid sum   = 2*1 + 3*0.5 + 11*0.5 + 12*1 + 13*0.5 = 2 + 1.5 + 5.5 + 12 + 6.5 = 27.5
    #   Valid mean  = 27.5 / 3.5
    #   Min = 2.0, Max = 13.0
    # Zone B: completely outside raster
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
            '{tif.as_posix()}',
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
    assert med0 == pytest.approx(11.0)  # cumulative weights: 2(1.0), 3(1.5), 11(2.0 >= 1.75) -> 11.0

    # Off-raster zone returns SQL NULLs for mean/min/max/median and 0 count
    z1, id1, lbl1, act1, cnt1, sum1, mean1, min1, max1, med1 = rows[1]
    assert (z1, id1, lbl1, act1) == (1, 20, "outside", False)
    assert cnt1 == pytest.approx(0.0)
    assert mean1 is None
    assert min1 is None
    assert max1 is None
    assert med1 is None

    # Also test reading directly from a GeoParquet 1.1 file
    gp_path = tmp_path / "zones.parquet"
    geo_meta = {
        "version": "1.1.0",
        "primary_column": "geometry",
        "columns": {
            "geometry": {
                "encoding": "WKB",
                "geometry_types": ["Polygon"],
                "crs": {"id": {"authority": "EPSG", "code": 3857}},
            }
        },
    }
    schema = pa.schema(
        [("id", pa.int64()), ("label", pa.string()), ("geometry", pa.binary())],
        metadata={b"geo": json.dumps(geo_meta).encode("utf-8")},
    )
    tbl = pa.table(
        {"id": [10, 20], "label": ["alpha", "outside"], "geometry": [poly_a.wkb, poly_b.wkb]},
        schema=schema,
    )
    pq.write_table(tbl, gp_path)

    rows_pq = con.sql(
        f"""
        SELECT id, label, sum, mean
        FROM skarve_zonal_stats('{gp_path.as_posix()}', '{tif.as_posix()}', stats := 'sum,mean', include := 'id,label')
        ORDER BY id
        """
    ).fetchall()
    assert rows_pq[0][0:2] == (10, "alpha")
    assert rows_pq[0][2] == pytest.approx(27.5, rel=1e-12)
    assert rows_pq[0][3] == pytest.approx(27.5 / 3.5, rel=1e-12)
    assert rows_pq[1][3] is None


def test_scalar_skarve_zonal_native_geometry_and_blob(tmp_path: Path):
    # Band 1: constant 10.0; Band 2: constant 42.0
    b1 = np.full((10, 10), 10.0, dtype=np.float32)
    b1[0, 0] = -9999.0
    b2 = np.full((10, 10), 42.0, dtype=np.float32)
    tif = write_test_raster(tmp_path / "two_band.tif", [b1, b2], origin_x=0.0, origin_y=10.0, pixel_size=1.0)

    con = connect_skarve()
    # Works WITHOUT `LOAD spatial` using DuckDB 2.0 core GEOMETRY + WKB BLOB!
    poly_wkt = "POLYGON ((0.5 8.0, 2.5 8.0, 2.5 10.0, 0.5 10.0, 0.5 8.0))"
    outside_wkt = "POLYGON ((50 50, 52 50, 52 52, 50 52, 50 50))"

    res = con.sql(
        f"""
        WITH t AS (
            SELECT 1 AS id, '{poly_wkt}'::GEOMETRY AS geom
            UNION ALL
            SELECT 2 AS id, NULL::GEOMETRY AS geom
            UNION ALL
            SELECT 3 AS id, '{outside_wkt}'::GEOMETRY AS geom
        )
        SELECT id, unnest(skarve_zonal(geom, '{tif.as_posix()}'))
        FROM t
        ORDER BY id
        """
    ).fetchall()

    assert len(res) == 3
    # Row 1: 4.0 px area, 0.5 px is nodata at (0,0) -> valid count=3.5, coverage=3.5/4.0=0.875, sum=35.0, mean=10.0
    id1, cnt1, cov1, sum1, mean1, min1, max1 = res[0]
    assert id1 == 1
    assert cnt1 == pytest.approx(3.5, rel=1e-12)
    assert cov1 == pytest.approx(0.875, rel=1e-12)
    assert sum1 == pytest.approx(35.0, rel=1e-12)
    assert mean1 == pytest.approx(10.0, rel=1e-12)
    assert min1 == pytest.approx(10.0)
    assert max1 == pytest.approx(10.0)

    # Row 2: NULL geometry -> NULL struct fields
    assert res[1] == (2, None, None, None, None, None, None)

    # Row 3: off-raster geometry -> count=0.0, mean/min/max NULL
    assert res[2][0] == 3
    assert res[2][1] == pytest.approx(0.0)
    assert res[2][4] is None

    # Band 2 selection (1-based) + raw BLOB WKB overload
    wkb = box(0.5, 8.0, 2.5, 10.0).wkb
    row_b2 = con.execute(
        f"SELECT unnest(skarve_zonal(?::BLOB, '{tif.as_posix()}', false, 'EPSG:3857', 2))",
        [wkb],
    ).fetchall()[0]
    assert row_b2[0] == pytest.approx(4.0, rel=1e-12)  # band 2 has no nodata at (0,0)
    assert row_b2[3] == pytest.approx(42.0, rel=1e-12)


def test_scalar_skarve_zonal_json_arbitrary_stats(tmp_path: Path):
    data = np.arange(1, 101, dtype=np.float32).reshape(10, 10)
    tif = write_test_raster(tmp_path / "vals.tif", [data], origin_x=0.0, origin_y=10.0, pixel_size=1.0)
    con = connect_skarve()

    poly_wkt = "POLYGON ((0 8, 2 8, 2 10, 0 10, 0 8))"  # covers pixels 1, 2, 11, 12 equally
    raw = con.sql(
        f"SELECT skarve_zonal_json('{poly_wkt}'::GEOMETRY, '{tif.as_posix()}', 'median,p75,std,variety')"
    ).fetchall()[0][0]
    parsed = json.loads(raw)
    assert parsed["median"] == pytest.approx(2.0)
    assert parsed["p75"] == pytest.approx(11.0)
    assert parsed["variety"] == pytest.approx(4.0)
    assert parsed["std"] == pytest.approx(np.std([1.0, 2.0, 11.0, 12.0]), rel=1e-12)


def test_geometry_crs_auto_detection_reproject_and_conflict_guard(tmp_path: Path):
    # Projected EPSG:3857 raster covering roughly Brussels (lon 4.3..4.5, lat 50.8..50.9)
    # In EPSG:3857: lon 4.3..4.5 -> x ~ 478673..500937, lat 50.8..50.9 -> y ~ 6585990..6603615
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
    # Core DuckDB 2.0 supports GEOMETRY('OGC:CRS84') WITHOUT loading spatial!
    poly_wgs84 = "POLYGON ((4.35 50.82, 4.42 50.82, 4.42 50.87, 4.35 50.87, 4.35 50.82))"

    # 1) CRS mismatch fails closed when reproject = false (default)
    with pytest.raises(duckdb.Error):
        con.sql(
            f"SELECT skarve_zonal('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}')"
        ).fetchall()

    # 2) Explicit reproject = true automatically uses GEOMETRY('OGC:CRS84') CRS!
    row = con.sql(
        f"SELECT unnest(skarve_zonal('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}', true))"
    ).fetchall()[0]
    assert row[0] > 50.0  # covered pixel count > 50
    assert row[3] == pytest.approx(7.5, rel=1e-12)
    assert row[4] == pytest.approx(7.5)
    assert row[5] == pytest.approx(7.5)

    # 3) Conflicting explicit CRS fails closed at bind time!
    with pytest.raises(duckdb.Error, match="conflicting CRS"):
        con.sql(
            f"SELECT skarve_zonal('{poly_wgs84}'::GEOMETRY('OGC:CRS84'), '{tif.as_posix()}', true, 'EPSG:31370')"
        ).fetchall()


def test_multichunk_vectorized_5000_zones(tmp_path: Path):
    """Verify streaming across multiple 2,048-row DuckDB DataChunks with persistent reader/TileCache reuse."""
    data = np.arange(1, 10001, dtype=np.float32).reshape(100, 100)
    tif = write_test_raster(tmp_path / "big.tif", [data], origin_x=0.0, origin_y=100.0, pixel_size=1.0)

    con = connect_skarve()
    # Generate 5,000 unit-square polygons spanning >2 DuckDB DataChunks (2048 * 2 + 904)
    # Row i covers pixel (col = i % 100, row = (i // 100) % 100) -> exact value = 100*row + col + 1
    rows = con.sql(
        f"""
        WITH grid AS (
            SELECT
                i,
                (i % 100) AS c,
                ((i // 100) % 100) AS r
            FROM range(5000) t(i)
        ),
        polys AS (
            SELECT
                i,
                (100 * r + c + 1)::DOUBLE AS expected,
                format(
                    'POLYGON (({{}} {{}}, {{}} {{}}, {{}} {{}}, {{}} {{}}, {{}} {{}}))',
                    c, 99 - r, c + 1, 99 - r, c + 1, 100 - r, c, 100 - r, c, 99 - r
                )::GEOMETRY AS geom
            FROM grid
        )
        SELECT
            count(*) AS n,
            max(abs((skarve_zonal(geom, '{tif.as_posix()}')).mean - expected)) AS max_err,
            min((skarve_zonal(geom, '{tif.as_posix()}')).count) AS min_cnt
        FROM polys
        """
    ).fetchall()[0]

    assert rows[0] == 5000
    assert rows[1] == pytest.approx(0.0, abs=1e-12)
    assert rows[2] == pytest.approx(1.0, rel=1e-12)


def test_parallel_threads_and_exact_shapely_oracle_parity(tmp_path: Path):
    """Run DuckDB with 4 worker threads over 200 random fractional polygons and verify exact parity against Shapely."""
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

    # Independent exact fractional-coverage reference via Shapely cell intersections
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


def test_invalid_arg_type_and_sqlnull(tmp_path: Path):
    data = np.ones((4, 4), dtype=np.float32)
    tif = write_test_raster(tmp_path / "tiny.tif", [data], origin_x=0.0, origin_y=4.0, pixel_size=1.0)
    con = connect_skarve()

    # Non-geometry / non-blob first argument fails closed cleanly at bind time
    with pytest.raises(duckdb.Error, match="first argument must be GEOMETRY or BLOB"):
        con.sql(f"SELECT skarve_zonal(123, '{tif.as_posix()}')").fetchall()

    # Bare SQL NULL literal propagates cleanly as NULL
    row = con.sql(f"SELECT unnest(skarve_zonal(NULL, '{tif.as_posix()}'))").fetchall()[0]
    assert row == (None, None, None, None, None, None)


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
    # Mismatch fails closed
    with pytest.raises(duckdb.Error):
        con.sql(
            f"SELECT skarve_zonal(ST_GeomFromText('{poly_wgs84}')::GEOMETRY('EPSG:4326'), '{tif.as_posix()}')"
        ).fetchall()

    # Opt-in reprojection succeeds using CRS resolved by DuckDB spatial
    row = con.sql(
        f"SELECT unnest(skarve_zonal(ST_GeomFromText('{poly_wgs84}')::GEOMETRY('EPSG:4326'), '{tif.as_posix()}', true))"
    ).fetchall()[0]
    assert row[0] > 50.0
    assert row[3] == pytest.approx(12.25, rel=1e-12)


