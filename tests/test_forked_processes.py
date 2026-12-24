"""Skarve in a process that was forked from one that had used it. Python's `multiprocessing` forks on Linux."""

import multiprocessing
import sys
import warnings
from pathlib import Path

import numpy as np
import pytest
import rasterio
import zarr
from rasterio.transform import from_origin
from scipy.io import netcdf_file

from skarve import Skarve, zonal_stats

pytestmark = pytest.mark.skipif(sys.platform != "linux", reason="on macOS, a forked process may not do much")
SIZE = 1024
VALUES = np.random.default_rng(1).normal(100, 20, (SIZE, SIZE)).astype("float32")
HAS_GDAL = Skarve().call({"op": "backends"})["gdal"]


def in_forks(work, count=6):
    """What the function returns in several processes that are forked from this one."""
    context = multiprocessing.get_context("fork")
    answers = context.Queue()

    def run(number):
        try:
            answers.put((number, work(number)))
        except BaseException as error:
            answers.put((number, repr(error)))

    processes = [context.Process(target=run, args=(number,)) for number in range(count)]
    try:
        with warnings.catch_warnings(action="ignore", category=DeprecationWarning):
            for process in processes:
                process.start()
        # One that waits for a thread of this process would wait forever.
        return [answer for _, answer in sorted(answers.get(timeout=60) for _ in processes)]
    finally:
        for process in processes:
            process.kill()
            process.join()


def box(west, south, east, north):
    return {"type": "Polygon", "coordinates": [[[west, south], [east, south], [east, north], [west, north], [west, south]]]}


@pytest.fixture
def tiff(tmp_path):
    grid = {"crs": "EPSG:32631", "transform": from_origin(500_000, 6_000_000, 10, 10)}
    with rasterio.open(
        tmp_path / "a.tif", "w", driver="GTiff", width=SIZE, height=SIZE, count=1, dtype="float32", tiled=True,
        blockxsize=64, blockysize=64, compress="deflate", **grid,
    ) as file:
        file.write(VALUES, 1)
    return tmp_path / "a.tif"


def test_the_first_process_has_used_threads_and_other_crss(tiff):
    zones = [box(3 + i / 50, 54.1, 3.01 + i / 50, 54.14) for i in range(8)]

    def work(_=None):
        options = {"crs": "EPSG:4326", "reproject": True, "threads": 4}
        return zonal_stats(zones, tiff, ["mean", "median", "area"], output="records", **options)

    expected = work()
    for _ in range(3):
        assert in_forks(work) == [expected] * 6
    # A forked process can fork again.
    assert in_forks(lambda _: in_forks(work, 2), 2) == [[expected] * 2] * 2
    assert work() == expected


def spec_of(kind, tiff):
    """How to open a raster with the same pixels."""
    if kind == "tiff":
        return {"location": str(tiff)}
    if kind == "skv":
        with Skarve() as engine:
            engine.compile_source(tiff.with_suffix(".skv"), source=engine.infuse(tiff).id)
        return {"location": str(tiff.with_suffix(".skv")), "format": "skv"}
    if kind == "zarr":
        folder = tiff.with_suffix(".zarr")
        array = zarr.create_array(folder, shape=VALUES.shape, chunks=(64, 64), dtype="f4", zarr_format=2)
        array[:] = VALUES
        array.attrs["transform"] = [10, 0, 500_000, 0, -10, 6_000_000]
        return {"location": str(folder), "format": "zarr", "crs": "EPSG:32631"}
    path = tiff.with_suffix(".nc")
    with netcdf_file(path, "w") as file:
        for name, size, first, step in (("y", SIZE, 5_999_995, -10), ("x", SIZE, 500_005, 10)):
            file.createDimension(name, size)
            along = file.createVariable(name, "d", (name,))
            along[:], along.units, along.standard_name = first + step * np.arange(size), "m", f"projection_{name}_coordinate"
        file.createVariable("v", "f", ("y", "x"))[:] = VALUES
    return {"location": str(path), "format": "netcdf", "variable": "v", "crs": "EPSG:32631"}


@pytest.mark.parametrize("is_remote", [False, True])
@pytest.mark.parametrize("kind", ["tiff", "skv", "zarr", "netcdf"])
def test_a_raster_that_was_open_before(kind, is_remote, tiff, serve):
    """Each process reads other pixels at the same time, and none moves the position in the file of another."""
    if kind == "netcdf" and (is_remote or not HAS_GDAL):
        pytest.skip("only a local file, and only with GDAL")
    spec = spec_of(kind, tiff)
    if is_remote:
        path = Path(spec["location"])
        spec |= {"location": f"{serve(path.parent)}/{path.name}", "http": {"allow_http": True}}
    engine = Skarve()

    def work(number):
        found = []
        for i in range(12):
            left, top = 80 * number + 5 * i, 70 * i
            zone = box(500_000 + 10 * left, 6_000_000 - 10 * top - 1500, 500_000 + 10 * left + 1500, 6_000_000 - 10 * top)
            found.append(source.carve(zone, metrics=["mean", "median"])["bands"][0])
        return [(band["coverage_weighted_mean"], band["median"]) for band in found]

    def pixels(number):
        for i in range(12):
            part = VALUES[70 * i:70 * i + 150, 80 * number + 5 * i:80 * number + 5 * i + 150].astype("f8")
            yield part.mean(), np.sort(part, axis=None)[(part.size - 1) // 2]

    with engine.infuse(spec) as source:
        for answers in ([work(0)], in_forks(work), [work(0)]):
            for number, answer in enumerate(answers):
                assert isinstance(answer, list), answer
                np.testing.assert_allclose(answer, list(pixels(number)), rtol=1e-12)
