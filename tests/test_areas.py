"""Areas on the ground, compared with what pyproj finds along the outline of each pixel."""

import numpy as np
import pyproj
import pytest
import shapely
from rasterio.transform import Affine

from skarve import EngineError, zonal_stats

WIDTH, HEIGHT = 9, 7
SINUSOIDAL = "+proj=sinu +lon_0=0 +R=6371007.181 +units=m +no_defs"
TURNED = "+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +o_lon_p=0 +lon_0=18 +ellps=bessel +no_defs"
# A CRS, that of its longitudes and latitudes, the upper left corner of a raster, and its pixels.
PLACES = {
    "degrees": ("EPSG:4326", "EPSG:4326", (5.3, 71.2), 0.5),
    "equator": ("OGC:CRS84", "EPSG:4326", (-3, 3.5), 1),
    "pacific": ("EPSG:4326", "EPSG:4326", (356.5, -40), 0.25),
    "web": ("EPSG:3857", "EPSG:4326", (1e6, 9e6), 50_000),
    "utm": ("EPSG:32631", "EPSG:4326", (300_000, 6e6), 30),
    "far-from-utm": ("EPSG:32733", "EPSG:4326", (-900_000, 8e6), 20_000),
    "europe": ("EPSG:3035", "EPSG:4258", (4e6, 3e6), 10_000),
    "conic": ("EPSG:3034", "EPSG:4258", (3e6, 4e6), 10_000),
    "britain": ("EPSG:27700", "EPSG:4277", (4e5, 5e5), 1000),
    "america": ("EPSG:5070", "EPSG:4269", (-1e6, 2e6), 30_000),
    "switzerland": ("EPSG:2056", "EPSG:4150", (2.6e6, 1.2e6), 100),
    "feet": ("EPSG:2263", "EPSG:4269", (980_000, 200_000), 100),
    "north": ("EPSG:3413", "EPSG:4326", (-8e5, -5e5), 12_500),
    "sphere": (SINUSOIDAL, "+proj=longlat +R=6371007.181 +no_defs", (1e6, 5e6), 4633.127),
    "turned": (TURNED, "+proj=longlat +ellps=bessel +no_defs", (-8, 6), 0.44),
}


@pytest.fixture(params=PLACES)
def place(request):
    crs, base, corner, pixel = PLACES[request.param]
    return crs, base, Affine(pixel, 0, corner[0], 0, -pixel, corner[1])


def geodesic_area(shape, crs, base):
    """The area of a shape on the ellipsoid, along an outline that is straight in a CRS."""
    shape = shapely.segmentize(shape, shape.length / 400)
    to_base = pyproj.Transformer.from_crs(crs, base, always_xy=True)
    lon, lat = to_base.transform(*shape.exterior.coords.xy, errcheck=True)
    area, _ = pyproj.CRS(base).get_geod().polygon_area_perimeter(lon, lat)
    return abs(area)


def pixel_boxes(transform):
    for row in range(HEIGHT):
        for column in range(WIDTH):
            yield shapely.box(*(transform @ (column, row + 1)), *(transform @ (column + 1, row)))


def zones_at(transform):
    """A circle, a sliver, one pixel, and a zone that reaches beyond the raster."""
    shapes = [
        shapely.Point(4.2, 3.4).buffer(2.7),
        shapely.Polygon([(0.2, 0.3), (8.7, 5.1), (0.3, 0.6)]),
        shapely.box(5, 2, 6, 3),
        shapely.box(7.5, 4.5, 11, 9),
    ]
    a, b, c, d, e, f = transform[:6]
    return [shapely.affinity.affine_transform(shape, [a, b, d, e, c, f]) for shape in shapes]


def test_each_pixel_has_its_area_on_the_ellipsoid(place):
    crs, base, transform = place
    pixels = list(pixel_boxes(transform))
    expected = [geodesic_area(pixel, crs, base) for pixel in pixels]
    ones = np.ones((HEIGHT, WIDTH), "u1")
    table = zonal_stats(pixels, ones, ["area", "count"], transform=transform, raster_crs=crs)
    np.testing.assert_allclose(table["area"], expected, rtol=2e-7)
    np.testing.assert_allclose(table["count"], 1, rtol=1e-9)


def test_pixels_can_count_with_their_area(place):
    crs, base, transform = place
    random = np.random.default_rng(5)
    elevation = random.normal(500, 200, (HEIGHT, WIDTH)).astype("f4")
    classes = random.integers(0, 4, (HEIGHT, WIDTH)).astype("f4")
    elevation[1, 2] = classes[3, 3] = np.nan
    stats = ["area", "weights", "weighted_sum", "weighted_mean", "weighted_median", "weighted_std",
             "weighted_majority", "class_area", "weighted_frac"]
    zones = zones_at(transform)
    table = zonal_stats(zones, np.stack([elevation, classes]), stats, transform=transform,
                        raster_crs=crs, weights="area", output="numpy")

    pixels = list(pixel_boxes(transform))
    ground = np.array([geodesic_area(pixel, crs, base) for pixel in pixels])
    for i, zone in enumerate(zones):
        covered = np.array([pixel.intersection(zone).area / pixel.area for pixel in pixels])
        for band, values in enumerate([elevation, classes], 1):
            values = values.ravel()
            used = (covered > 0) & np.isfinite(values)
            weights, values = (covered * ground)[used], values[used].astype(float)
            mean = np.average(values, weights=weights)
            sizes = {value: weights[values == value].sum() for value in np.unique(values)}
            order = np.argsort(values)
            middle = np.searchsorted(np.cumsum(weights[order]), weights.sum() / 2)
            expected = {
                "area": weights.sum(),
                "weights": weights.sum(),
                "weighted_sum": values @ weights,
                "weighted_mean": mean,
                "weighted_median": values[order][middle],
                "weighted_std": np.sqrt(np.average((values - mean) ** 2, weights=weights)),
            }
            if band == 2:
                expected["weighted_majority"] = max(sizes, key=sizes.get)
                for value in range(4):
                    size = sizes.get(value, 0)
                    expected[f"class_area_{value}"] = size
                    expected[f"weighted_frac_{value}"] = size / weights.sum()
            for name, value in expected.items():
                found = table[f"band_{band}_{name}"][i]
                assert found == pytest.approx(value, rel=1e-5), (i, band, name)


def test_maps_that_keep_areas_have_equal_pixels():
    random = np.random.default_rng(8)
    classes = random.integers(1, 4, (1200, 1100)).astype("u1")
    for crs, corner, pixel in [
        ("EPSG:3035", (4e6, 3e6), 10),
        ("EPSG:3035", (3e6, 4e6), 1000),
        ("EPSG:5070", (-1e6, 2e6), 30),
        ("EPSG:3408", (0, 1e6), 1000),
    ]:
        transform = Affine(pixel, 0, corner[0], 0, -pixel, corner[1])
        # Whole pixels, so that classes often have the same size.
        zones = []
        for column, row in random.integers(0, 1090, (300, 2)):
            columns, rows = random.integers(1, 7, 2)
            corners = transform @ (column, row + rows), transform @ (column + columns, row)
            zones.append(shapely.box(*corners[0], *corners[1]))
        stats = ["area", "count", "majority", "weighted_majority", "minority", "weighted_minority",
                 "class_area", "class_count"]
        table = zonal_stats(zones, classes, stats, transform=transform, raster_crs=crs,
                            weights="area")
        same = {"rtol": 1e-12, "err_msg": f"{crs} {pixel}"}
        np.testing.assert_allclose(table["area"], table["count"] * pixel**2, **same)
        np.testing.assert_allclose(table["class_area_2"], table["class_count_2"] * pixel**2, **same)
        assert (table["weighted_majority"] == table["majority"]).all()
        assert (table["weighted_minority"] == table["minority"]).all()


def test_zones_in_another_crs_have_their_area():
    # Two degrees of longitude and one of latitude in the south of Norway.
    zone = shapely.box(8, 60, 10, 61)
    outline = shapely.segmentize(zone, 0.01)
    expected = abs(pyproj.Geod(ellps="WGS84").geometry_area_perimeter(outline)[0])
    for crs, corner, pixel in [
        ("EPSG:4326", (7, 62), 0.01),
        ("EPSG:3857", (8e5, 8.8e6), 2000),
        ("EPSG:32632", (4e5, 6.9e6), 500),
        ("EPSG:3035", (4.1e6, 4.4e6), 1000),
    ]:
        transform = Affine(pixel, 0, corner[0], 0, -pixel, corner[1])
        table = zonal_stats([zone], np.ones((800, 800), "u1"), ["area", "coverage"],
                            transform=transform, raster_crs=crs, crs="EPSG:4326", reproject=True)
        assert table["coverage"][0] == pytest.approx(1)
        # The outline follows the parallels, but only to a small part of a pixel.
        assert table["area"][0] == pytest.approx(expected, rel=2e-5), crs


def test_a_raster_without_a_place_on_the_earth_has_no_areas():
    zone, ones = shapely.box(1, 1, 3, 2), np.ones((5, 5), "u1")
    transform = Affine(1, 0, 0, 0, -1, 5)
    with pytest.raises(EngineError, match="does not say its CRS.*pass the CRS"):
        zonal_stats(zone, ones, "area", transform=transform)
    with pytest.raises(EngineError, match="does not say its CRS"):
        zonal_stats(zone, ones, "weighted_mean", transform=transform, weights="area")
    # Without them, it makes no difference.
    assert zonal_stats(zone, ones, "mean", transform=transform, weights="area")["mean"][0] == 1
    with pytest.raises(EngineError, match='number of a band, or "area"'):
        zonal_stats(zone, ones, "weighted_mean", transform=transform, weights="size")
    # North of the pole there is nothing.
    beyond = Affine(1, 0, 0, 0, -1, 93)
    table = zonal_stats([shapely.box(0, 88, 1, 92), shapely.box(0, 91, 1, 92)], ones,
                        ["area", "count"], transform=beyond, raster_crs="EPSG:4326")
    globe = pyproj.Geod(ellps="WGS84")
    top = abs(globe.polygon_area_perimeter([0, 1, 1, 0], [88, 88, 90, 90])[0])
    assert table["area"].tolist() == pytest.approx([top, 0], rel=1e-4)
    assert table["count"].tolist() == [4, 1]
