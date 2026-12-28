"""`zonal_stats` takes zones and rasters in any usual form, and gives the right numbers."""

import _thread
import json
import threading
import time
import warnings

import geopandas as gpd
import numpy as np
import pandas as pd
import pyarrow as pa
import pyarrow.parquet as pq
import pytest
import rasterio
from rasterio.transform import Affine
from rasterio.vrt import WarpedVRT
import shapely
import xarray as xr

import skarve
from skarve import EngineError, Skarve, zonal_stats

WIDTH, HEIGHT, NODATA = 60, 50, -9999.0
CRS = "EPSG:32631"
TRANSFORM = Affine(10, 0, 500_000, 0, -10, 6_000_000)
STATS = ["count", "sum", "mean", "min", "max", "median"]


@pytest.fixture(scope="module")
def values():
    random = np.random.default_rng(3)
    values = random.normal(100, 30, (3, HEIGHT, WIDTH)).astype("f4").round(1)
    values[random.random(values.shape) < 0.1] = NODATA
    values[2] = np.abs(values[2]) % 5
    return values


@pytest.fixture(scope="module")
def folder(tmp_path_factory, values):
    folder = tmp_path_factory.mktemp("zonal")
    write(folder / "dem.tif", values)
    zones().to_file(folder / "zones.gpkg")
    zones().to_file(folder / "zones.geojson")
    # Not by name: with GDAL from Homebrew there are two copies of Arrow, which disturbs pyarrow.
    with open(folder / "zones.parquet", "wb") as file:
        zones().to_parquet(file)
    return folder


def write(path, values, crs=CRS, nodata=NODATA, transform=TRANSFORM, **options):
    options = {"tiled": True, "blockxsize": 16, "blockysize": 16, "compress": "deflate", **options}
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", rasterio.errors.NotGeoreferencedWarning)
        with rasterio.open(path, "w", driver="GTiff", width=values.shape[2], height=values.shape[1],
                           count=len(values), dtype=values.dtype, nodata=nodata, crs=crs,
                           transform=transform, **options) as dataset:
            dataset.write(values)
    return path


def zones():
    def at(x, y):
        return 500_000 + 10 * x, 6_000_000 - 10 * y

    circle = shapely.Point(at(20, 20)).buffer(83.3)
    shapes = [
        shapely.box(*at(3, 9), *at(8, 4)),
        circle,
        circle.difference(shapely.Point(at(21, 20)).buffer(31)),
        shapely.MultiPolygon([shapely.Point(at(40, 10)).buffer(25), shapely.Point(at(50, 30)).buffer(47)]),
        shapely.Point(at(59, 49)).buffer(60),
        shapely.Point(at(33.3, 41.7)).buffer(1.5),
        shapely.Polygon([at(1, 1), at(59, 2.5), at(1, 1.2)]),
        shapely.box(*at(100, 200), *at(110, 190)),
    ]
    names = [f"zone {i}" for i in range(len(shapes))]
    return gpd.GeoDataFrame({"name": names, "code": range(10, 18)}, geometry=shapes, crs=CRS)


def digits(result):
    """The statistics as an array, without the columns of the zones."""
    if isinstance(result, pa.Table):
        result = result.to_pandas()
    return np.asarray(result[[c for c in result.columns if c not in ("name", "code", "geometry")]], dtype=float)


def test_values_are_those_of_the_covered_parts_of_the_pixels(folder, values):
    result = zonal_stats(zones(), folder / "dem.tif", ["count", "pixels", "coverage", "sum", "mean", "min", "max"])
    x, y = np.meshgrid(np.arange(WIDTH), np.arange(HEIGHT))
    pixels = shapely.box(500_000 + 10 * x, 6_000_000 - 10 * y - 10, 500_010 + 10 * x, 6_000_000 - 10 * y)
    assert list(result.columns[:8]) == [f"band_1_{s}" for s in ("count", "pixels", "coverage", "sum", "mean", "min", "max")] + ["band_2_count"]
    for zone, (_, row) in zip(zones().geometry, result.iterrows()):
        area = shapely.area(shapely.intersection(zone, pixels)) / 100
        for band in (1, 2, 3):
            raw = values[band - 1].astype("f8")
            used = (area > 0) & (raw != NODATA)
            found = [row[f"band_{band}_{s}"] for s in ("count", "pixels", "sum")]
            np.testing.assert_allclose(found, [area[used].sum(), used.sum(), (area * raw)[used].sum()], rtol=1e-9)
            if used.any():
                found = [row[f"band_{band}_{s}"] for s in ("mean", "min", "max")]
                np.testing.assert_allclose(found, [np.average(raw[used], weights=area[used]), raw[used].min(), raw[used].max()], rtol=1e-9)
            else:
                assert np.isnan(row[f"band_{band}_mean"])


def test_zones_can_come_in_any_form(folder):
    frame = zones()
    raster = folder / "dem.tif"
    expected = digits(zonal_stats(frame, raster, STATS))
    collection = json.loads(frame.to_json())
    wkb = frame.geometry.to_wkb().tolist()
    table = pq.read_table((folder / "zones.parquet").open("rb"))
    forms = {
        "GeoSeries": frame.geometry,
        "GeometryArray": frame.geometry.values,
        "Shapely": list(frame.geometry),
        "WKB": wkb,
        "WKT": shapely.to_wkt(frame.geometry.values, rounding_precision=-1).tolist(),
        "FeatureCollection": collection,
        "features": collection["features"],
        "GeoJSON": [feature["geometry"] for feature in collection["features"]],
        "Arrow table": table,
        "Arrow batch": table.combine_chunks().to_batches()[0],
        "Arrow column": table["geometry"],
        "Arrow array": pa.array(wkb),
        "Arrow large_binary": pa.array(wkb, type=pa.large_binary()),
        "Arrow chunks": pa.chunked_array([wkb[:3], [], wkb[3:]], type=pa.binary()),
        "frame of WKB": pd.DataFrame({"geometry": wkb}),
        "column of WKB": pd.Series(wkb),
        "GeoPackage": folder / "zones.gpkg",
        "GeoJSON file": str(folder / "zones.geojson"),
        "Parquet": folder / "zones.parquet",
    }
    for name, form in forms.items():
        options = {"crs": CRS} if name in ("GeoJSON", "features") else {}
        assert np.array_equal(digits(zonal_stats(form, raster, STATS, **options)), expected, equal_nan=True), name
    one = zonal_stats(frame.geometry[1], raster, STATS)
    assert np.array_equal(digits(one), expected[1:2])
    assert np.array_equal(digits(zonal_stats(shapely.geometry.mapping(frame.geometry[1]), raster, STATS)), expected[1:2])


def test_rasters_can_come_in_any_form(folder, values):
    frame = zones()
    path = folder / "dem.tif"
    expected = digits(zonal_stats(frame, path, STATS))

    def check(raster, name, exact=True, **options):
        found = digits(zonal_stats(frame, raster, STATS, **options))
        if exact:
            assert np.array_equal(found, expected, equal_nan=True), name
        else:
            np.testing.assert_allclose(found, expected, rtol=1e-12, err_msg=name)

    check(str(path), "path")
    check({"location": str(path)}, "specification")
    check(values, "array", transform=TRANSFORM, nodata=NODATA)
    check(np.where(values == NODATA, np.nan, values), "array with NaN", transform=TRANSFORM.to_gdal())
    check(np.ma.masked_equal(values, NODATA), "masked array", transform=TRANSFORM)
    with rasterio.open(path) as dataset:
        check(dataset, "rasterio")
        with WarpedVRT(dataset) as warped:
            check(warped, "WarpedVRT")
        with rasterio.MemoryFile(path.read_bytes()) as memory, memory.open() as dataset:
            check(dataset, "MemoryFile")
    # Written by xarray with coordinates of the centers of the pixels.
    x = 500_005 + 10.0 * np.arange(WIDTH)
    y = 5_999_995 - 10.0 * np.arange(HEIGHT)
    data = xr.DataArray(values, dims=("band", "y", "x"), coords={"y": y, "x": x}, attrs={"crs": CRS, "_FillValue": NODATA})
    check(data, "DataArray")
    check(data.transpose("x", "band", "y"), "transposed")
    check(data.isel(y=slice(None, None, -1)), "south up", exact=False)
    check(data.rename(x="lon", y="lat"), "other names")
    with Skarve() as sk:
        with sk.infuse(str(path)) as source:
            check(source, "Source")
            assert np.array_equal(digits(source.zonal_stats(frame, STATS)), expected, equal_nan=True)


def test_results_can_have_any_form(folder):
    frame = zones().set_index(pd.Index(list("abcdefgg"), name="id"))
    raster = folder / "dem.tif"
    options = {"stats": "mean max", "bands": 1, "include": ["name"]}
    expected = zonal_stats(frame, raster, **options)
    assert list(expected.columns) == ["name", "mean", "max"] and expected.index.equals(frame.index)
    assert expected["name"].tolist() == frame["name"].tolist()
    assert expected["mean"].isna().tolist() == [False] * 7 + [True]

    with_shapes = zonal_stats(frame, raster, output="geopandas", **options)
    assert with_shapes.crs == frame.crs and with_shapes.geometry.equals(frame.geometry)
    pd.testing.assert_frame_equal(pd.DataFrame(with_shapes.drop(columns="geometry")), expected)
    read = zonal_stats(folder / "zones.gpkg", raster, output="geopandas", **options)
    assert read.crs == frame.crs and read.geometry.geom_equals(zones().geometry).all()

    table = zonal_stats(frame, raster, output="arrow", **options)
    assert table.schema.names == ["name", "mean", "max"] and table["mean"].null_count == 1
    records = zonal_stats(frame, raster, output="records", **options)
    assert records == table.to_pylist() and records[7] == {"name": "zone 7", "mean": None, "max": None}
    arrays = zonal_stats(frame, raster, output="numpy", **options)
    assert np.array_equal(arrays["mean"], expected["mean"], equal_nan=True) and arrays["name"][0] == "zone 0"

    everything = zonal_stats(folder / "zones.parquet", raster, "mean", bands=1, include=True)
    assert list(everything.columns) == ["name", "code", "mean"] and everything["code"].tolist() == list(range(10, 18))
    properties = zonal_stats(json.loads(zones().to_json()), raster, "mean", bands=1, include=True, output="records")
    assert [row["code"] for row in properties] == list(range(10, 18))
    with pytest.raises(ValueError, match="column mean"):
        zonal_stats(frame.assign(mean=0), raster, "mean", bands=1, include=True)
    # With several bands the statistic has another name.
    assert "mean" in zonal_stats(frame.assign(mean=0), raster, "mean", include=True)
    with pytest.raises(ValueError, match="unknown output"):
        zonal_stats(frame, raster, output="excel")


def test_polars(folder):
    pl = pytest.importorskip("polars")
    expected = zonal_stats(zones(), folder / "dem.tif", "mean", bands=1, include="name", output="records")
    for form in (pl.read_parquet(folder / "zones.parquet"), pl.scan_parquet(folder / "zones.parquet").collect()):
        frame = zonal_stats(form, folder / "dem.tif", "mean", bands=1, include="name", output="polars")
        assert isinstance(frame, pl.DataFrame) and frame.to_dicts() == expected


def test_zones_and_raster_must_have_the_same_crs(folder, tmp_path, values):
    frame, raster = zones().iloc[:7], folder / "dem.tif"
    expected = digits(zonal_stats(frame, raster, STATS))
    # `to_crs` moves only the corners, so there must be enough of them.
    degrees = frame.set_geometry(frame.segmentize(5)).to_crs(4326)
    with pytest.raises(ValueError, match="in EPSG:4326, but the raster is in EPSG:32631; pass `reproject`"):
        zonal_stats(degrees, raster)
    moved_df = zonal_stats(degrees, raster, STATS, reproject=True)
    moved = digits(moved_df)
    # Zone 0 is aligned exactly to pixel edges in UTM; a UTM->WGS84->UTM round-trip drifts ~0.6 nm
    # (~10 ULPs > the documented 4-ULP snap bound), so discontinuous min/max/tie-median on zone 0
    # legitimately see the neighboring cell while count/sum/mean agree to <1e-9 and zones 1: match all stats.
    np.testing.assert_allclose(moved[1:], expected[1:], rtol=1e-5)
    cont_indices = [i for i, c in enumerate(moved_df.columns) if any(c.endswith(s) for s in ("_count", "_sum", "_mean"))]
    # Indices inside digits() exclude leading name/code columns.
    meta_cols = sum(1 for c in moved_df.columns if c in ("name", "code", "geometry"))
    cont_d = [i - meta_cols for i in cont_indices]
    np.testing.assert_allclose(moved[:, cont_d], expected[:, cont_d], rtol=1e-5)
    # The same CRS by another name is no difference.
    by_text = frame.set_crs("+proj=utm +zone=31 +datum=WGS84 +units=m +no_defs", allow_override=True)
    assert np.array_equal(digits(zonal_stats(by_text, raster, STATS)), expected)
    with pytest.raises(ValueError, match="the zones are in EPSG:32631, and not in EPSG:4326"):
        zonal_stats(frame, raster, crs=4326)
    plain = list(frame.geometry)
    assert np.array_equal(digits(zonal_stats(plain, raster, STATS)), expected)
    with pytest.raises(ValueError, match="pass `reproject`"):
        zonal_stats(plain, raster, STATS, crs=4326)

    # A CRS without a code, which only pyproj may know.
    sinusoidal = "+proj=sinu +lon_0=0 +x_0=0 +y_0=0 +R=6371007.181 +units=m +no_defs"
    left, _, _, top = frame.to_crs(sinusoidal).total_bounds
    other = write(tmp_path / "sinusoidal.tif", values, sinusoidal, transform=Affine(10, 0, left - 20, 0, -10, top + 20))
    for form in (frame.to_crs(sinusoidal), frame):
        options = {"reproject": True} if form is frame else {}
        assert zonal_stats(form, other, "count", bands=3, **options)["count"].min() > 0


def test_a_raster_without_a_crs_takes_that_of_the_zones(folder, tmp_path, values):
    raster = write(tmp_path / "plain.tif", values, crs=None)
    expected = digits(zonal_stats(zones(), folder / "dem.tif", STATS))
    with pytest.warns(UserWarning, match="does not say its CRS.*EPSG:32631") as caught:
        found = zonal_stats(zones(), raster, STATS)
    assert caught[0].filename == __file__
    assert np.array_equal(digits(found), expected, equal_nan=True)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        assert np.array_equal(digits(zonal_stats(list(zones().geometry), raster, STATS)), expected, equal_nan=True)
        found = zonal_stats(list(zones().geometry), values, STATS, transform=TRANSFORM, nodata=NODATA)
        assert np.array_equal(digits(found), expected, equal_nan=True)
        assert np.array_equal(digits(zonal_stats(zones(), raster, STATS, raster_crs=32631)), expected, equal_nan=True)
        degrees = zones().set_geometry(zones().segmentize(5)).to_crs(4326).iloc[:6]
        found = zonal_stats(degrees, values, STATS, transform=TRANSFORM, nodata=NODATA, raster_crs=32631, reproject=True)
        found_d = digits(found)
        np.testing.assert_allclose(found_d[1:], expected[1:6], rtol=1e-5)
        meta_cols = sum(1 for c in found.columns if c in ("name", "code", "geometry"))
        cont_d = [i - meta_cols for i, c in enumerate(found.columns) if any(c.endswith(s) for s in ("_count", "_sum", "_mean"))]
        np.testing.assert_allclose(found_d[:, cont_d], expected[:6, cont_d], rtol=1e-5)
    with pytest.raises(ValueError, match="the raster is in EPSG:32631, and not in EPSG:4326"):
        zonal_stats(zones(), folder / "dem.tif", raster_crs="EPSG:4326")


def test_values_can_be_missing_and_weighted(folder, values):
    frame, raster = zones().iloc[:2], folder / "dem.tif"
    third = zonal_stats(frame, raster, "count majority", bands=3)
    common = third["majority"][1]
    without = zonal_stats(frame, raster, "count", bands=[3], nodata=common)
    changed = values.copy()
    changed[2][changed[2] == np.float32(common)] = NODATA
    expected = zonal_stats(frame, changed, "count", bands=3, transform=TRANSFORM, nodata=[NODATA, np.nan])
    pd.testing.assert_frame_equal(without, expected)
    assert (without["count"] < third["count"]).all()

    result = zonal_stats(frame, raster, ["mean", "weighted_mean", "weights"], bands=1, weights=3)
    square = (slice(4, 9), slice(3, 8))
    used = (values[0][square] != NODATA) & (values[2][square] != NODATA)
    weights = values[2][square][used].astype("f8")
    np.testing.assert_allclose(result["weighted_mean"][0], np.average(values[0][square][used].astype("f8"), weights=weights))
    np.testing.assert_allclose(result["weights"][0], weights.sum())


def test_weights_can_be_too_large_or_nothing():
    """A class is never left out because its weights cannot be added up."""
    classes, zone = np.array([[1.0, 1, 2, 2, 3]]), shapely.box(0, 0, 5, 1)

    def weigh(weights, *stats):
        options = {"bands": 1, "weights": 2, "transform": Affine(1, 0, 0, 0, -1, 1), "output": "records"}
        return zonal_stats([zone], np.stack([classes, [weights]]), list(stats), **options)[0]

    for stat in ("weights", "weighted_mean", "weighted_majority", "weighted_frac"):
        with pytest.raises(EngineError, match="too large"):
            weigh([1, 1, 1.5e308, 1.5e308, 1], stat)
    # These are computed with fractions of any size.
    assert weigh([1.5e308] * 5, "weighted_var", "weighted_median") == {"weighted_var": 0.56, "weighted_median": 2}
    # Pixels without a weight above 0 do not count.
    found = weigh([4, np.nan, 0, -5, 2], "weights", "weighted_sum", "weighted_mean", "weighted_majority",
                  "weighted_minority", "weighted_frac")
    assert found == {"weights": 6, "weighted_sum": 10, "weighted_mean": 10 / 6, "weighted_majority": 1,
                     "weighted_minority": 3, "weighted_frac_1": 4 / 6, "weighted_frac_3": 2 / 6}


def test_types_that_the_engine_does_not_have(folder):
    frame = zones().iloc[:2]
    whole = np.arange(WIDTH * HEIGHT).reshape(HEIGHT, WIDTH)
    options = {"stats": "sum max", "transform": TRANSFORM}
    expected = zonal_stats(frame, whole.astype("f8"), **options)
    for kind in ("i8", "u8", "i4", ">i4", "f4"):
        pd.testing.assert_frame_equal(zonal_stats(frame, whole.astype(kind), **options), expected)
    with_holes = zonal_stats(frame, np.where(whole % 7 == 0, np.nan, whole), **options)
    for kind, fill in (("i8", np.iinfo("i8").min), ("u8", np.iinfo("u8").max), ("i8", 1 << 40), ("i8", 703)):
        filled = np.where(whole % 7 == 0, np.array(fill, dtype=kind), whole.astype(kind))
        filled[whole == 703] = fill
        given = zonal_stats(frame, filled, nodata=[fill, 0.5, np.nan, -1e300], **options)
        expected_with_holes = zonal_stats(frame, np.where((whole % 7 == 0) | (whole == 703), np.nan, whole), **options)
        pd.testing.assert_frame_equal(given, expected_with_holes)
    assert with_holes["sum"][1] < expected["sum"][1]
    with pytest.raises(ValueError, match="beyond"):
        zonal_stats(frame, whole + (1 << 60), **options)
    pd.testing.assert_frame_equal(
        zonal_stats(frame, whole % 3 == 0, "mean", transform=TRANSFORM),
        zonal_stats(frame, (whole % 3 == 0).astype("f2"), "mean", transform=TRANSFORM),
    )
    many = np.broadcast_to(whole.astype("f4"), (100, HEIGHT, WIDTH))
    result = zonal_stats(frame, many, "max", transform=TRANSFORM)
    assert result.shape == (2, 100) and (result["band_100_max"] == expected["max"]).all()


def test_invalid_zones(folder):
    crossed = shapely.Polygon([(500_010, 5_999_900), (500_110, 5_999_800), (500_110, 5_999_900), (500_010, 5_999_800)])
    frame = gpd.GeoSeries([zones().geometry[0], crossed, None], crs=CRS)
    raster = folder / "dem.tif"
    with pytest.raises(EngineError, match="1 zone is not valid; zone 1: an outline crosses itself"):
        zonal_stats(frame, raster)
    with pytest.warns(UserWarning, match="1 zone is not valid and has no values; zone 1"):
        found = zonal_stats(frame, raster, "count", bands=1, invalid="null")["count"]
    assert found[0] > 0 and np.isnan(found[1]) and found[2] == 0
    found = zonal_stats(frame, np.ones((HEIGHT, WIDTH)), "count", transform=TRANSFORM, invalid="repair")["count"]
    np.testing.assert_allclose(found, [25, 50, 0])


def test_mistakes_are_explained(folder):
    raster = folder / "dem.tif"
    for call, error, message in [
        (lambda: zonal_stats(raster, zones()), TypeError, "zones come first"),
        (lambda: zonal_stats(zones(), raster, "maen"), EngineError, 'unknown statistic "maen"'),
        (lambda: zonal_stats(zones(), raster, bands=4), EngineError, "no band 4; the raster has 3 bands"),
        (lambda: zonal_stats(zones(), raster, bands=0), EngineError, "no band 0"),
        (lambda: zonal_stats(zones(), folder / "none.tif"), EngineError, r"cannot open .*none\.tif"),
        (lambda: zonal_stats(zones(), np.zeros((3, 3))), TypeError, "needs a transform"),
        (lambda: zonal_stats([3], raster), TypeError, "a zone cannot be a int"),
        (lambda: zonal_stats([shapely.Point(1, 1)], raster), EngineError, "a Point has no area"),
        (lambda: zonal_stats(zones(), xr.Dataset({"a": ("x", [1])})), TypeError, "choose one of its variables: a"),
    ]:
        with pytest.raises(error, match=message):
            call()
    with pytest.warns(UserWarning, match="no zone touches the raster"):
        zonal_stats(zones().iloc[7:], raster)


def test_ctrl_c_stops_a_query(ctrl_c, serve, tmp_path, values):
    """The raster comes from a server that is so slow that the query would take minutes."""
    write(tmp_path / "slow.tif", np.tile(values[:1], (1, 20, 20)), compress=None)
    pixels_asked_for = threading.Event()

    def slowly(first):
        if first > 1 << 16:
            pixels_asked_for.set()
            time.sleep(0.5)

    def interrupt():
        pixels_asked_for.wait(20)
        time.sleep(0.2)
        _thread.interrupt_main()

    raster = {
        "location": f"{serve(tmp_path, slowly)}/slow.tif",
        "http": {"allow_http": True, "max_range_bytes": 16384, "max_concurrency": 1},
    }
    west, north = 500_000, 6_000_000
    zone = shapely.Point(west + 6000, north - 5000).buffer(4000)
    threading.Thread(target=interrupt, daemon=True).start()
    started = time.monotonic()
    with pytest.raises(KeyboardInterrupt):
        zonal_stats([zone], raster, "median")
    assert pixels_asked_for.is_set() and time.monotonic() - started < 15


def test_the_call_is_documented():
    assert "zonal_stats" in skarve.__all__ and "zones" in zonal_stats.__doc__
