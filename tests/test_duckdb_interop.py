"""DuckDB 1.5+/2.0+ native GEOMETRY and Arrow/GeoArrow interoperability tests.

Pure-PyArrow tests run whenever `pyarrow` is installed. DuckDB-specific tests
use `pytest.importorskip("duckdb")` so DuckDB remains 100% optional.
"""
from __future__ import annotations

import json
import math
from pathlib import Path

import numpy as np
import pytest

pa = pytest.importorskip("pyarrow")

import skarve
from skarve import EngineError, Skarve, prepare_zones, zonal_stats


def _make_rect_wkb(x0: float, y0: float, x1: float, y1: float) -> bytes:
    import struct

    pts = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]
    buf = bytearray(struct.pack("<BIII", 1, 3, 1, len(pts)))
    for x, y in pts:
        buf.extend(struct.pack("<dd", x, y))
    return bytes(buf)


def _write_test_geotiff(
    path: Path,
    *,
    width: int = 20,
    height: int = 20,
    origin_x: float = 0.0,
    origin_y: float = 20.0,
    pixel_size: float = 1.0,
    crs: str = "EPSG:4326",
) -> Path:
    rasterio = pytest.importorskip("rasterio")
    from rasterio.transform import from_origin

    data = np.arange(1, width * height + 1, dtype=np.float32).reshape(1, height, width)
    with rasterio.open(
        path,
        "w",
        driver="GTiff",
        height=height,
        width=width,
        count=1,
        dtype="float32",
        crs=crs,
        transform=from_origin(origin_x, origin_y, pixel_size, pixel_size),
    ) as dst:
        dst.write(data)
    return path


# ---------------------------------------------------------------------------
# Pure-Arrow / GeoArrow layout, metadata, conflict, and ExtensionType tests
# ---------------------------------------------------------------------------


@pytest.mark.parametrize("binary_type", [pa.binary(), pa.large_binary(), pa.binary_view()])
def test_arrow_binary_large_and_view_layouts_across_zonal_plan_and_cleave(tmp_path: Path, binary_type):
    tif = _write_test_geotiff(tmp_path / "r.tif", crs="EPSG:4326")
    w0 = _make_rect_wkb(1.0, 1.0, 5.0, 5.0)
    w1 = _make_rect_wkb(6.0, 6.0, 10.0, 10.0)
    geom_meta = {
        b"ARROW:extension:name": b"geoarrow.wkb",
        b"ARROW:extension:metadata": b'{"crs":"OGC:CRS84","crs_type":"authority_code"}',
    }
    schema = pa.schema([
        pa.field("id", pa.string_view()),
        pa.field("geom", binary_type, metadata=geom_meta),
    ])
    tbl = pa.Table.from_arrays(
        [pa.array(["short", "a_much_longer_out_of_line_zone_id"], type=pa.string_view()), pa.array([w0, w1], type=binary_type)],
        schema=schema,
    )

    # 1. zonal_stats with preserved geometry field metadata
    out = zonal_stats(tbl, tif, ["sum", "mean"], include=["id", "geom"], output="arrow")
    assert out.num_rows == 2
    assert out.column("id").to_pylist() == ["short", "a_much_longer_out_of_line_zone_id"]
    out_geom_field = out.schema.field("geom")
    assert out_geom_field.metadata[b"ARROW:extension:name"] == b"geoarrow.wkb"
    assert b"OGC:CRS84" in out_geom_field.metadata[b"ARROW:extension:metadata"]

    # 2. prepare_zones reuse on same BinaryView / LargeBinary / Binary table
    with prepare_zones(tbl, tif, include=["id", "geom"]) as plan:
        plan_out = plan.zonal_stats(tif, ["sum", "mean"], output="arrow")
    assert plan_out.column("sum").to_pylist() == out.column("sum").to_pylist()
    assert plan_out.schema.field("geom").metadata[b"ARROW:extension:name"] == b"geoarrow.wkb"

    # 3. Multi-chunk ChunkedArray and RecordBatch / RecordBatchReader inputs
    chunked = pa.concat_tables([tbl.slice(0, 1), tbl.slice(1, 1)])
    assert chunked.column("geom").num_chunks == 2
    out_chunked = zonal_stats(chunked, tif, ["sum", "mean"], include=["id"], output="arrow")
    assert out_chunked.column("sum").to_pylist() == out.column("sum").to_pylist()

    rb = tbl.to_batches()[0]
    out_rb = zonal_stats(rb, tif, ["sum", "mean"], include=["id"], output="arrow")
    assert out_rb.column("sum").to_pylist() == out.column("sum").to_pylist()

    reader = pa.RecordBatchReader.from_batches(schema, [rb.slice(0, 1), rb.slice(1, 1)])
    out_rbr = zonal_stats(reader, tif, ["sum", "mean"], include=["id"], output="arrow")
    assert out_rbr.column("sum").to_pylist() == out.column("sum").to_pylist()

    # 4. Engine.cleave_arrow direct on Arrow Table / BinaryView / RecordBatch
    with Skarve() as eng:
        src = eng.infuse(str(tif))
        cleave_rb = eng.cleave_arrow({
            "zones": tbl,
            "slices": [{"id": "s0", "source": src.id}],
            "crs": "EPSG:4326",
        })
        assert cleave_rb.num_rows == 2
        assert cleave_rb.column("zone_id").to_pylist() == ["short", "a_much_longer_out_of_line_zone_id"]
        for a, b in zip(cleave_rb.column("fractional_sum").to_pylist(), out.column("sum").to_pylist()):
            assert math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-12)


def test_arrow_geoarrow_column_priority_crs_conflicts_edges_and_extension_type(tmp_path: Path):
    tif = _write_test_geotiff(tmp_path / "r.tif", crs="EPSG:4326")
    w0 = _make_rect_wkb(1.0, 1.0, 5.0, 5.0)

    # 1. Unrelated BLOB column BEFORE non-standard geoarrow.wkb column must NOT be misread as WKB
    tbl_blob = pa.Table.from_arrays(
        [pa.array([1]), pa.array([b"\xde\xad\xbe\xef"], type=pa.binary()), pa.array([w0], type=pa.binary())],
        schema=pa.schema([
            pa.field("id", pa.int64()),
            pa.field("payload", pa.binary()),
            pa.field(
                "area_poly",
                pa.binary(),
                metadata={
                    b"ARROW:extension:name": b"geoarrow.wkb",
                    b"ARROW:extension:metadata": b'{"crs":"OGC:CRS84","crs_type":"authority_code"}',
                },
            ),
        ]),
    )
    res_blob = zonal_stats(tbl_blob, tif, ["sum"], include=["id"], output="arrow")
    assert res_blob.num_rows == 1 and res_blob.column("sum")[0].as_py() > 0

    # 2. Conflicting table-level `geo` CRS (EPSG:4326) vs field-level `geoarrow.wkb` CRS (EPSG:3857) MUST fail closed
    #    even though the raster itself is EPSG:4326!
    conflict_schema = pa.schema(
        [
            pa.field("id", pa.int64()),
            pa.field(
                "geom",
                pa.binary(),
                metadata={
                    b"ARROW:extension:name": b"geoarrow.wkb",
                    b"ARROW:extension:metadata": b'{"crs":"EPSG:3857","crs_type":"authority_code"}',
                },
            ),
        ],
        metadata={
            b"geo": json.dumps({
                "version": "1.1.0",
                "primary_column": "geom",
                "columns": {"geom": {"encoding": "WKB", "crs": {"id": {"authority": "EPSG", "code": 4326}}}},
            }).encode()
        },
    )
    tbl_conflict = pa.Table.from_arrays([pa.array([1]), pa.array([w0], type=pa.binary())], schema=conflict_schema)
    with pytest.raises(ValueError, match="conflicting CRS definitions"):
        zonal_stats(tbl_conflict, tif, ["sum"], output="arrow")

    # 3. Non-planar edges (`edges: "spherical"`) in geoarrow.wkb metadata MUST fail closed
    sph_schema = pa.schema([
        pa.field("id", pa.int64()),
        pa.field(
            "geom",
            pa.binary(),
            metadata={
                b"ARROW:extension:name": b"geoarrow.wkb",
                b"ARROW:extension:metadata": b'{"crs":"OGC:CRS84","edges":"spherical"}',
            },
        ),
    ])
    tbl_sph = pa.Table.from_arrays([pa.array([1]), pa.array([w0], type=pa.binary())], schema=sph_schema)
    with pytest.raises(ValueError, match="non-planar edge semantics"):
        zonal_stats(tbl_sph, tif, ["sum"], output="arrow")

    # 4. GeoArrow `crs_type: "srid"` normalization (4326 -> EPSG:4326; 3857 mismatches 4326 raster; 0 -> unknown)
    srid_3857 = pa.Table.from_arrays(
        [pa.array([w0], type=pa.binary())],
        schema=pa.schema([
            pa.field(
                "geom",
                pa.binary(),
                metadata={
                    b"ARROW:extension:name": b"geoarrow.wkb",
                    b"ARROW:extension:metadata": b'{"crs":"3857","crs_type":"srid"}',
                },
            )
        ]),
    )
    with pytest.raises(EngineError, match="EPSG:3857"):
        zonal_stats(srid_3857, tif, ["sum"], output="arrow")

    # 5. Registered PyArrow ExtensionType preserves CRS even when extracted as a standalone ExtensionArray!
    class _TestGeoArrowWkb(pa.ExtensionType):
        def __init__(self, meta_dict):
            self._meta = meta_dict
            super().__init__(pa.binary(), "geoarrow.wkb")

        def __arrow_ext_serialize__(self):
            return json.dumps(self._meta).encode()

        @classmethod
        def __arrow_ext_deserialize__(cls, storage_type, serialized):
            return cls(json.loads(serialized or b"{}"))

    pa.register_extension_type(_TestGeoArrowWkb({}))
    try:
        ext_type = _TestGeoArrowWkb({"crs": "EPSG:3857", "crs_type": "authority_code"})
        ext_arr = pa.ExtensionArray.from_storage(ext_type, pa.array([w0], type=pa.binary()))
        # Standalone ExtensionArray retains CRS and must fail against EPSG:4326 raster without reproject!
        with pytest.raises(EngineError, match="EPSG:3857"):
            zonal_stats(ext_arr, tif, ["sum"], output="arrow")
        # Inside a Table, ExtensionType metadata is also respected!
        ext_tbl = pa.Table.from_arrays([pa.array([1]), ext_arr], names=["id", "geom"])
        with pytest.raises(EngineError, match="EPSG:3857"):
            zonal_stats(ext_tbl, tif, ["sum"], output="arrow")
    finally:
        pa.unregister_extension_type("geoarrow.wkb")

    # 6. Raw plain Array extracted via `table.column("geom")` loses field-level metadata in PyArrow
    #    (when geoarrow.wkb is NOT registered as an ExtensionType); verify caller-explicit `crs` catches mismatches.
    tbl_3857 = pa.Table.from_arrays(
        [pa.array([w0], type=pa.binary())],
        schema=pa.schema([
            pa.field(
                "geom",
                pa.binary(),
                metadata={
                    b"ARROW:extension:name": b"geoarrow.wkb",
                    b"ARROW:extension:metadata": b'{"crs":"EPSG:3857","crs_type":"authority_code"}',
                },
            )
        ]),
    )
    with pytest.raises(EngineError, match="EPSG:3857"):
        zonal_stats(tbl_3857, tif, ["sum"], output="arrow")
    raw_col = tbl_3857.column("geom")  # PyArrow strips field metadata on plain ChunkedArray!
    assert not isinstance(raw_col.type, pa.ExtensionType)
    with pytest.raises(EngineError, match="EPSG:3857"):
        zonal_stats(raw_col, tif, ["sum"], crs="EPSG:3857", output="arrow")

    # 7. cleave_arrow rejects conflicting job["crs"] vs Arrow table CRS
    with Skarve() as eng:
        src = eng.infuse(str(tif))
        with pytest.raises(ValueError, match="EPSG:3857"):
            eng.cleave_arrow({
                "zones": tbl_3857,
                "slices": [{"id": "s0", "source": src.id}],
                "crs": "EPSG:4326",
            })


# ---------------------------------------------------------------------------
# DuckDB 1.5+ / 2.0+ native GEOMETRY tests (optional DuckDB dependency)
# ---------------------------------------------------------------------------


def test_duckdb_core_geometry_without_spatial_extension_roundtrip(tmp_path: Path):
    duckdb = pytest.importorskip("duckdb")
    tif = _write_test_geotiff(tmp_path / "wgs84.tif", crs="EPSG:4326")

    # Fresh connection WITHOUT `LOAD spatial` — pure core DuckDB GEOMETRY!
    con = duckdb.connect()

    # 1. Native DuckDB GEOMETRY('OGC:CRS84') -> DuckDBPyRelation (__arrow_c_stream__) -> Skarve -> Arrow -> DuckDB
    rel = con.sql("""
        SELECT
            1 AS id,
            'zone_a' AS label,
            'POLYGON ((1 1, 5 1, 5 5, 1 5, 1 1))'::GEOMETRY('OGC:CRS84') AS geom
        UNION ALL
        SELECT
            2 AS id,
            'zone_b' AS label,
            'POLYGON ((6 6, 10 6, 10 10, 6 10, 6 6))'::GEOMETRY('OGC:CRS84') AS geom
    """)
    res = zonal_stats(rel, tif, ["sum", "mean", "min", "max"], include=["id", "label", "geom"], output="arrow")
    assert res.num_rows == 2
    assert res.column("id").to_pylist() == [1, 2]
    assert res.schema.field("geom").metadata[b"ARROW:extension:name"] == b"geoarrow.wkb"

    # Register Skarve Arrow result straight back in DuckDB (still WITHOUT `LOAD spatial`)!
    con.register("enriched", res)
    desc = {row[0]: row[1] for row in con.sql("DESCRIBE SELECT * FROM enriched").fetchall()}
    assert desc["geom"].startswith("GEOMETRY(")
    assert "CRS84" in desc["geom"]
    rows = con.sql("SELECT id, label, sum, mean FROM enriched ORDER BY id").fetchall()
    assert len(rows) == 2
    assert rows[0][0] == 1 and rows[1][0] == 2 and rows[0][2] > rows[1][2] > 0

    # 2. Native DuckDB GEOMETRY with inline PROJJSON CRS (still WITHOUT `LOAD spatial`)
    projjson_3857 = json.dumps({
        "type": "ProjectedCRS",
        "name": "WGS 84 / Pseudo-Mercator",
        "id": {"authority": "EPSG", "code": 3857},
    })
    rel_3857 = con.sql(
        f"SELECT 1 AS id, 'POLYGON ((1 1, 5 1, 5 5, 1 5, 1 1))'::GEOMETRY('{projjson_3857}') AS geom"
    )
    # Must fail closed against EPSG:4326 raster!
    with pytest.raises(EngineError, match="EPSG:3857"):
        zonal_stats(rel_3857, tif, ["sum"], include=["id"], output="arrow")

    # 3. Native DuckDB GEOMETRY with unknown CRS (plain `::GEOMETRY`): works when explicit `crs=` matches
    rel_unknown = con.sql("SELECT 1 AS id, 'POLYGON ((1 1, 5 1, 5 5, 1 5, 1 1))'::GEOMETRY AS geom")
    res_unknown = zonal_stats(rel_unknown, tif, ["sum"], crs="EPSG:4326", include=["id", "geom"], output="arrow")
    assert res_unknown.num_rows == 1
    assert math.isclose(res_unknown.column("sum")[0].as_py(), rows[0][2], rel_tol=1e-12)
    con.register("unknown_rt", res_unknown)
    desc_u = {row[0]: row[1] for row in con.sql("DESCRIBE SELECT * FROM unknown_rt").fetchall()}
    assert desc_u["geom"] == "GEOMETRY"

    # 4. DuckDB large_binary setting (`SET arrow_large_buffer_size = true`)
    con_large = duckdb.connect()
    con_large.sql("SET arrow_large_buffer_size = true")
    t_large = con_large.sql(
        "SELECT 1 AS id, 'POLYGON ((1 1, 5 1, 5 5, 1 5, 1 1))'::GEOMETRY('OGC:CRS84') AS geom"
    ).to_arrow_table()
    assert t_large.schema.field("geom").type == pa.large_binary()
    res_large = zonal_stats(t_large, tif, ["sum"], include=["id", "geom"], output="arrow")
    assert math.isclose(res_large.column("sum")[0].as_py(), rows[0][2], rel_tol=1e-12)

    # 5. DuckDB RecordBatchReader streaming (`rel.to_arrow_reader()`)
    con_stream = duckdb.connect()
    reader = con_stream.sql(
        "SELECT i AS id, 'POLYGON ((1 1, 5 1, 5 5, 1 5, 1 1))'::GEOMETRY('OGC:CRS84') AS geom FROM range(5) t(i)"
    ).to_arrow_reader(batch_size=2)
    res_stream = zonal_stats(reader, tif, ["sum"], include=["id"], output="arrow")
    assert res_stream.num_rows == 5
    assert all(math.isclose(v, rows[0][2], rel_tol=1e-12) for v in res_stream.column("sum").to_pylist())


def test_duckdb_with_spatial_extension_crs_reprojection_and_axis_order(tmp_path: Path):
    duckdb = pytest.importorskip("duckdb")
    con = duckdb.connect()
    try:
        con.sql("LOAD spatial")
    except Exception as exc:
        pytest.skip(f"DuckDB spatial extension unavailable in this environment: {exc}")

    # Test Belgium Lambert 72 (EPSG:31370) raster with DuckDB EPSG:4326 and EPSG:31370 geometries
    # Verifies: authority CRS metadata, axis order (lon/lat x/y in WKB), fail-closed CRS mismatch,
    # explicit reproject=True, and round-trip back into DuckDB spatial functions (ST_Area).
    tif_31370 = _write_test_geotiff(
        tmp_path / "belgium_31370.tif",
        width=20,
        height=20,
        origin_x=148_000.0,
        origin_y=172_000.0,
        pixel_size=100.0,
        crs="EPSG:31370",
    )

    rel_31370 = con.sql("""
        SELECT
            10 AS id,
            'POLYGON ((148500 170500, 149500 170500, 149500 171500, 148500 171500, 148500 170500))'::GEOMETRY('EPSG:31370') AS geom
    """)
    out_31370 = zonal_stats(rel_31370, tif_31370, ["sum", "mean"], include=["id", "geom"], output="arrow")
    assert out_31370.num_rows == 1
    expected_sum = out_31370.column("sum")[0].as_py()
    assert expected_sum > 0

    # Round-trip back into DuckDB with spatial loaded: preserves GEOMETRY('EPSG:31370') and ST_Area!
    con.register("bel_enriched", out_31370)
    desc = {row[0]: row[1] for row in con.sql("DESCRIBE SELECT * FROM bel_enriched").fetchall()}
    assert "31370" in desc["geom"]
    area_val = con.sql("SELECT ST_Area(geom) FROM bel_enriched").fetchall()[0][0]
    assert math.isclose(area_val, 1_000_000.0, rel_tol=1e-9)

    # Now supply a WGS84 (EPSG:4326) polygon over Brussels (lon ~4.35, lat ~50.85, x=lon y=lat!)
    rel_4326 = con.sql("""
        SELECT
            20 AS id,
            'POLYGON ((4.345 50.842, 4.358 50.842, 4.358 50.852, 4.345 50.852, 4.345 50.842))'::GEOMETRY('EPSG:4326') AS geom
    """)
    # Must fail closed without reproject=True
    with pytest.raises(EngineError, match="EPSG:4326|EPSG:31370"):
        zonal_stats(rel_4326, tif_31370, ["sum"], include=["id"], output="arrow")
    # Succeeds with explicit reproject=True and matches OGC:CRS84 (proving lon/lat axis order!)
    out_reproj_4326 = zonal_stats(rel_4326, tif_31370, ["sum"], reproject=True, include=["id"], output="arrow")
    rel_crs84 = con.sql("""
        SELECT
            20 AS id,
            'POLYGON ((4.345 50.842, 4.358 50.842, 4.358 50.852, 4.345 50.852, 4.345 50.842))'::GEOMETRY('OGC:CRS84') AS geom
    """)
    out_reproj_crs84 = zonal_stats(rel_crs84, tif_31370, ["sum"], reproject=True, include=["id"], output="arrow")
    assert out_reproj_4326.column("sum")[0].as_py() > 0
    assert math.isclose(
        out_reproj_4326.column("sum")[0].as_py(),
        out_reproj_crs84.column("sum")[0].as_py(),
        rel_tol=1e-12,
    )
