"""A zone gives the same numbers whether a raster has longitudes from -180 to 180 or from 0 to 360."""

import json

import geopandas as gpd
import numpy as np
import pytest
import rasterio
from rasterio.transform import from_origin
import shapely
import xarray as xr

from skarve import EngineError, Skarve, zonal_stats

COLUMNS, ROWS, PIXEL = 144, 73, 2.5
METRICS = ["sum", "support", "min", "max"]
STATS = ["sum", "count", "min", "max"]
# The first pixels of climate data often have their center at longitude 0 and latitude 90.
CLIMATE, USUAL = -1.25, -181.25


def box(west, south, east, north):
    """Has corners in between, because an edge of more than 180 degrees could mean two things."""
    return shapely.box(west, south, east, north).segmentize(30)


ZONES = gpd.GeoSeries({
    "United Kingdom": box(-8, 50, 2, 59),
    "Brazil": box(-74, -34, -34, 5),
    "Japan": box(129, 31, 146, 46),
    "Fiji": box(177, -20, 182, -16),
    "the same, from the other side": box(-183, -20, -178, -16),
    "Pacific": box(120, -10, 290, 10),
    "France, from 0 to 360": box(355, 42, 368, 51),
    "Antarctica": box(-180, -90, 180, -60),
    "world": box(-180, -90, 180, 90),
    "around the edge of the climate data": shapely.Point(-1.25, 20).buffer(6),
    "islands": shapely.union_all([shapely.Point(x, 10).buffer(4) for x in (-170, -3, 5, 100, 178)]),
    "tiny": shapely.Point(-179.99, 60).buffer(0.01),
}, crs="EPSG:4326")


@pytest.fixture(scope="module")
def climate():
    return np.random.default_rng(4).normal(15, 10, (ROWS, COLUMNS)).astype("float32")


@pytest.fixture(scope="module")
def paths(tmp_path_factory, climate):
    """The same data with both kinds of longitudes."""
    folder, paths = tmp_path_factory.mktemp("longitudes"), {}
    for name, west, values in [("climate", CLIMATE, climate), ("usual", USUAL, np.roll(climate, COLUMNS // 2, 1))]:
        paths[name] = folder / f"{name}.tif"
        with rasterio.open(paths[name], "w", driver="GTiff", width=COLUMNS, height=ROWS, count=1, dtype="float32",
                           crs="EPSG:4326", transform=from_origin(west, 91.25, PIXEL, PIXEL), tiled=True,
                           blockxsize=32, blockysize=32) as dataset:
            dataset.write(values, 1)
    return paths


@pytest.fixture(scope="module")
def expected(paths):
    # Each pixel is a zone with its longitudes from -181.25 to 178.75, so that only the numbers of
    # whole pixels are needed.
    with rasterio.open(paths["usual"]) as dataset:
        values = dataset.read(1).astype(float)
    west, north = np.arange(COLUMNS) * PIXEL + USUAL, 91.25 - np.arange(ROWS) * PIXEL
    west, north = np.meshgrid(west, north)
    table = []
    for zone in ZONES:
        covered = np.zeros(values.shape)
        for turn in (-360, 0, 360):
            cells = shapely.box(west + turn, north - PIXEL, west + turn + PIXEL, north)
            covered += shapely.area(shapely.intersection(cells, zone)) / PIXEL**2
        touched = values[covered > 1e-9]
        table.append([(values * covered).sum(), covered.sum(), touched.min(), touched.max()])
    return np.array(table)


def test_zonal_stats(paths, expected, climate):
    longitudes = np.arange(COLUMNS) * PIXEL
    data = xr.DataArray(climate, dims=("latitude", "longitude"),
                        coords={"latitude": 90 - np.arange(ROWS) * PIXEL, "longitude": longitudes})
    turned = data.assign_coords(longitude=(longitudes + 180) % 360 - 180).sortby("longitude")
    for raster in [paths["climate"], paths["usual"], data, turned]:
        found = zonal_stats(ZONES, raster, STATS + ["coverage"], crs="EPSG:4326")
        np.testing.assert_allclose(found[STATS], expected, rtol=1e-6)
        np.testing.assert_allclose(found["coverage"], 1, rtol=1e-9)


@pytest.mark.parametrize("name", ["climate", "usual"])
def test_every_kind_of_query(paths, expected, tmp_path, name):
    zones = [json.loads(shapely.to_geojson(zone)) for zone in ZONES]

    def check(bands):
        found = [[band["fractional_sum"], band["covered_cell_equivalents"], band["min"], band["max"]] for band in bands]
        np.testing.assert_allclose(found, expected, rtol=1e-6)

    with Skarve() as sk:
        with sk.infuse(paths[name]) as source:
            check([source.carve(zone, metrics=METRICS)["bands"][0] for zone in zones])
            halves = [(0, 0, 70, ROWS), (70, 0, COLUMNS - 70, ROWS)]
            parts = [[source.carve_partial(zone, metrics=METRICS, shard_window=half) for half in halves]
                     for zone in zones]
            check([sk.merge_partials(part)["bands"][0] for part in parts])
            skv = tmp_path / "raster.skv"
            sk.compile_source(skv, source=source.id)
        for path in [paths[name], skv]:
            with sk.infuse(path) as source:
                check([source.carve(zone, metrics=METRICS)["bands"][0] for zone in zones])
            job = {"zones": [{"id": str(i), "version": "1", "geometry": zone} for i, zone in enumerate(zones)],
                   "slices": [{"id": "s", "spec": {"location": str(path)}}], "crs": "EPSG:4326", "metrics": METRICS}
            rows = {int(row["zone_id"]): row for page in sk.cleave(job) for row in page["rows"]}
            check([rows[i]["bands"][0] for i in range(len(zones))])


def test_a_place_that_a_raster_has_twice_counts_once(climate):
    # The last column repeats the first one, as some programs need to draw a map without a gap.
    values = np.concatenate([climate, climate[:, :1]], axis=1)
    transform = from_origin(CLIMATE, 91.25, PIXEL, PIXEL)
    found = zonal_stats(ZONES, values, ["sum", "coverage"], transform=transform, crs="EPSG:4326")
    once = zonal_stats(ZONES, climate, ["sum", "coverage"], transform=transform, crs="EPSG:4326")
    np.testing.assert_allclose(found, once, rtol=1e-9)
    # Neither do parts of the Pacific get into a raster of Europe.
    europe = climate[8:24, 4:16]
    transform = from_origin(CLIMATE + 4 * PIXEL, 91.25 - 8 * PIXEL, PIXEL, PIXEL)
    found = zonal_stats(ZONES, europe, "count", transform=transform, crs="EPSG:4326")["count"]
    assert (found[["Brazil", "Japan", "Fiji", "Pacific", "Antarctica"]] == 0).all()
    assert found["world"] == europe.size


def test_what_can_be_understood_in_two_ways_is_refused(paths):
    for zone, message in [
        (shapely.box(-179, 0, 179, 5), "longer than 180 degrees"),
        (box(-190, 0, 190, 5), "more than once around the globe"),
        (shapely.MultiPolygon([shapely.box(170, 0, 190, 5), shapely.box(-180, 0, -170, 5)]), "parts overlap"),
        (shapely.box(500_000, 0, 500_010, 5), "not a longitude and latitude"),
    ]:
        for path in paths.values():
            with pytest.raises(EngineError, match=message):
                zonal_stats([zone], path)
            table = zonal_stats([zone, ZONES["Japan"]], path, "coverage", invalid="null")
            assert np.isnan(table["coverage"][0]) and table["coverage"][1] == pytest.approx(1)


def test_a_repaired_zone_may_be_wide(paths, tmp_path):
    # Together, the parts have an edge longer than 180 degrees. None of them does.
    wide = shapely.MultiPolygon([box(-170, 0, 60, 40), box(20, 0, 165, 40)])
    zones = gpd.GeoSeries([wide, box(-170, 0, 165, 40)], crs="EPSG:4326")
    for path in paths.values():
        found = zonal_stats(zones, path, STATS, invalid="repair")
        np.testing.assert_allclose(found.iloc[0], found.iloc[1], rtol=1e-9)
    # On a map, and from a map.
    flat = np.random.default_rng(6).normal(size=(40, 80)).astype("float32")
    options = {"transform": from_origin(-20_000_000, 10_000_000, 500_000, 500_000), "raster_crs": "EPSG:3857"}
    found = zonal_stats(zones, flat, STATS, invalid="repair", reproject=True, **options)
    np.testing.assert_allclose(found.iloc[0], found.iloc[1], rtol=1e-6)
    for path in paths.values():
        found = zonal_stats(zones.to_crs(3857), path, STATS, invalid="repair", reproject=True)
        np.testing.assert_allclose(found.iloc[0], found.iloc[1], rtol=1e-6)
    # That does not turn an edge that can be understood in two ways into one that cannot.
    unclear = shapely.MultiPolygon([shapely.box(-179, 0, 179, 5), shapely.box(0, 0, 5, 10)])
    with pytest.raises(EngineError, match="longer than 180 degrees"):
        zonal_stats([unclear], paths["usual"], invalid="repair")
