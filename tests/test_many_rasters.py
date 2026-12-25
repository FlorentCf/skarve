"""Several rasters in one call: mosaics of files, stacks, and weights whose pixels have another size.

The expected values are computed from boxes, whose share of a pixel is easy to tell."""

import csv
import json
import warnings

import geopandas as gpd
from geopandas.testing import assert_geodataframe_equal
import numpy as np
import pandas as pd
import pytest
import rasterio
from rasterio.transform import from_origin
import shapely

from skarve import EngineError, RequestError, Skarve, mosaic, zonal_stats
from skarve.engine import Engine

CRS = "EPSG:32631"
LEFT, TOP, EDGE = 500_000, 6_000_000, 10
SIDE, NODATA = 64, -99


@pytest.fixture(autouse=True)
def no_warnings():
    with warnings.catch_warnings():
        warnings.simplefilter("error", UserWarning)
        yield


def write(path, values, edge=EDGE, column=0, row=0, crs=CRS, nodata=NODATA, **options):
    """Write a raster whose first pixel lies at a column and row of pixels with this edge."""
    values = np.atleast_3d(values.T).T
    transform = from_origin(LEFT + column * edge, TOP - row * edge, edge, edge)
    path.parent.mkdir(exist_ok=True)
    with rasterio.open(path, "w", driver="GTiff", count=len(values), height=values.shape[1], width=values.shape[2],
                       dtype=values.dtype, transform=transform, crs=crs, nodata=nodata, **options) as file:
        file.write(values)
    return path


@pytest.fixture(scope="module")
def pixels():
    random = np.random.default_rng(5)
    values = random.integers(0, 200, (SIDE, SIDE)).astype("int16")
    values[random.random(values.shape) < 0.1] = NODATA
    return values


@pytest.fixture(scope="module")
def zones():
    random = np.random.default_rng(6)
    corners = random.uniform(-20, SIDE * EDGE + 20, (40, 2, 2))
    low, high = corners.min(axis=1) + [LEFT, TOP - SIDE * EDGE], corners.max(axis=1) + [LEFT, TOP - SIDE * EDGE]
    boxes = shapely.box(low[:, 0], low[:, 1], high[:, 0], high[:, 1])
    return gpd.GeoDataFrame({"name": [f"zone {i}" for i in range(40)]}, geometry=boxes, crs=CRS)


def covered(zone, edge, shape, column=0, row=0):
    """The share of each pixel that lies in a box."""
    west, south, east, north = zone.bounds
    x = LEFT + (column + np.arange(shape[1])) * edge
    y = TOP - (row + np.arange(shape[0])) * edge
    width = np.clip(np.minimum(x + edge, east) - np.maximum(x, west), 0, None)
    height = np.clip(np.minimum(y, north) - np.maximum(y - edge, south), 0, None)
    return np.outer(height, width) / edge**2


def expected_mean(zones, values, edge=EDGE):
    means = []
    for zone in zones.geometry:
        shares = covered(zone, edge, values.shape) * (values != NODATA)
        means.append((shares * values).sum() / shares.sum() if shares.any() else np.nan)
    return np.array(means)


def cut(folder, values, size, **options):
    """Files with parts of a raster."""
    parts = [(row, column) for row in range(0, SIDE, size) for column in range(0, SIDE, size)]
    return [
        write(folder / f"part_{row}_{column}.tif", values[row : row + size, column : column + size],
              row=row, column=column, **options)
        for row, column in parts
    ]


def test_files_side_by_side_are_one_raster(pixels, zones, tmp_path):
    stats = ["count", "sum", "mean", "std", "median", "p90", "majority", "variety", "min_center_x"]
    whole = zonal_stats(zones, write(tmp_path / "whole.tif", pixels), stats)
    np.testing.assert_allclose(whole["mean"], expected_mean(zones, pixels), rtol=1e-12)
    for size, options in (16, {}), (16, {"compress": "deflate", "predictor": 2}), (24, {"compress": "zstd"}):
        parts = cut(tmp_path / f"parts{size}", pixels, size, **options)
        for raster in (
            mosaic(parts),
            mosaic(reversed(parts)),
            {"locations": [str(part) for part in parts]},
            tmp_path / f"parts{size}" / "*.tif",
            str(tmp_path / "**" / "part_*_*.tif"),
            mosaic(tmp_path / f"parts{size}" / "part_?*.tif"),
        ):
            pd.testing.assert_frame_equal(zonal_stats(zones, raster, stats), whole)
    # One zone at a time gives the same, and a raster that is open already does, too.
    with Skarve() as sk:
        source = sk.infuse(mosaic(parts))
        assert (source.metadata["metadata"]["grid"]["width"], source.metadata["metadata"]["grid"]["height"]) == (64, 64)
        pd.testing.assert_frame_equal(zonal_stats(zones, source, stats), whole)
        first = json.loads(shapely.to_geojson(zones.geometry[0]))
        carved = source.carve(first, metrics=["sum", "mean"], crs=CRS)
        assert carved["bands"][0]["coverage_weighted_mean"] == pytest.approx(whole["mean"][0], rel=1e-14)


def test_files_of_a_mosaic_can_overlap_and_differ(pixels, zones, tmp_path):
    other = np.where(pixels == NODATA, NODATA, 7).astype("float32")
    other[:, 40:] = np.random.default_rng(1).uniform(0, 1, (SIDE, 24))
    first = write(tmp_path / "first.tif", pixels[:40, :50], nodata=NODATA, tiled=True, blockxsize=16, blockysize=16)
    # Other types, marks for missing values and blocks. This one also lies under the first.
    marked = np.where(other[10:, 5:] == NODATA, -1e30, other[10:, 5:]).astype("float32")
    second = write(tmp_path / "second.tif", marked, row=10, column=5, nodata=-1e30, blockysize=3)
    expected = np.full((SIDE, SIDE), NODATA, dtype="float64")
    expected[10:, 5:] = other[10:, 5:]
    expected[:40, :50] = np.where(pixels[:40, :50] == NODATA, expected[:40, :50], pixels[:40, :50])
    found = zonal_stats(zones, mosaic([first, second]), ["mean", "count"])
    np.testing.assert_allclose(found["mean"], expected_mean(zones, expected), rtol=1e-12)
    # The other one first is another raster.
    expected[10:, 5:] = np.where(other[10:, 5:] == NODATA, expected[10:, 5:], other[10:, 5:])
    found = zonal_stats(zones, mosaic([second, first]), "mean")
    np.testing.assert_allclose(found["mean"], expected_mean(zones, expected), rtol=1e-12)


def test_a_mosaic_can_have_thousands_of_files(pixels, zones, tmp_path):
    cut(tmp_path / "parts", pixels, 1)
    found = zonal_stats(zones, tmp_path / "parts" / "*.tif", "mean")
    np.testing.assert_allclose(found["mean"], expected_mean(zones, pixels), rtol=1e-12)


def test_a_mosaic_says_which_file_is_wrong(pixels, zones, tmp_path):
    first = write(tmp_path / "first.tif", pixels)
    for name, options, text in [
        ("shifted", {"column": 0.25}, "shifted.tif"),
        ("larger", {"edge": 20}, "larger.tif"),
        ("elsewhere", {"crs": "EPSG:32632"}, "elsewhere.tif"),
    ]:
        other = write(tmp_path / f"{name}.tif", pixels, **options)
        with pytest.raises(EngineError, match=text):
            zonal_stats(zones, mosaic([first, other]))
    with pytest.raises(EngineError, match=r"none\*\.tif"):
        zonal_stats(zones, tmp_path / "none*.tif")
    with pytest.raises(EngineError, match="gone.tif"):
        zonal_stats(zones, mosaic([first, tmp_path / "gone.tif"]))


def test_weights_can_have_larger_or_smaller_pixels(pixels, zones, tmp_path):
    raster = write(tmp_path / "values.tif", pixels)
    random = np.random.default_rng(8)
    stats = ["weighted_mean", "weights", "weighted_sum"]
    for edge in 2, 5, 10, 40, 320:
        side = SIDE * EDGE // edge
        heavy = random.uniform(0, 3, (side, side)).astype("float32")
        heavy[random.random(heavy.shape) < 0.1] = NODATA
        weights = write(tmp_path / f"weights{edge}.tif", heavy, edge=edge)
        # On pixels that are as small as the smaller ones.
        small = min(edge, EDGE)
        fine_values = pixels.repeat(EDGE // small, axis=0).repeat(EDGE // small, axis=1)
        fine_weights = heavy.repeat(edge // small, axis=0).repeat(edge // small, axis=1).astype("float64")
        has_both = (fine_values != NODATA) & (fine_weights > 0)
        expected = []
        for zone in zones.geometry:
            shares = covered(zone, small, fine_values.shape) * has_both * fine_weights
            # A larger pixel has its weight once, however many smaller pixels lie in it.
            total = shares.sum() * small**2 / edge**2
            mean = (shares * fine_values).sum() / shares.sum() if shares.any() else np.nan
            expected.append((mean, total, mean * total))
        found = zonal_stats(zones, raster, stats, weights=weights)
        for i, name in enumerate(stats):
            values = np.array(expected)[:, i]
            has_value = ~np.isnan(np.array(expected)[:, 0])
            np.testing.assert_allclose(found[name][has_value], values[has_value], rtol=1e-6, err_msg=f"{name} {edge}")


def test_weights_must_fit_to_the_raster(pixels, zones, tmp_path):
    raster = write(tmp_path / "values.tif", pixels)
    for name, options in ("odd", {"edge": 10.37}), ("shifted", {"column": 0.0123}):
        weights = write(tmp_path / f"{name}.tif", pixels, **options)
        with pytest.raises(RequestError, match="rasters are not resampled"):
            zonal_stats(zones, raster, "weighted_mean", weights=weights)
    weights = write(tmp_path / "far.tif", pixels, crs="EPSG:32632")
    with pytest.raises(RequestError, match="the weights raster is in EPSG:32632, but the raster is in EPSG:32631"):
        zonal_stats(zones, raster, "weighted_mean", weights=weights)
    weights = write(tmp_path / "two.tif", np.stack([pixels, pixels]))
    with pytest.raises(RequestError, match="2 bands"):
        zonal_stats(zones, raster, "weighted_mean", weights=weights)


def test_the_caller_hears_what_may_be_wrong(pixels, zones, tmp_path):
    raster = write(tmp_path / "values.tif", pixels)
    beside = write(tmp_path / "beside.tif", pixels, column=1000)
    lost = write(tmp_path / "lost.tif", pixels, crs=None)
    for text, raster, options in [
        ("no statistic uses the weights", raster, {"weights": "area"}),
        ("the weights raster does not touch the raster", raster, {"weights": beside, "stats": "weighted_mean"}),
        ("no zone touches the raster", beside, {}),
        ("the raster does not say its CRS. It is taken to be that of the zones, EPSG:32631", lost, {}),
        ("some rasters do not say their CRS: lost", [raster, lost], {}),
        ("the weights raster does not say its CRS", raster, {"weights": lost, "stats": "weighted_mean"}),
    ]:
        with pytest.warns(UserWarning) as heard:
            zonal_stats(zones, raster, **options)
        assert [text in str(warning.message) for warning in heard] == [True], text


def test_columns_are_named_after_the_rasters(pixels, zones, tmp_path):
    first = write(tmp_path / "a" / "x.tif", pixels)
    second = write(tmp_path / "b" / "x.tif", np.stack([pixels, pixels]))

    def names(raster, **options):
        return list(zonal_stats(zones, raster, "mean", **options))

    assert names([first]) == ["x_mean"]
    assert names([first, second]) == ["x_mean", "x_2_band_1_mean", "x_2_band_2_mean"]
    assert names([first, second], bands=1) == ["x_mean", "x_2_mean"]
    assert names({"one": first, "two": second}, bands={"two": 2}) == ["one_mean", "two_mean"]
    assert names({"all": [first, first]}, bands=1) == ["all_mean"]
    assert names([mosaic([first]), pixels], transform=from_origin(LEFT, TOP, EDGE, EDGE)) == ["x_mean", "raster_2_mean"]
    assert names({"name": first}, include="name") == ["name", "name_mean"]
    with pytest.raises(RequestError, match="other"):
        names({"one": first}, bands={"other": 1})


def test_results_can_be_written_to_files(pixels, zones, tmp_path):
    raster = write(tmp_path / "values.tif", pixels)
    zones = zones.assign(
        name=[None, 'a "b", c', "é\nü", *zones["name"][3:]],
        number=range(40),
        time=pd.Timestamp("2024-02-29T01:02:03Z"),
        geometry=[*zones.geometry[:-1], shapely.box(0, 0, 1, 1)],
    )
    expected = zonal_stats(zones, raster, "count mean", include=True, output="geopandas")

    def wrote(name, include=True):
        path = tmp_path / name
        assert zonal_stats(zones, raster, "count mean", include=include, output=path) == path
        return path

    text = wrote("result.csv").read_bytes().decode()
    assert "\r" not in text
    rows = list(csv.reader(text.splitlines(keepends=True)))
    assert rows[0] == ["name", "number", "time", "count", "mean"]
    assert rows[1][:3] == ["", "0", "2024-02-29T01:02:03+00:00"]
    assert rows[2][0] == 'a "b", c' and rows[3][0] == "é\nü"
    assert rows[-1][3:] == ["0.0", ""]
    means = [float(row[4] or "nan") for row in rows[1:]]
    np.testing.assert_array_equal(means, expected["mean"])

    records = json.loads(wrote("result.json").read_text(encoding="utf-8"))
    assert records == [json.loads(line) for line in wrote("result.jsonl").read_text(encoding="utf-8").splitlines()]
    assert records == [json.loads(line) for line in wrote("result.ndjson").read_text(encoding="utf-8").splitlines()]
    assert records[0]["name"] is None and records[-1]["mean"] is None
    assert [record["name"] for record in records[1:]] == zones["name"][1:].tolist()

    plain = expected.drop(columns=["time"])
    for name in "result.geojson", "result.gpkg", "result.fgb":
        found = gpd.read_file(wrote(name)).sort_values("number", ignore_index=True)
        assert found.crs == zones.crs
        assert_geodataframe_equal(found.drop(columns=["time"]), plain, check_dtype=False, check_less_precise=True,
                                              normalize=True, check_like=True)
    with open(wrote("result.geoparquet"), "rb") as file:
        assert_geodataframe_equal(gpd.read_parquet(file), expected, check_dtype=False)
    for name in "result.parquet", "result.pq":
        with open(wrote(name), "rb") as file:
            found = pd.read_parquet(file)
        np.testing.assert_array_equal(found["mean"], expected["mean"])
    found = gpd.read_file(wrote("result.shp", include=["number"]))
    np.testing.assert_allclose(found["mean"], expected["mean"])

    # Without zones there is still a header.
    zonal_stats(zones[:0], raster, "mean", include="name", output=tmp_path / "none.csv")
    assert (tmp_path / "none.csv").read_text() == "name,mean\n"
    with pytest.raises(ValueError, match="unknown output 'result.xlsx'"):
        zonal_stats(zones, raster, output="result.xlsx")
    with pytest.raises(FileNotFoundError, match="there is no folder"):
        zonal_stats(zones, raster, output=tmp_path / "none" / "result.csv")


def test_wrong_requests_are_value_errors(pixels, zones, tmp_path):
    raster = write(tmp_path / "values.tif", pixels)
    for options in {"stats": "meen"}, {"bands": 2}, {"weights": 2}, {"invalid": "maybe"}, {"weights": "aera"}:
        with pytest.raises(ValueError) as error:
            zonal_stats(zones, raster, **options)
        assert isinstance(error.value, RequestError) and isinstance(error.value, EngineError)


def test_nothing_stays_open_after_an_interrupted_call(pixels, zones, tmp_path, monkeypatch):
    rasters = [write(tmp_path / f"{name}.tif", pixels) for name in "abc"]
    opened, call = [], Engine.call

    def interrupted(self, request):
        answer = call(self, request)
        if request["op"] == "open_rasters":
            opened.extend(raster["id"] for raster in request["rasters"] if "spec" in raster)
            raise KeyboardInterrupt
        return answer

    with Skarve() as sk:
        source = sk.infuse(rasters[0])
        with monkeypatch.context() as patch:
            patch.setattr(Engine, "call", interrupted)
            with pytest.raises(KeyboardInterrupt):
                zonal_stats(zones, [source, *rasters[1:]])
        assert len(opened) == 2
        for id in opened:
            with pytest.raises(EngineError, match="unknown"):
                sk.call({"op": "source_info", "source": id})
        # The caller's own raster still is.
        assert len(zonal_stats(zones, source)) == 40
