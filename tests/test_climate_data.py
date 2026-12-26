"""Rasters of climate and weather data, which say in their own ways where their pixels are."""
import sys

import geopandas as gpd
import numpy as np
import pyproj
import pytest
import shapely
import xarray as xr

from skarve import EngineError, Skarve, zonal_stats

STATS = ["coverage", "count", "sum", "min", "max", "median"]
SPHERE = {"earth_radius": 6371229.0}
# The attributes of a grid, the units of its coordinates with how many metres or degrees they have, and the first
# coordinate of columns and rows with the size of a pixel, in metres or degrees.
GRIDS = {
    # A weather model of the United States.
    "hrrr": ({
        "grid_mapping_name": "lambert_conformal_conic", "standard_parallel": [38.5, 38.5],
        "longitude_of_central_meridian": 262.5, "latitude_of_projection_origin": 38.5, **SPHERE,
    }, "km", 1000, (-1_500_000, 1_200_000, 24_000)),
    # Sea ice around the North Pole.
    "ice": ({
        "grid_mapping_name": "polar_stereographic", "straight_vertical_longitude_from_pole": -45.0,
        "latitude_of_projection_origin": 90.0, "standard_parallel": 70.0, "semi_major_axis": 6378273.0,
        "semi_minor_axis": 6356889.449,
    }, "km", 1000, (-3_000_000, 3_000_000, 50_000)),
    # A regional climate model of Europe, with its own north pole.
    "cordex": ({
        "grid_mapping_name": "rotated_latitude_longitude", "grid_north_pole_latitude": 39.25,
        "grid_north_pole_longitude": -162.0,
    }, "degrees", 1, (-20.0, 20.0, 0.4)),
    # A satellite above South America, whose coordinates are the angles that it sees.
    "goes": ({
        "grid_mapping_name": "geostationary", "perspective_point_height": 35786023.0,
        "longitude_of_projection_origin": -75.0, "sweep_angle_axis": "x", "semi_major_axis": 6378137.0,
        "inverse_flattening": 298.2572221,
    }, "rad", 35786023, (-2_500_000, 2_500_000, 50_000)),
}
ZONES = {
    "hrrr": [shapely.box(-105, 35, -95, 41), shapely.Polygon([(-101, 33), (-93, 38), (-100, 44)])],
    "ice": [shapely.box(-180, 80, 180, 90), shapely.box(-60, 62, -20, 78)],
    "cordex": [shapely.box(-2, 43, 6, 49), shapely.Polygon([(5, 45), (20, 48), (9, 57)])],
    "goes": [shapely.box(-70, -10, -50, 5), shapely.Polygon([(-80, 0), (-65, 12), (-72, -15)])],
}


def grid(name, in_metres=False):
    """A raster whose rows go from the north to the south."""
    attributes, units, size, (left, top, pixel) = GRIDS[name]
    x, y = left + pixel * (np.arange(100) + 0.5), top - pixel * (np.arange(100) + 0.5)
    values = np.random.default_rng(1).normal(280, 10, (100, 100)).astype("f4")
    if in_metres:
        return xr.DataArray(values, coords={"y": y, "x": x}, dims=("y", "x"))
    dims = ("rlat", "rlon") if name == "cordex" else ("y", "x")
    coords = {dim: (dim, part / size, {"units": units}) for dim, part in zip(dims, (y, x))}
    data = xr.DataArray(values, coords=coords, dims=dims, name="t2m", attrs={"grid_mapping": "crs", "units": "K"})
    return xr.Dataset({"t2m": data, "crs": ((), 0, attributes)})


@pytest.fixture(params=GRIDS)
def case(request):
    """A dataset, zones in degrees on the same shape of the Earth, and their statistics."""
    raster_crs = pyproj.CRS.from_cf(GRIDS[request.param][0])
    zones = gpd.GeoSeries(ZONES[request.param], crs=4326)
    plain = grid(request.param, in_metres=True)
    expected = zonal_stats(zones, plain, STATS, reproject=True, raster_crs=raster_crs)
    assert expected["count"].min() > 50
    return grid(request.param), zones, expected


def same(found, expected):
    for name in STATS:
        assert found[name].to_numpy() == pytest.approx(expected[name].to_numpy(), rel=1e-9), name


def test_the_description_can_be_anywhere(case, monkeypatch):
    dataset, zones, expected = case
    # As xarray opens a file, and with decode_coords="all".
    found = zonal_stats(zones, dataset, STATS, reproject=True)
    same(found.rename(columns=lambda name: name.removeprefix("t2m_")), expected)
    one = dataset.set_coords("crs")["t2m"]
    same(zonal_stats(zones, one, STATS, reproject=True), expected)
    # Without the variable, nobody can know it.
    with pytest.raises(ValueError, match="described in the variable crs, which is not part of it"):
        zonal_stats(zones, dataset["t2m"], STATS, reproject=True)
    # Rows and columns can come in any order.
    same(zonal_stats(zones, one.transpose()[::-1], STATS, reproject=True), expected)
    # None of this needs pyproj, but for the CRS of a GeoSeries.
    pairs = {"type": "FeatureCollection", "features": [
        {"type": "Feature", "properties": {}, "geometry": shapely.geometry.mapping(zone)} for zone in zones
    ]}
    monkeypatch.setitem(sys.modules, "pyproj", None)
    same(zonal_stats(pairs, one, STATS, crs="EPSG:4326", reproject=True), expected)


@pytest.mark.parametrize("zarr_format", [2, 3])
def test_zarr_stores_say_the_same(case, tmp_path, zarr_format):
    dataset, zones, expected = case
    path = str(tmp_path / "data.zarr")
    dataset.to_zarr(path, zarr_format=zarr_format, consolidated=zarr_format == 2)
    found = zonal_stats(zones, {"location": path, "variable": "t2m"}, STATS, reproject=True)
    same(found, expected)


def test_arrays_in_memory_say_the_same(case):
    dataset, zones, expected = case
    one = dataset.set_coords("crs")["t2m"]
    for data in (one, one.transpose(), one.expand_dims("time")):
        with Skarve() as sk, sk.infuse_xarray(data) as source:
            same(zonal_stats(zones, source, STATS, reproject=True), expected)


def test_global_models_have_longitudes_and_latitudes(tmp_path):
    """Most of them do not say more about their CRS than that."""
    x, y = np.arange(0, 360, 2.5), np.arange(90, -90.1, -2.5)
    values = np.random.default_rng(1).normal(280, 10, (3, len(y), len(x))).astype("f4")
    zones = gpd.GeoSeries([shapely.box(-10, 35, 30, 60), shapely.box(100, -30, 140, 0)], crs=4326)
    for names, attributes in [
        (("latitude", "longitude"), ({}, {})),
        (("j", "i"), ({"units": "degrees_north"}, {"units": "degrees_east"})),
        (("y", "x"), ({"standard_name": "latitude", "units": "degrees"}, {"standard_name": "longitude"})),
    ]:
        coords = {name: (name, part, more) for name, part, more in zip(names, (y, x), attributes)}
        data = xr.DataArray(values, coords={"time": [1, 2, 3], **coords}, dims=("time", *names), name="t2m")
        table = zonal_stats(zones, data, "mean")
        assert table.shape == (2, 3)
        path = str(tmp_path / f"{names[0]}.zarr")
        data.to_dataset().to_zarr(path)
        assert zonal_stats(zones, {"location": path, "variable": "t2m"}, "mean").equals(table)
        with Skarve() as sk, sk.infuse_xarray(data) as source:
            assert zonal_stats(zones, source, "mean").equals(table)


def test_units_must_match_the_crs():
    data = grid("ice")["t2m"].drop_attrs()
    data.attrs["crs"] = "EPSG:3413"
    zones = gpd.GeoSeries(ZONES["ice"], crs=4326)

    def count(units):
        coords = {dim: data[dim].assign_attrs(units=units) for dim in data.dims}
        return zonal_stats(zones, data.assign_coords(coords), "count", reproject=True)["count"].tolist()

    # In metres, the raster would only be a few kilometres around the North Pole.
    assert count("m") == [10_000, 0]
    around, greenland = count("km")
    assert 100 < greenland < around < 5_000
    message = "the units of the coordinates do not match the CRS EPSG:3413: coordinates in degrees"
    with pytest.raises(EngineError, match=message):
        count("degrees_east")
