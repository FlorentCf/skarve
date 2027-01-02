"""CRS normalization, equivalence, and interoperability tests for `skarve.projection`."""
from __future__ import annotations

import json
import os
import subprocess
import sys

import geopandas as gpd
import numpy as np
import pyproj
import pytest
import rasterio
import rasterio.crs
import shapely
from rasterio.transform import from_origin

import skarve
from skarve import projection


UTM33_WKT1 = rasterio.crs.CRS.from_epsg(32633).to_wkt()
UTM33_WKT2 = pyproj.CRS.from_epsg(32633).to_wkt()
UTM33_PROJJSON_DICT = pyproj.CRS.from_epsg(32633).to_json_dict()
UTM33_PROJJSON_STR = pyproj.CRS.from_epsg(32633).to_json()

CUSTOM_MERC_PROJ4 = "+proj=merc +lon_0=150 +a=6378137 +b=6378137 +units=m +no_defs"
CUSTOM_MERC_RIO = rasterio.crs.CRS.from_proj4(CUSTOM_MERC_PROJ4)
CUSTOM_MERC_PYPROJ = pyproj.CRS.from_proj4(CUSTOM_MERC_PROJ4)
CUSTOM_MERC_PROJJSON_DICT = CUSTOM_MERC_PYPROJ.to_json_dict()
CUSTOM_MERC_PROJJSON_STR = CUSTOM_MERC_PYPROJ.to_json()

DATUM_LESS_LAEA_PROJ4 = "+proj=laea +lat_0=52 +lon_0=10 +x_0=4321000 +y_0=3210000 +ellps=GRS80 +units=m +no_defs"


def _sample_grid():
    arr = np.arange(16, dtype=np.float32).reshape(4, 4)
    transform = from_origin(500_000.0, 5_000_040.0, 10.0, 10.0)
    zone = shapely.box(500_000.0, 5_000_000.0, 500_040.0, 5_000_040.0)
    return arr, transform, zone


def _clear_caches():
    projection._text_str.cache_clear()
    projection._text.cache_clear()


class _LegacyRasterioCRS:
    """Mimics rasterio < 1.5 CRS objects: no `min_confidence` kwarg, no `equals()` method."""

    def __init__(self, wkt, authority=("EPSG", "32633")):
        self._wkt = wkt
        self._authority = authority

    def to_authority(self):
        return self._authority

    def to_wkt(self):
        return self._wkt


class _LowConfidenceNoEqualsCRS:
    """Mimics a CRS object whose `to_authority(min_confidence=100)` returns None and lacks `.equals()`."""

    def __init__(self, wkt, authority=("EPSG", "32633")):
        self._wkt = wkt
        self._authority = authority

    def to_authority(self, *args, **kwargs):
        if kwargs.get("min_confidence", 0) >= 100:
            return None
        if "confidence_threshold" in kwargs:
            raise TypeError("unexpected keyword argument 'confidence_threshold'")
        return self._authority

    def to_wkt(self):
        return self._wkt


class _UnhashableWktCRS:
    """Unhashable duck-typed CRS object exposing `.to_wkt()` and `.to_authority()`."""

    __hash__ = None

    def __init__(self, wkt, authority=("EPSG", "32633")):
        self._wkt = wkt
        self._authority = authority

    def to_authority(self):
        return self._authority

    def to_wkt(self):
        return self._wkt


def test_rasterio_crs_zonal_stats_epsg():
    """RF-01 regression: rasterio.crs.CRS passed as raster_crs and/or crs must not crash."""
    arr, transform, zone = _sample_grid()
    rio_32633 = rasterio.crs.CRS.from_epsg(32633)

    res_both = skarve.zonal_stats(
        [zone], arr, ["count", "mean", "sum"], transform=transform, raster_crs=rio_32633, crs=rio_32633, output="records"
    )
    assert res_both == [{"count": 16.0, "mean": 7.5, "sum": 120.0}]

    res_raster_only = skarve.zonal_stats(
        [zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, output="records"
    )
    assert res_raster_only == [{"mean": 7.5}]

    res_zones_only = skarve.zonal_stats(
        [zone], arr, ["mean"], transform=transform, crs=rio_32633, output="records"
    )
    assert res_zones_only == [{"mean": 7.5}]

    res_mixed_str = skarve.zonal_stats(
        [zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, crs="EPSG:32633", output="records"
    )
    assert res_mixed_str == [{"mean": 7.5}]

    gdf = gpd.GeoDataFrame({"id": [1]}, geometry=[zone], crs="EPSG:32633")
    res_gdf = skarve.zonal_stats(
        gdf, arr, ["mean"], transform=transform, raster_crs=rio_32633, crs=rio_32633, output="geopandas"
    )
    assert res_gdf["mean"].iloc[0] == pytest.approx(7.5)
    assert res_gdf.crs == pyproj.CRS.from_epsg(32633)

    res_geojson = skarve.zonal_stats(
        [zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, crs=rio_32633, output="geojson"
    )
    assert res_geojson["crs"]["properties"]["name"] == "urn:ogc:def:crs:EPSG::32633"


def test_rasterio_crs_on_geotiff_source(tmp_path):
    """Passing `src.crs` from an open rasterio GeoTIFF into `zonal_stats` works seamlessly."""
    arr, transform, zone = _sample_grid()
    tif = tmp_path / "utm33.tif"
    with rasterio.open(
        tif, "w", driver="GTiff", width=4, height=4, count=1, dtype="float32", crs="EPSG:32633", transform=transform
    ) as dst:
        dst.write(arr, 1)

    with rasterio.open(tif) as src:
        rows = skarve.zonal_stats([zone], tif, ["count", "mean"], crs=src.crs, raster_crs=src.crs, output="records")
        assert rows == [{"count": 16.0, "mean": 7.5}]


def test_duck_typed_and_legacy_crs_objects():
    """Duck-typed CRS objects without pyproj's `min_confidence` or `.equals()` must never raise TypeError/AttributeError."""
    arr, transform, zone = _sample_grid()
    for obj in (
        _LegacyRasterioCRS(UTM33_WKT1),
        _LowConfidenceNoEqualsCRS(UTM33_WKT1),
        _UnhashableWktCRS(UTM33_WKT1),
    ):
        assert projection.text(obj) == "EPSG:32633"
        assert projection.is_same(obj, "EPSG:32633")
        assert projection.is_same(obj, rasterio.crs.CRS.from_epsg(32633))
        assert not projection.is_same(obj, "EPSG:4326")
        rows = skarve.zonal_stats(
            [zone], arr, ["mean"], transform=transform, raster_crs=obj, crs=obj, output="records"
        )
        assert rows == [{"mean": 7.5}]


@pytest.mark.parametrize(
    "crs_input, expected_code",
    [
        (rasterio.crs.CRS.from_epsg(32633), "EPSG:32633"),
        (rasterio.crs.CRS.from_epsg(4326), "EPSG:4326"),
        (rasterio.crs.CRS.from_string("OGC:CRS84"), "OGC:CRS84"),
        (rasterio.crs.CRS.from_string("ESRI:102013"), "ESRI:102013"),
        (pyproj.CRS.from_epsg(32633), "EPSG:32633"),
        (pyproj.CRS.from_string("OGC:CRS84"), "OGC:CRS84"),
        (pyproj.CRS.from_string("ESRI:102013"), "ESRI:102013"),
        ("EPSG:32633", "EPSG:32633"),
        ("epsg:32633", "EPSG:32633"),
        (32633, "EPSG:32633"),
        ("urn:ogc:def:crs:EPSG::32633", "EPSG:32633"),
        (UTM33_WKT1, "EPSG:32633"),
        (UTM33_WKT2, "EPSG:32633"),
        (UTM33_PROJJSON_DICT, "EPSG:32633"),
        (UTM33_PROJJSON_STR, "EPSG:32633"),
    ],
)
def test_text_normalizes_standard_crs_inputs(crs_input, expected_code):
    assert projection.text(crs_input) == expected_code


def test_custom_and_tampered_crs_never_collapse_falsely():
    """Custom WKT/PROJ4, datumless definitions, and tampered WKTs must keep their full WKT, not collapse to an EPSG code."""
    arr, transform, zone = _sample_grid()

    # Custom Mercator without EPSG code
    for custom in (CUSTOM_MERC_RIO, CUSTOM_MERC_PYPROJ, CUSTOM_MERC_PROJJSON_DICT, CUSTOM_MERC_PROJJSON_STR):
        txt = projection.text(custom)
        assert not txt.startswith("EPSG:")
        assert "Mercator" in txt or "MERCATOR" in txt.upper()
        rows = skarve.zonal_stats(
            [zone], arr, ["mean"], transform=transform, raster_crs=custom, crs=custom, output="records"
        )
        assert rows == [{"mean": 7.5}]

    # Datumless GRS80 LAEA must NOT collapse to EPSG:3035 (rasterio's default 70% threshold would falsely claim EPSG:3035).
    rio_datumless = rasterio.crs.CRS.from_proj4(DATUM_LESS_LAEA_PROJ4)
    txt_datumless = projection.text(rio_datumless)
    assert txt_datumless != "EPSG:3035"
    assert not projection.is_same(rio_datumless, "EPSG:3035")

    # Tampered WKT: retains AUTHORITY["EPSG","32633"] tag while altering false_easting!
    tampered_wkt = UTM33_WKT1.replace('PARAMETER["false_easting",500000]', 'PARAMETER["false_easting",500001]')
    assert tampered_wkt != UTM33_WKT1
    rio_tampered = rasterio.crs.CRS.from_wkt(tampered_wkt)
    assert projection.text(rio_tampered) != "EPSG:32633"
    assert not projection.is_same(rio_tampered, "EPSG:32633")
    with pytest.raises((ValueError, RuntimeError)):
        skarve.zonal_stats(
            [zone], arr, ["mean"], transform=transform, raster_crs=rio_tampered, crs="EPSG:32633", output="records"
        )


def test_crs_equivalence_and_mismatch_fail_closed():
    """Verify CRS equivalence across types and fail-closed rejection on CRS mismatch (unless reproject=True)."""
    arr, transform, zone = _sample_grid()
    rio_32633 = rasterio.crs.CRS.from_epsg(32633)
    rio_4326 = rasterio.crs.CRS.from_epsg(4326)
    py_32633 = pyproj.CRS.from_epsg(32633)

    # All representations of EPSG:32633 must be equivalent to each other.
    equivalents = [rio_32633, py_32633, "EPSG:32633", "epsg:32633", 32633, UTM33_WKT1, UTM33_WKT2, UTM33_PROJJSON_DICT, UTM33_PROJJSON_STR]
    for a in equivalents:
        for b in equivalents:
            assert projection.is_same(a, b), f"expected {a!r} == {b!r}"

    # Axis-order-independent WGS84 / CRS84 equivalence.
    assert projection.is_same(rio_4326, "OGC:CRS84")
    assert projection.is_same(rasterio.crs.CRS.from_string("OGC:CRS84"), "EPSG:4326")

    # Distinct CRSs must fail closed in is_same AND in zonal_stats(reproject=False).
    assert not projection.is_same(rio_32633, rio_4326)
    assert not projection.is_same(rio_32633, CUSTOM_MERC_RIO)
    assert not projection.is_same(UTM33_PROJJSON_DICT, "EPSG:4326")

    with pytest.raises((ValueError, RuntimeError)):
        skarve.zonal_stats(
            [zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, crs=rio_4326, output="records"
        )

    with pytest.raises((ValueError, RuntimeError)):
        skarve.zonal_stats(
            [zone], arr, ["mean"], transform=transform, raster_crs=UTM33_PROJJSON_DICT, crs="EPSG:4326", output="records"
        )

    # Explicit reproject=True with rasterio.crs.CRS on both sides succeeds and matches native result.
    to_4326 = pyproj.Transformer.from_crs(32633, 4326, always_xy=True).transform
    zone_4326 = shapely.transform(zone, lambda xy: np.column_stack(to_4326(xy[:, 0], xy[:, 1])))
    reproj_rows = skarve.zonal_stats(
        [zone_4326],
        arr,
        ["count", "mean"],
        transform=transform,
        raster_crs=rio_32633,
        crs=rio_4326,
        reproject=True,
        output="records",
    )
    assert reproj_rows[0]["count"] == pytest.approx(16.0, rel=1e-4)
    assert reproj_rows[0]["mean"] == pytest.approx(7.5, abs=1e-3)


def test_empty_rasterio_crs_fails_closed():
    """An empty rasterio.crs.CRS() must not silently match any valid CRS."""
    arr, transform, zone = _sample_grid()
    empty = rasterio.crs.CRS()
    assert not projection.is_same(empty, "EPSG:32633")
    assert not projection.is_same(empty, "")
    with pytest.raises((ValueError, RuntimeError)):
        skarve.zonal_stats(
            [zone], arr, ["mean"], transform=transform, raster_crs=empty, crs="EPSG:32633", output="records"
        )


def test_without_pyproj_monkeypatch(monkeypatch):
    """All supported CRS types work cleanly when pyproj is unavailable (monkeypatched)."""
    arr, transform, zone = _sample_grid()
    rio_32633 = rasterio.crs.CRS.from_epsg(32633)
    rio_4326 = rasterio.crs.CRS.from_epsg(4326)
    legacy = _LegacyRasterioCRS(UTM33_WKT1)

    monkeypatch.setitem(sys.modules, "pyproj", None)
    _clear_caches()
    try:
        assert projection.known(rio_32633) is None
        assert projection.text(rio_32633) == "EPSG:32633"
        assert projection.text(rio_4326) == "EPSG:4326"
        assert projection.text("EPSG:32633") == "EPSG:32633"
        assert projection.text(32633) == "EPSG:32633"
        assert projection.text(legacy) == UTM33_WKT1

        # Custom rasterio CRS emits valid WKT without pyproj.
        custom_txt = projection.text(CUSTOM_MERC_RIO)
        assert custom_txt == CUSTOM_MERC_RIO.to_wkt()

        # PROJJSON dict serializes to valid JSON (not single-quoted Python repr) without pyproj!
        pj_txt = projection.text(UTM33_PROJJSON_DICT)
        assert json.loads(pj_txt) == UTM33_PROJJSON_DICT

        # Equivalence checks without pyproj.
        assert projection.is_same(rio_32633, "EPSG:32633")
        assert projection.is_same(rio_32633, "epsg:32633")
        assert projection.is_same(rio_32633, 32633)
        assert projection.is_same(rio_4326, "OGC:CRS84")
        assert projection.is_same(CUSTOM_MERC_RIO, rasterio.crs.CRS.from_proj4(CUSTOM_MERC_PROJ4))
        assert projection.is_same(
            UTM33_PROJJSON_DICT,
            dict(reversed(list(UTM33_PROJJSON_DICT.items()))),
        )
        assert not projection.is_same(rio_32633, rio_4326)
        assert not projection.is_same(rio_32633, CUSTOM_MERC_RIO)

        # End-to-end zonal_stats without pyproj across rasterio CRS, WKT1, WKT2, PROJJSON dict/str, custom CRS.
        for crs_a, crs_b in (
            (rio_32633, rio_32633),
            (rio_32633, "EPSG:32633"),
            (legacy, "EPSG:32633"),
            (UTM33_WKT1, "EPSG:32633"),
            (UTM33_WKT2, "EPSG:32633"),
            (UTM33_PROJJSON_DICT, "EPSG:32633"),
            (UTM33_PROJJSON_STR, "EPSG:32633"),
            (CUSTOM_MERC_RIO, CUSTOM_MERC_RIO),
            (CUSTOM_MERC_PROJJSON_DICT, CUSTOM_MERC_RIO),
        ):
            rows = skarve.zonal_stats(
                [zone], arr, ["mean"], transform=transform, raster_crs=crs_a, crs=crs_b, output="records"
            )
            assert rows == [{"mean": 7.5}], f"failed for {crs_a!r} vs {crs_b!r}"

        # Mismatch still fails closed without pyproj.
        with pytest.raises((ValueError, RuntimeError)):
            skarve.zonal_stats(
                [zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, crs=rio_4326, output="records"
            )
        with pytest.raises((ValueError, RuntimeError)):
            skarve.zonal_stats(
                [zone],
                arr,
                ["mean"],
                transform=transform,
                raster_crs=UTM33_PROJJSON_DICT,
                crs="EPSG:4326",
                output="records",
            )
    finally:
        _clear_caches()


def test_without_pyproj_isolated_subprocess():
    """Verify full end-to-end execution in a fresh process where `pyproj` cannot be imported at all."""
    script = """
import json
import sys

class _BlockPyproj:
    def find_spec(self, fullname, path, target=None):
        if fullname == "pyproj" or fullname.startswith("pyproj."):
            raise ModuleNotFoundError("No module named 'pyproj'")
        return None

sys.meta_path.insert(0, _BlockPyproj())

import numpy as np
import rasterio.crs
import shapely
from rasterio.transform import from_origin
import skarve
from skarve import projection

arr = np.arange(16, dtype=np.float32).reshape(4, 4)
transform = from_origin(500_000.0, 5_000_040.0, 10.0, 10.0)
zone = shapely.box(500_000.0, 5_000_000.0, 500_040.0, 5_000_040.0)

rio_32633 = rasterio.crs.CRS.from_epsg(32633)
rio_4326 = rasterio.crs.CRS.from_epsg(4326)
rio_custom = rasterio.crs.CRS.from_proj4("+proj=merc +lon_0=150 +a=6378137 +b=6378137 +units=m +no_defs")
pj_dict = json.loads(sys.argv[1])

assert "pyproj" not in sys.modules
assert projection.text(rio_32633) == "EPSG:32633"
assert skarve.zonal_stats([zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, crs=rio_32633, output="records") == [{"mean": 7.5}]
assert skarve.zonal_stats([zone], arr, ["mean"], transform=transform, raster_crs=rio_custom, crs=rio_custom, output="records") == [{"mean": 7.5}]
assert skarve.zonal_stats([zone], arr, ["mean"], transform=transform, raster_crs=pj_dict, crs="EPSG:32633", output="records") == [{"mean": 7.5}]

# Pure-Rust reprojection without pyproj using rasterio.crs.CRS
zone_4326 = shapely.box(15.0, 45.15, 15.001, 45.151)
reproj = skarve.zonal_stats([zone_4326], arr, ["count"], transform=transform, raster_crs=rio_32633, crs=rio_4326, reproject=True, output="records")
assert len(reproj) == 1

try:
    skarve.zonal_stats([zone], arr, ["mean"], transform=transform, raster_crs=rio_32633, crs=rio_4326, output="records")
    raise AssertionError("expected CRS mismatch failure")
except (ValueError, RuntimeError):
    pass

assert "pyproj" not in sys.modules
"""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join(filter(None, sys.path))}
    proc = subprocess.run(
        [sys.executable, "-c", script, UTM33_PROJJSON_STR],
        capture_output=True,
        text=True,
        env=env,
        timeout=60,
    )
    assert proc.returncode == 0, proc.stderr


def test_rasterio_epsg_crs_does_not_import_pyproj():
    """Standard EPSG rasterio.crs.CRS queries do not incur an unnecessary pyproj import."""
    script = """
import sys
import numpy as np
import rasterio.crs
import shapely
from rasterio.transform import from_origin
import skarve

assert "pyproj" not in sys.modules
arr = np.arange(16, dtype=np.float32).reshape(4, 4)
tf = from_origin(500_000.0, 5_000_040.0, 10.0, 10.0)
zone = shapely.box(500_000.0, 5_000_000.0, 500_040.0, 5_000_040.0)
rio_crs = rasterio.crs.CRS.from_epsg(32633)
rows = skarve.zonal_stats([zone], arr, ["mean"], transform=tf, raster_crs=rio_crs, crs=rio_crs, output="records")
assert rows == [{"mean": 7.5}]
assert "pyproj" not in sys.modules
"""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join(filter(None, sys.path))}
    proc = subprocess.run([sys.executable, "-c", script], capture_output=True, text=True, env=env, timeout=60)
    assert proc.returncode == 0, proc.stderr
