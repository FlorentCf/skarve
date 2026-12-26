"""Zones in files: the engine reads GeoJSON and WKB itself, with no other package, also from a server."""

import json
import sys
import warnings

import geopandas as gpd
import numpy as np
import pyarrow.parquet as pq
import pytest
import shapely

from skarve import EngineError, RequestError, zonal_stats

RASTER = np.arange(100, dtype="f4").reshape(10, 10)
# A pixel is 1 wide, and the raster covers 0 to 10 in both directions.
PLACE = {"transform": (0, 1, 0, 10, 0, -1)}
STATS = "count sum mean"


def square(x, y, size=2.5):
    corners = [[x, y], [x + size, y], [x + size, y + size], [x, y + size], [x, y]]
    return {"type": "Polygon", "coordinates": [corners]}


def collection():
    both = {"type": "MultiPolygon", "coordinates": [square(3, 3)["coordinates"], square(6, 6)["coordinates"]]}
    high = {"type": "Polygon", "coordinates": [[[x, y, 7] for x, y in square(5, 1)["coordinates"][0]]]}
    zones = [
        (square(1, 1), {"name": "a", "n": 1, "day": "2024-02-03", "x": 1.5, "mixed": 1, "deep": {"k": [1, 2]}}),
        (None, {"name": "é", "n": None, "mixed": "text"}),
        (both, {"name": None, "n": 2**60, "x": 2, "yes": True}),
        (high, None),
    ]
    features = [{"type": "Feature", "geometry": geometry, "properties": values} for geometry, values in zones]
    return {"type": "FeatureCollection", "features": features}


def write(path, content):
    path.write_text(json.dumps(content, ensure_ascii=False), encoding="utf-8")
    return path


def measure(zones, **options):
    return zonal_stats(zones, RASTER, STATS, **{"output": "records", **PLACE, **options})


def hide(monkeypatch, *packages):
    """Let some packages seem to be not installed."""
    for package in packages:
        monkeypatch.setitem(sys.modules, package, None)


def test_a_file_has_the_same_zones_as_its_content(tmp_path):
    path, content = write(tmp_path / "zones.geojson", collection()), collection()
    for include in (True, ["yes", "name"], "n", None):
        assert measure(path, include=include) == measure(content, include=include)
    found = measure(path, include=True, output="geojson")
    assert found == measure(content, include=True, output="geojson")
    # As they were in the file, with heights.
    assert [feature["geometry"] for feature in found["features"]] == [f["geometry"] for f in content["features"]]
    lines = "".join(json.dumps(feature) + "\n" for feature in content["features"])
    for name in ("zones.geojsonl", "zones.NDJSON", "zones.json"):
        (tmp_path / name).write_text(lines)
        assert measure(tmp_path / name, include=True) == measure(content, include=True)
    wkb = shapely.to_wkb(shapely.geometry.shape(square(1, 1)))
    (tmp_path / "zone.wkb").write_bytes(wkb)
    assert measure(tmp_path / "zone.wkb") == measure(content)[:1]
    [zone] = measure(tmp_path / "zone.wkb", output="geojson")["features"]
    assert zone["geometry"] == square(1, 1)
    # Python writes these, although JSON does not have them.
    content["features"][0]["properties"].update(n=float("nan"), x=float("-inf"))
    assert [row["n"] for row in measure(write(path, content), include="n")] == [None, None, 2**60, None]


def test_the_result_can_have_the_zones_in_any_form(tmp_path):
    path = write(tmp_path / "zones.geojson", collection())
    expected = gpd.read_file(path)
    frame = measure(path, include=True, output="geopandas")
    assert frame.crs == "EPSG:4326" and list(frame.columns[-1:]) == ["geometry"]
    for found, geometry in zip(frame.geometry, expected.geometry, strict=True):
        assert (found is None) == (geometry is None)
        if found is not None:
            assert found.geom_type == geometry.geom_type and found.has_z == geometry.has_z
            assert found.equals(geometry)

    # Of outlines with a fault, those that Shapely can read are part of the result.
    ring = square(1, 1)["coordinates"][0]
    odd = [
        ({"type": "Polygon", "coordinates": [[[*point, 5][:2 + i % 2] for i, point in enumerate(ring)]]}, True),
        ({"type": "Polygon", "coordinates": [ring[:4]]}, False),
        ({"type": "LineString", "coordinates": ring}, True),
        ({"type": "Point", "coordinates": []}, True),
        ({"type": "Circle", "coordinates": [1, 2]}, False),
    ]
    with pytest.warns(UserWarning, match="3 zones are not valid"):
        found = measure(write(tmp_path / "odd.json", [zone for zone, _ in odd]), invalid="null", output="geopandas")
    assert [zone is not None for zone in found.geometry] == [is_there for _, is_there in odd]
    assert found.geometry[0].equals(shapely.geometry.shape(square(1, 1)))
    assert found.geometry.geom_type.tolist()[2:4] == ["LineString", "Point"]
    # A point without a place is no fault, but a zone without any pixels.
    assert [None if np.isnan(count) else count for count in found["count"]] == [2.5**2, None, None, 0, None]

    # Some of the formats have no place for heights of some of the zones only.
    content = collection()
    del content["features"][3]
    path = write(path, content)
    sums = [row["sum"] for row in measure(path)]
    # A column can have values of several types in GeoJSON, but in no other format.
    for output in ("arrow", "polars"):
        if output == "polars":
            pytest.importorskip("polars")
        table = measure(path, include=True, output=output)
        rows = table.to_pylist() if output == "arrow" else table.to_dicts()
        assert [row["mixed"] for row in rows] == ["1", "text", None]
        assert rows[0]["deep"] == {"k": [1, 2]} and rows[2]["n"] == 2**60
        assert [row["sum"] for row in rows] == sums
    for suffix in ("parquet", "geoparquet", "gpkg", "fgb", "shp"):
        written = measure(path, include=True, output=tmp_path / f"out.{suffix}")
        with open(written, "rb") as file:
            if suffix == "parquet":
                rows = pq.read_table(file).to_pylist()
            else:
                rows = (gpd.read_parquet(file) if suffix == "geoparquet" else gpd.read_file(written)).to_dict("records")
        assert [row["sum"] for row in rows] == sums, suffix
        assert [row["mixed"] for row in rows[:2]] == ["1", "text"], suffix
        if suffix != "parquet":
            assert [row["geometry"] is None for row in rows] == [False, True, False], suffix


def test_the_crs_of_a_file(tmp_path):
    named = {"type": "name", "properties": {"name": "urn:ogc:def:crs:EPSG::32631"}}
    path = write(tmp_path / "zones.geojson", {**collection(), "crs": named})
    result = measure(path, output="geojson")
    assert result["crs"]["properties"]["name"] == "urn:ogc:def:crs:EPSG::32631"
    assert measure(path, crs="EPSG:32631") == measure(collection())
    with pytest.raises(ValueError, match="the zones are in EPSG:32631, and not in EPSG:3035"):
        measure(path, crs="EPSG:3035")
    # Without a name it should be longitudes and latitudes, but the caller may know better.
    path = write(path, collection())
    assert "crs" not in measure(path, output="geojson")
    assert measure(path, crs="EPSG:3035", output="geojson")["crs"]["properties"]["name"] == "urn:ogc:def:crs:EPSG::3035"


@pytest.mark.parametrize("has_pyproj", [True, False])
def test_zones_can_name_their_crs(tmp_path, monkeypatch, has_pyproj):
    if not has_pyproj:
        hide(monkeypatch, "pyproj")

    def named(name):
        return {"type": "name", "properties": {"name": name}}

    def zones(*all_crs, **more):
        # As PostGIS writes them.
        features = [{"type": "Feature", "geometry": {**square(1, 1), "crs": crs}} for crs in all_crs]
        return {"type": "FeatureCollection", "features": features, **more}

    def crs_of(content, **options):
        """What both a file and its content lead to."""
        found = []
        for given in (write(tmp_path / "zones.geojson", content), content):
            with warnings.catch_warnings(record=True) as caught:
                warnings.simplefilter("always")
                crs = measure(given, output="geojson", raster_crs="EPSG:32631", **options)["crs"]
            found.append((crs["properties"]["name"], [str(warning.message) for warning in caught]))
        assert found[0] == found[1]
        return found[0]

    code, urn = named("EPSG:32631"), named("urn:ogc:def:crs:EPSG::32631")
    utm = "urn:ogc:def:crs:EPSG::32631", []
    assert crs_of(zones(code, urn, code)) == utm
    assert crs_of(zones(None, urn, crs=code)) == utm
    assert crs_of(zones(crs={"type": "EPSG", "properties": {"code": "32631"}})) == utm
    assert crs_of(zones(crs={"type": "OGC", "properties": {"urn": "urn:ogc:def:crs:EPSG::32631"}})) == utm
    # Geometries know more about themselves than their collection does.
    assert crs_of(zones(urn, code, crs=named("EPSG:4326"))) == utm
    # Zones without a CRS have that of the raster.
    link = {"type": "link", "properties": {"href": "there"}}
    warning = "the zones name a CRS that is not known: " + json.dumps(link)
    assert crs_of(zones(None, crs=link)) == (utm[0], [warning])
    assert crs_of(zones(None, crs=link), crs="EPSG:32631") == (utm[0], [warning])

    for content, message in [
        (zones(code, code, named("EPSG:32632")), "zone 0 is in EPSG:32631, but zone 2 is in EPSG:32632"),
        (zones(code, None), "zone 0 is in EPSG:32631, but zone 1 names no CRS"),
        (zones(None, code), "zone 0 names no CRS, but zone 1 is in EPSG:32631"),
    ]:
        for given in (write(tmp_path / "zones.geojson", content), content):
            with pytest.raises(ValueError, match=f"{message}$"):
                measure(given)
    # GDAL writes this for longitudes and latitudes.
    crs84 = zones(None, crs=named("urn:ogc:def:crs:OGC:1.3:CRS84"))
    for given in (write(tmp_path / "zones.geojson", crs84), crs84):
        assert measure(given, crs="EPSG:4326") == measure(zones(None))
        with pytest.raises(ValueError, match="and not in EPSG:32631"):
            measure(given, crs="EPSG:32631")


def test_geojson_needs_no_other_package(tmp_path, monkeypatch):
    path = write(tmp_path / "zones.geojson", collection())
    expected = {output: measure(path, include=True, output=output) for output in ("records", "geojson")}
    frame = measure(path, include=["n", "name"], output="pandas")
    gpd.read_file(path).to_file(tmp_path / "zones.gpkg")
    with open(tmp_path / "zones.parquet", "wb") as file:
        gpd.read_file(path).to_parquet(file)

    # GeoPandas comes with pyogrio, but not with pyarrow.
    hide(monkeypatch, "pyarrow")
    assert measure(tmp_path / "zones.parquet", include=["n", "name"], output="pandas").equals(frame)
    assert measure(tmp_path / "zones.gpkg", output="pandas").equals(frame[["count", "sum", "mean"]])
    found = measure(tmp_path / "zones.gpkg", include=["name"], output="pandas")
    assert found["name"].tolist()[:2] == ["a", "é"]

    hide(monkeypatch, "geopandas", "pyogrio", "pyproj", "rasterio", "shapely")
    for output, result in expected.items():
        assert measure(path, include=True, output=output) == result
    assert measure(path, include=["n", "name"], output="pandas").equals(frame)
    for name in "zones.gpkg", "zones.parquet":
        assert measure(tmp_path / name, include=["n", "name"], output="pandas").equals(frame)
    hint = r'which is not installed. `pip install "skarve-engine\[geo\]"` installs it'
    with pytest.raises(ImportError, match=f"a vector file needs geopandas, {hint}"):
        measure(tmp_path / "zones.gml")


def test_files_on_a_server(tmp_path, serve):
    write(tmp_path / "zones.geojson", collection())
    address = serve(tmp_path)
    assert measure(f"{address}/zones.geojson", include=True) == measure(tmp_path / "zones.geojson", include=True)
    with pytest.raises(EngineError, match="cannot read zones from none.geojson: the server has no such file") as error:
        measure(f"{address}/none.geojson?key=secret")
    assert "secret" not in str(error.value) and "127.0.0.1" not in str(error.value)


def test_json_can_also_be_something_that_only_gdal_reads(tmp_path):
    corners = [[1, 1], [1, 3.5], [3.5, 3.5], [3.5, 1], [1, 1]]
    esri = {
        "geometryType": "esriGeometryPolygon",
        "spatialReference": {"wkid": 4326},
        "fields": [{"name": "name", "type": "esriFieldTypeString"}],
        "features": [{"attributes": {"name": "a"}, "geometry": {"rings": [corners]}}],
    }
    path = write(tmp_path / "zones.json", esri)
    assert measure(path, include="name") == [{"name": "a", **measure(collection())[0]}]


def test_mistakes_are_explained(tmp_path, monkeypatch):
    path = write(tmp_path / "zones.geojson", collection())
    with pytest.raises(RequestError, match="the zones have no column q; there are name, n, day, x, mixed, deep, yes"):
        measure(path, include=["name", "q"])
    with pytest.raises(RequestError, match="GeoJSON has no layers"):
        measure(path, layer="zones")
    with pytest.raises(FileNotFoundError, match="none.geojson"):
        measure(tmp_path / "none.geojson")
    (tmp_path / "damaged.json").write_text('{"type": "FeatureCollection", "features": [{"type": ')
    with pytest.raises(EngineError, match="cannot read zones from .*damaged.json: EOF while parsing"):
        measure(tmp_path / "damaged.json")

    content = collection()
    content["features"][1]["geometry"] = {"type": "Point", "coordinates": [1, 2]}
    path = write(path, content)
    with pytest.raises(EngineError, match="1 zone is not valid; zone 1: .* a Point has no area"):
        measure(path)
    for output in ("records", "geojson", "geopandas"):
        with pytest.warns(UserWarning, match="1 zone is not valid and has no values"):
            found = measure(path, invalid="null", output=output)
    assert found.geometry[1] == shapely.Point(1, 2) and np.isnan(found["count"][1])
