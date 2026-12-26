"""Which partial results `merge_partials` combines, and how it reports what is missing."""
import copy
import json
import shutil

import numpy as np
import pytest
import rasterio
from rasterio.transform import Affine

from skarve import EngineError, Skarve

CRS = "EPSG:32631"
LEFT, TOP, CELL = 500_000.0, 6_000_000.0, 10.0
WIDTH, HEIGHT = 200, 120
VALUES = np.random.default_rng(5).normal(100, 20, (HEIGHT, WIDTH)).astype("float32")
METRICS = ["sum", "mean", "min", "max", "count", "support", "median", "variance"]
HALVES = ([0, 0, 90, HEIGHT], [90, 0, WIDTH - 90, HEIGHT])


def transform(column=0, row=0):
    return (LEFT + CELL * column, CELL, 0.0, TOP - CELL * row, 0.0, -CELL)


def zone(*points):
    """A polygon from (column, row) positions."""
    ring = [[LEFT + CELL * x, TOP - CELL * y] for x, y in points]
    return {"type": "Polygon", "coordinates": [ring + ring[:1]]}


def box(x0, y0, x1, y1):
    return zone((x0, y0), (x1, y0), (x1, y1), (x0, y1))


ZONE = zone((10.3, 5.2), (180.7, 20.4), (150.1, 110.6), (30.8, 90.9))


def write_tif(path, values, column=0, row=0, unit=None):
    values = np.asarray(values, dtype="float32")
    with rasterio.open(
        path, "w", driver="GTiff", count=1, dtype="float32", crs=CRS, height=values.shape[0], width=values.shape[1],
        transform=Affine.from_gdal(*transform(column, row)), tiled=True, blockxsize=64, blockysize=64,
    ) as f:
        f.write(values, 1)
        if unit:
            f.units = (unit,)
    return str(path)


@pytest.fixture(scope="module")
def sk():
    with Skarve() as engine:
        yield engine


@pytest.fixture(scope="module")
def raster(sk):
    with sk.infuse_array(VALUES, transform(), CRS, copy=True) as source:
        yield source


def halves(source, geometry=ZONE, **options):
    return [source.carve_partial(geometry, metrics=METRICS, shard_window=w, **options) for w in HALVES]


def from_files(sk, paths, geometry=ZONE, ids=None, metrics=METRICS):
    ids = ids or [None] * len(paths)
    return [sk.carve_partial(geometry, spec=p, metrics=metrics, dataset_id=i) for p, i in zip(paths, ids)]


def assert_same(merged, whole, one_raster=True):
    """The last digit may differ for the variance, and for every sum if each part is a file."""
    merged, whole = merged["bands"][0], whole["bands"][0]
    for name, value in whole.items():
        if name == "variance" or (isinstance(value, float) and not one_raster):
            assert merged[name] == pytest.approx(value, rel=1e-15), name
        elif name != "moment_diagnostics":
            assert merged[name] == value, name


def test_all_shards_give_the_single_run_result(sk, raster):
    merged = sk.merge_partials(halves(raster)[::-1])
    assert_same(merged, raster.carve(ZONE, metrics=METRICS))
    assert merged["complete"] is True


# Shards that do not belong together


def test_shards_of_two_zones_are_refused(sk, raster):
    left, right = halves(raster)[0], halves(raster, box(95, 5, 190, 110))[1]
    with pytest.raises(EngineError, match="different zones"):
        sk.merge_partials([left, right])


def test_the_zone_may_arrive_in_another_format(sk, raster):
    shapely = pytest.importorskip("shapely")
    polygon = shapely.geometry.shape(box(20, 10, 160, 100))
    whole = {"type": "Polygon", "coordinates": [[[int(x), int(y)] for x, y in polygon.exterior.coords]]}
    several = {"type": "MultiPolygon", "coordinates": [shapely.geometry.mapping(polygon)["coordinates"]]}
    expected = raster.carve(whole, metrics=METRICS)
    for other in (polygon.wkb, polygon, several):
        merged = sk.merge_partials([halves(raster, whole)[0], halves(raster, other)[1]])
        assert_same(merged, expected)


def test_versions_of_a_raster_are_refused(sk, raster):
    with sk.infuse_array(VALUES * 1000, transform(), CRS, copy=True) as other:
        with pytest.raises(EngineError, match="different rasters that cover the same pixels"):
            sk.merge_partials([halves(raster)[0], halves(other)[1]])
    # also if the other raster only reaches into this one
    with sk.infuse_array(VALUES, transform(150), CRS, copy=True) as other:
        shard = other.carve_partial(ZONE, metrics=METRICS, shard_window=[50, 0, 50, HEIGHT])
        with pytest.raises(EngineError, match="different rasters that cover the same pixels"):
            sk.merge_partials(halves(raster) + [shard])


def test_copies_of_a_file_need_a_dataset_id(sk, tmp_path):
    first = write_tif(tmp_path / "worker1.tif", VALUES)
    second = str(shutil.copy(first, tmp_path / "worker2.tif"))

    def shards(*ids):
        return [
            sk.carve_partial(ZONE, spec=path, metrics=METRICS, shard_window=window, dataset_id=name)
            for path, window, name in zip((first, second), HALVES, ids)
        ]

    with pytest.raises(EngineError, match="same dataset_id"):
        sk.merge_partials(shards(None, None))
    merged = sk.merge_partials(shards("dem v3", "dem v3"))
    with sk.infuse(first) as source:
        assert_same(merged, source.carve(ZONE, metrics=METRICS))
    assert merged["complete"] is True
    for ids in (("dem v3", "dem v4"), ("dem v3", None), (None, "dem v3")):
        with pytest.raises(EngineError, match="different datasets"):
            sk.merge_partials(shards(*ids))
    # a zone that sticks out of the raster is complete once both copies were used
    outside = box(-20, 10, 150, 100)
    parts = [
        sk.carve_partial(outside, spec=path, metrics=["sum"], shard_window=window, dataset_id="dem v3")
        for path, window in zip((first, second), HALVES)
    ]
    assert sk.merge_partials(parts)["complete"] is True
    assert sk.merge_partials(parts[:1])["complete"] is False


@pytest.mark.parametrize("name", ["", "  ", "x" * 1025])
def test_unusable_dataset_ids_are_refused(raster, name):
    with pytest.raises(EngineError, match="dataset_id"):
        raster.carve_partial(ZONE, dataset_id=name)


def test_files_with_different_units_are_refused(sk, tmp_path):
    kelvin = write_tif(tmp_path / "a.tif", VALUES[:, :90], unit="K")
    celsius = write_tif(tmp_path / "b.tif", VALUES[:, 90:], column=90, unit="degC")
    unknown = write_tif(tmp_path / "c.tif", VALUES[:, 90:], column=90)
    with pytest.raises(EngineError, match="different units"):
        sk.merge_partials(from_files(sk, [kelvin, celsius]))
    assert sk.merge_partials(from_files(sk, [unknown, kelvin]))["bands"][0]["unit"] == "K"


def test_every_field_is_covered_by_the_checksum(sk, raster):
    metrics = ["sum", "median", "variance", "histogram"]
    good = raster.carve_partial(ZONE, metrics=metrics, histogram_edges=[0.0, 100.0, 200.0], dataset_id="dem")
    assert sk.merge_partials([good])["complete"] is True

    def changed(value):
        if isinstance(value, bool):
            return not value
        if isinstance(value, (int, float)):
            return value + 1
        if isinstance(value, str):
            return ("1" if value[:1] != "1" else "2") + value[1:]
        return "1" if value is None else None

    def paths(node, path=()):
        items = node.items() if isinstance(node, dict) else enumerate(node) if isinstance(node, list) else ()
        for key, value in items:
            yield (*path, key), value
            yield from paths(value, (*path, key))

    seen = 0
    for path, value in paths(good):
        if isinstance(value, (dict, list)) or path == ("schema",):
            continue
        bad = copy.deepcopy(good)
        node = bad
        for key in path[:-1]:
            node = node[key]
        node[path[-1]] = changed(value)
        with pytest.raises(EngineError, match="integrity checksum|invalid partial"):
            sk.merge_partials([bad])
        seen += 1
    assert seen > 50
    edited = copy.deepcopy(good)
    edited["options"]["histogram_edges"] = [0.0, 50.0, 200.0]
    with pytest.raises(EngineError, match="integrity checksum"):
        sk.merge_partials([edited])


def test_envelopes_survive_javascript_number_formatting(sk, raster):
    # JSON.stringify writes 1.0 as 1 and -0.0 as 0
    shard = raster.carve_partial(ZONE, metrics=["histogram", "quantiles"], histogram_edges=[-0.0, 100.0], quantiles=[1.0])

    def as_javascript(node):
        if isinstance(node, dict):
            return {key: as_javascript(value) for key, value in node.items()}
        if isinstance(node, list):
            return [as_javascript(value) for value in node]
        return int(node) if isinstance(node, float) and node.is_integer() else node

    sent = json.loads(json.dumps(as_javascript(shard)))
    assert sk.merge_partials([sent])["bands"] == sk.merge_partials([shard])["bands"]


def test_envelopes_of_the_first_format_are_named(sk, raster):
    old = dict(halves(raster)[0], schema="skarve_partial_carve_v1")
    with pytest.raises(EngineError, match="unsupported partial carve schema.*v1.*carve the shards again"):
        sk.merge_partials([old])
    with pytest.raises(EngineError, match="unsupported partial carve schema"):
        sk.merge_partials(["not an envelope"])


def test_overlapping_windows_are_refused(sk, raster):
    windows = [[0, 0, 100, 60], [100, 0, 100, 60], [0, 60, 200, 60]]
    shards = [raster.carve_partial(ZONE, metrics=["sum"], shard_window=w) for w in windows]
    assert sk.merge_partials(shards)["complete"] is True
    for extra in ([99, 59, 1, 1], [0, 0, 200, 120], [150, 119, 50, 1]):
        shard = raster.carve_partial(ZONE, metrics=["sum"], shard_window=extra)
        with pytest.raises(EngineError, match="overlapping"):
            sk.merge_partials([*shards, shard])


# What is missing


def test_a_missing_window_is_reported(sk, raster):
    for shard in halves(raster):
        merged = sk.merge_partials([shard])
        assert merged["complete"] is False
        assert merged["bands"][0]["outside_cell_equivalents"] > 1000
    # nothing is missing if the zone never reaches the other half
    assert sk.merge_partials(halves(raster, box(5, 5, 80, 90))[:1])["complete"] is True


def test_nodata_and_the_edge_of_a_raster_are_not_missing_shards(sk):
    values = VALUES.copy()
    values[:, 60:120] = -9999
    with sk.infuse_array(values, transform(), CRS, nodata=-9999, copy=True) as source:
        for geometry in (ZONE, box(-20, -10, 150, 60), box(-50, -50, -10, -10)):
            merged = sk.merge_partials(halves(source, geometry))
            assert merged["bands"][0]["status"] != "ok"
            assert merged["complete"] is True


def test_a_missing_file_cannot_be_told_from_the_edge_of_the_dataset(sk, tmp_path):
    paths = [
        write_tif(tmp_path / f"{column}-{row}.tif", VALUES[row : row + 60, column : column + 100], column, row)
        for row in (0, 60)
        for column in (0, 100)
    ]
    merged = sk.merge_partials(from_files(sk, paths)[::-1])
    with sk.infuse_array(VALUES, transform(), CRS, copy=True) as whole:
        assert_same(merged, whole.carve(ZONE, metrics=METRICS), one_raster=False)
    assert merged["complete"] is True

    lost = sk.merge_partials(from_files(sk, paths[:3]))
    assert lost["complete"] is None
    assert lost["bands"][0]["outside_cell_equivalents"] > 1000

    # a window of a known file is missing: that is certain
    window = sk.carve_partial(ZONE, spec=paths[3], metrics=METRICS, shard_window=[0, 0, 50, 60])
    assert sk.merge_partials([*from_files(sk, paths[:3]), window])["complete"] is False
