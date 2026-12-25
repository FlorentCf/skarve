"""Zones in another CRS than the raster. Without GDAL, pyproj moves what the engine cannot."""
import math
import sys

import geopandas as gpd
import numpy as np
import pyproj
import pytest
import rasterio
import shapely
from rasterio.transform import from_origin
import xarray as xr

from skarve import Skarve, zonal_stats

STATS = ["coverage", "count", "sum", "min", "max", "median"]
RADIUS = 6378137.0


def write(path, crs, left, top, pixel, width, height):
    y, x = np.mgrid[0:height, 0:width]
    values = (np.sin(x / 7) * 100 + y).astype("f4")[None]
    profile = dict(driver="GTiff", width=width, height=height, count=1, dtype="float32", crs=crs)
    with rasterio.open(path, "w", transform=from_origin(left, top, pixel, pixel), **profile) as out:
        out.write(values)
    return path


def numbers(frame):
    return np.array([frame[name] for name in STATS], dtype="f8")


# In France, far beyond the rasters, with a hole, and a small one.
PLACES = [
    shapely.box(1, 46, 4, 48.5),
    shapely.box(-60, 20, 60, 70),
    shapely.Polygon([(2, 44), (6, 45), (3, 49.5)], [[(3, 45.5), (3.5, 45.6), (3.2, 46.5)]]),
    shapely.box(2.2, 48.8, 2.4, 48.9),
]


@pytest.mark.parametrize("raster_crs, left, top, pixel", [
    ("EPSG:3035", 3_200_000, 3_200_000, 10_000),
    ("EPSG:2154", 100_000, 7_100_000, 10_000),
    ("EPSG:32631", 100_000, 5_500_000, 10_000),
    ("EPSG:3857", -500_000, 6_500_000, 15_000),
])
@pytest.mark.parametrize("zones_crs", ["EPSG:4326", "EPSG:3034", "ESRI:102013"])
def test_edges_keep_their_course(tmp_path, zones_crs, raster_crs, left, top, pixel):
    raster = write(tmp_path / "dem.tif", raster_crs, left, top, pixel, 110, 110)
    zones = gpd.GeoDataFrame(geometry=PLACES, crs=4326)
    if zones_crs != "EPSG:4326":
        # Only corners are moved here, so that edges have another course.
        zones = zones.iloc[[0, 2, 3]].to_crs(zones_crs)
    found = zonal_stats(zones, raster, STATS, reproject=True)
    to_raster = pyproj.Transformer.from_crs(zones_crs, raster_crs, always_xy=True).transform
    near = zones.geometry
    if zones_crs == "EPSG:4326":
        near = near.intersection(shapely.box(-20, 35, 25, 60))
    fine = near.segmentize(near.length.max() / 40_000)
    expected = zonal_stats(shapely.transform(fine.values, to_raster, interleaved=False), raster, STATS)
    assert found["count"].min() > 1
    # No point of an outline is off by more than 1/10,000 of a pixel.
    np.testing.assert_allclose(numbers(found)[1:3], numbers(expected)[1:3], rtol=1e-5)
    assert np.array_equal(numbers(found)[3:], numbers(expected)[3:])
    # If only the corners are moved, the result is another one.
    corners = zonal_stats(zones.to_crs(raster_crs), raster, STATS)
    assert np.abs(numbers(corners)[2] / numbers(found)[2] - 1).max() > 1e-4
    # Neither the number of threads nor the other zones make a difference.
    assert np.array_equal(numbers(zonal_stats(zones, raster, STATS, reproject=True, threads=1)), numbers(found))
    alone = zonal_stats(zones.iloc[[1]], raster, STATS, reproject=True)
    assert np.array_equal(numbers(alone)[:, 0], numbers(found)[:, 1], equal_nan=True)


def test_all_ways_to_ask_give_the_same(tmp_path):
    raster = write(tmp_path / "dem.tif", "EPSG:3035", 3_200_000, 3_200_000, 10_000, 110, 110)
    zones = gpd.GeoSeries(PLACES[:3], crs=4326).to_crs("EPSG:2154")
    expected = zonal_stats(zones, raster, "sum", reproject=True)["sum"]
    options = {"crs": "EPSG:2154", "reproject": True, "metrics": ["sum"]}
    with Skarve() as sk:
        source = sk.infuse(raster)
        rows = [row for page in sk.cleave({
            "zones": [{"id": str(i), "version": "1", "geometry": zone} for i, zone in enumerate(zones)],
            "slices": [{"id": "dem", "spec": {"location": str(raster)}}],
            **options,
        }) for row in page["rows"]]
        assert [row["bands"][0]["fractional_sum"] for row in rows] == list(expected)
        for zone, total in zip(zones, expected, strict=True):
            assert source.carve(zone, **options)["bands"][0]["fractional_sum"] == total
            windows = (0, 0, 60, 110), (60, 0, 50, 110)
            parts = [source.carve_partial(zone, shard_window=window, **options) for window in windows]
            merged = sk.merge_partials(parts)["bands"][0]["fractional_sum"]
            # The corners of a zone that reaches far beyond the raster are in other places then.
            assert merged == pytest.approx(total, rel=1e-6)


def test_zones_around_a_pole(tmp_path):
    world = write(tmp_path / "world.tif", "EPSG:4326", -180, 90, 1, 360, 180)
    # All that is closer to a pole than 2,000 km.
    for crs, sign in (("EPSG:3413", 1), ("EPSG:3031", -1)):
        disk = gpd.GeoSeries([shapely.Point(0, 0).buffer(2e6, 90)], crs=crs)
        table = zonal_stats(disk, world, ["count", "min", "max", "sum"], reproject=True)
        edge = pyproj.Transformer.from_crs(crs, 4326, always_xy=True).transform(2e6, 0)[1]
        south, north = sorted((edge, sign * 90))
        belt = shapely.box(-180, south, 180, north)
        expected = zonal_stats([belt], world, ["count", "min", "max", "sum"])
        for name in ("count", "sum"):
            assert table[name][0] == pytest.approx(expected[name][0], rel=1e-3)
        assert table["min"][0] == expected["min"][0] and table["max"][0] == expected["max"][0]


def test_the_180th_meridian(tmp_path):
    # Two maps of the world. The first ends at the 180th meridian, and the second at 30 degrees west.
    pixel = math.tau * RADIUS / 720
    pacific_crs = f"+proj=merc +lon_0=150 +a={RADIUS} +b={RADIUS} +nadgrids=@null +units=m +no_defs"
    google = write(tmp_path / "google.tif", "EPSG:3857", -360 * pixel, 100 * pixel, pixel, 720, 200)
    pacific = write(tmp_path / "pacific.tif", pacific_crs, -100 * pixel, 100 * pixel, pixel, 300, 200)
    # Around Fiji, 10 pixels wide and 9.5 pixels high.
    south, north = (math.degrees(math.atan(math.sinh(row * pixel / RADIUS))) for row in (-40, -30.5))
    degrees = gpd.GeoSeries([shapely.box(177, south, 182, north)], crs=4326)
    mercator = gpd.GeoSeries([shapely.box(54 * pixel, -40 * pixel, 64 * pixel, -30.5 * pixel)], crs=pacific_crs)
    split = gpd.GeoSeries([shapely.box(177, south, 180, north) | shapely.box(-180, south, -178, north)], crs=4326)
    for zones in (degrees, mercator, split):
        for raster in (google, pacific):
            count = zonal_stats(zones, raster, "count", reproject=True)["count"][0]
            assert count == pytest.approx(95, rel=1e-6)


def test_rasters_with_their_own_north_pole():
    """Regional climate models turn the globe so that their pixels have about the same size."""
    description = {
        "grid_mapping_name": "rotated_latitude_longitude",
        "grid_north_pole_latitude": 39.25,
        "grid_north_pole_longitude": -162.0,
    }
    turned = pyproj.CRS.from_cf(description)
    x, y = np.arange(-28.21, 18, 0.44), np.arange(-23.21, 21.8, 0.44)
    to_degrees = pyproj.Transformer.from_crs(turned, 4326, always_xy=True).transform
    longitudes, latitudes = to_degrees(*np.meshgrid(x, y))
    # As `xarray.open_dataset` returns it, without the variable that describes the CRS.
    raster = xr.DataArray(latitudes, coords={"rlat": y, "rlon": x}, dims=("rlat", "rlon"))
    raster.encoding["grid_mapping"] = "rotated_pole"
    france = gpd.GeoSeries([PLACES[0], shapely.box(-90, 60, 80, 90)], crs=4326)
    stats = ["count", "mean", "min", "max"]
    with pytest.raises(ValueError, match="described in the variable rotated_pole, which is not part of it"):
        zonal_stats(france, raster, stats, reproject=True)
    table = zonal_stats(france, raster, stats, reproject=True, raster_crs=turned)
    # With decode_coords="all".
    described = raster.assign_coords(rotated_pole=((), 0, description))
    described.encoding = raster.encoding
    assert zonal_stats(france, described, stats, reproject=True).equals(table)
    # All pixels whose center is inside.
    for i, (west, south, east, north) in enumerate(france.bounds.to_numpy()):
        inside = (longitudes > west) & (longitudes < east) & (latitudes > south) & (latitudes < north)
        assert table["count"][i] == pytest.approx(inside.sum(), rel=0.06 if i == 0 else 0.01)
        assert table["mean"][i] == pytest.approx(latitudes[inside].mean(), abs=0.05)
        assert south - 0.5 < table["min"][i] < south + 0.5


def test_what_cannot_be_moved_is_named(tmp_path):
    raster = write(tmp_path / "dem.tif", "EPSG:3035", 3_200_000, 3_200_000, 10_000, 110, 110)
    # A corner of a map of the world that shows nothing.
    world = write(tmp_path / "world.tif", "EPSG:4326", -180, 90, 1, 360, 180)
    beyond = gpd.GeoSeries([shapely.box(-18e6, 8e6, -17e6, 9e6)], crs="ESRI:54009")
    with pytest.raises(RuntimeError, match=r"zone 0: .*has no place in the CRS of the raster"):
        zonal_stats(beyond, world, reproject=True)
    with Skarve() as sk, pytest.raises(RuntimeError, match="EPSG:999999"):
        sk.infuse(raster).carve(PLACES[0], crs="EPSG:999999", reproject=True)


def test_only_a_build_without_gdal_needs_pyproj(tmp_path, monkeypatch):
    raster = write(tmp_path / "dem.tif", "EPSG:3035", 3_200_000, 3_200_000, 10_000, 110, 110)
    zones = gpd.GeoSeries(PLACES[:1], crs=4326).to_crs("EPSG:27572")
    options = {"stats": "count", "crs": "EPSG:27572", "reproject": True}
    with Skarve() as sk:
        has_gdal = sk.call({"op": "backends"})["gdal"]
    with monkeypatch.context() as without:
        without.setitem(sys.modules, "pyproj", None)
        if has_gdal:
            count = zonal_stats([zones.to_wkb()[0]], raster, **options)["count"][0]
        else:
            with pytest.raises(ImportError, match="from EPSG:27572 to EPSG:3035: .* needs pyproj, which is not installed"):
                zonal_stats([zones.to_wkb()[0]], raster, **options)
            with Skarve() as sk, pytest.raises(RuntimeError, match="needs pyproj, which is not installed"):
                sk.infuse(raster).carve(zones[0], crs="EPSG:27572", reproject=True)
    found = zonal_stats(zones, raster, "count", reproject=True)["count"][0]
    assert found == count if has_gdal else found > 500
