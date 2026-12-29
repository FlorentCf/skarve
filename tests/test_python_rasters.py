"""`zonal_stats` reads rasters that the engine cannot open itself through Python, block by block."""

import _thread
import sys
import threading
import time
import warnings

import dask.array
import geopandas as gpd
import numpy as np
import pytest
import rasterio
from rasterio.enums import ColorInterp, Resampling
import rasterio.shutil
from rasterio.transform import Affine
from rasterio.vrt import WarpedVRT
import shapely
import xarray as xr
from xarray.backends import BackendArray
from xarray.core import indexing

from skarve import Engine, EngineError, reader, zonal_stats

WIDTH, HEIGHT = 330, 270
CRS = "EPSG:32631"
TRANSFORM = Affine(10, 0, 500_000, 0, -10, 6_000_000)
STATS = "count sum mean min max median majority"


def zone(x, y, radius):
    """A circle around a place in the raster. All numbers are in pixels."""
    return shapely.Point(500_000 + 10 * x, 6_000_000 - 10 * y).buffer(10 * radius)


# The last one is only for larger rasters.
ZONES = gpd.GeoSeries(
    [zone(40, 50, 30), zone(200, 140, 90.5), zone(330, 270, 60), zone(10.2, 7.9, 0.3), zone(700, 550, 520)], crs=CRS
)


@pytest.fixture(scope="module")
def values():
    return np.random.default_rng(8).integers(0, 90, (3, HEIGHT, WIDTH)).astype("int16")


def statistics(raster, **options):
    return zonal_stats(ZONES, raster, STATS, **options).to_numpy(float)


def of_array(values, **options):
    return statistics(values, transform=TRANSFORM, **options)


def write(path, driver, values, **options):
    count, height, width = values.shape
    with rasterio.open(path, "w", driver=driver, width=width, height=height, count=count, dtype=values.dtype,
                       crs=CRS, transform=TRANSFORM, **options) as dataset:
        dataset.write(values)
    return path


def data_array(values, **attributes):
    height, width = values.shape[-2:]
    coordinates = {
        "x": ("x", 500_005 + 10.0 * np.arange(width), {"axis": "X"}),
        "y": ("y", 5_999_995 - 10.0 * np.arange(height), {"axis": "Y"}),
    }
    dimensions = ("time", "y", "x")[-len(values.shape):]
    if isinstance(values, Slow):
        values = indexing.LazilyIndexedArray(values)
    return xr.DataArray(xr.Variable(dimensions, values, {"crs": CRS, **attributes}), coords=coordinates)


class Slow(BackendArray):
    """Values that xarray reads when they are needed. Remembers what was read, and in which thread."""

    def __init__(self, values, before=lambda count: None):
        self.values, self.shape, self.dtype = values, values.shape, values.dtype
        self.before, self.blocks, self.threads = before, [], set()

    def __getitem__(self, key):
        return indexing.explicit_indexing_adapter(key, self.shape, indexing.IndexingSupport.BASIC, self.read)

    def read(self, key):
        self.blocks.append(tuple((part.start, part.stop) for part in key[-2:]))
        self.threads.add(threading.get_ident())
        self.before(len(self.blocks))
        return self.values[key]

    def data_array(self, block=(50, 60), **attributes):
        array = data_array(self, **attributes)
        array.encoding["preferred_chunks"] = dict(zip(("y", "x"), block))
        return array


def test_files_of_other_formats(tmp_path, values):
    expected = of_array(values)
    write(tmp_path / "plain.tif", "GTiff", values)
    rasterio.shutil.copy(tmp_path / "plain.tif", tmp_path / "copy.vrt", driver="VRT")
    files = [
        tmp_path / "copy.vrt",
        write(tmp_path / "imagine.img", "HFA", values),
        write(tmp_path / "envi.dat", "ENVI", values),
        write(tmp_path / "lerc.tif", "GTiff", values, compress="lerc", tiled=True, blockxsize=64, blockysize=128),
        write(tmp_path / "sentinel.jp2", "JP2OpenJPEG", values, QUALITY=100, REVERSIBLE="YES", BLOCKXSIZE=128,
              BLOCKYSIZE=128),
    ]
    for path in files:
        for threads in (1, 4):
            assert np.array_equal(statistics(path, threads=threads), expected), path
        assert np.array_equal(statistics({"location": str(path), "crs": CRS}), expected), path
        with rasterio.open(path) as dataset:
            assert np.array_equal(statistics(dataset), expected), path
            assert np.array_equal(statistics(dataset, bands=[3, 1])[:, :7], expected[:, 14:]), path
            # Of this one, there can be no second handle.
            with WarpedVRT(dataset, crs=CRS, resampling=Resampling.nearest) as warped:
                assert np.array_equal(statistics(warped), expected), path
    with rasterio.MemoryFile(files[3].read_bytes()) as memory, memory.open() as dataset:
        assert np.array_equal(statistics(dataset), expected)
    assert np.array_equal(statistics(f"GTIFF_DIR:1:{tmp_path / 'plain.tif'}"), expected)


@pytest.mark.parametrize(("rounds", "delay"), [(500, 0), (50, 0.002)])
def test_a_query_ends_however_its_threads_take_turns(rounds, delay):
    """A thread that helps to read can start at any time, also when the last block has just been read."""

    class Server(reader.Server):
        def _finish(self):
            # The caller begins the next query as soon as it hears of the result of this one.
            time.sleep(2 * delay)
            super()._finish()

    class Raster:
        has_helpers, is_shared, delay, fetch = True, False, None, None

        def register(self, engine):
            pass

        def open_again(self):
            return self, lambda places: [()]

        def close(self):
            pass

    class Request:
        place = None

        def __init__(self):
            self.reader, self.is_done = raster, threading.Event()

        def fill(self):
            self.is_done.set()
            time.sleep(delay)

        def fail(self, why):
            self.is_done.set()

    raster, finished = Raster(), []

    def queries():
        for round in range(rounds):
            server = Server(threads=4)
            server.register(raster, None)

            def work():
                threads = [threading.Thread(target=server.ask, args=[Request()]) for _ in range(round % 4)]
                for thread in threads:
                    thread.start()
                server.ask(Request())
                for thread in threads:
                    thread.join()
                return round

            # The second one finds what the first one has left.
            finished.append([server.run(None, work), server.run(None, work)])

    interval = sys.getswitchinterval()
    sys.setswitchinterval(1e-6)
    try:
        thread = threading.Thread(target=queries, daemon=True)
        thread.start()
        thread.join(60)
    finally:
        sys.setswitchinterval(interval)
    assert finished == [[round, round] for round in range(rounds)]


def test_compressions_that_only_rasterio_has(tmp_path, values, monkeypatch):
    """GDAL from Homebrew, for example, is built without LERC."""
    expected = of_array(values)
    path = write(tmp_path / "plain.tif", "GTiff", values)

    call, failed = Engine.call, []

    def fail(engine, request, **options):
        if request["op"] != "open_rasters":
            return call(engine, request, **options)
        failed.append(request["rasters"][0]["spec"]["location"])
        error = ("cannot open supported GeoTIFF source: GDAL method 'GDALOpenEx' returned a NULL pointer. "
                 "Error msg: 'plain.tif: Cannot open TIFF file due to missing codec LERC.'")
        return {"rasters": [{"name": "plain", "error": error}], "weights": None, "warnings": []}

    monkeypatch.setattr(Engine, "call", fail)
    assert np.array_equal(statistics(path), expected)
    assert failed == [str(path)]


@pytest.mark.parametrize("kind", ["uint8", "int8", "uint16", "int16", "uint32", "int32", "float32", "float64"])
def test_types(tmp_path, values, kind):
    values = values.astype(kind)
    if kind.startswith("float"):
        values /= 7
    write(tmp_path / "plain.tif", "GTiff", values)
    rasterio.shutil.copy(tmp_path / "plain.tif", tmp_path / "copy.vrt", driver="VRT")
    expected = statistics(tmp_path / "plain.tif")
    np.testing.assert_allclose(statistics(tmp_path / "copy.vrt"), expected, rtol=1e-13)
    np.testing.assert_allclose(of_array(values), expected, rtol=1e-13)
    np.testing.assert_allclose(statistics(Slow(values).data_array()), expected, rtol=1e-13)


def test_masks_scales_and_missing_values(tmp_path, values):
    path = tmp_path / "raster.img"
    write(path, "HFA", values, nodata=3)
    expected = of_array(values, nodata=3)
    assert np.array_equal(statistics(path), expected)
    assert np.array_equal(statistics(path, nodata=[4, 5]), of_array(values, nodata=[3, 4, 5]))
    assert expected[1, 0] < of_array(values)[1, 0]

    rasterio.shutil.copy(path, tmp_path / "scaled.vrt", driver="VRT")
    with rasterio.open(tmp_path / "scaled.vrt", "r+") as dataset:
        dataset.scales, dataset.offsets = (0.5, 1, 2), (0, 1, -3)
    found = statistics(tmp_path / "scaled.vrt")
    np.testing.assert_allclose(found[:, 2::7], expected[:, 2::7] * [0.5, 1, 2] + [0, 1, -3], rtol=1e-12)

    is_there = np.random.default_rng(1).random((HEIGHT, WIDTH)) < 0.7
    masked = np.ma.masked_array(values, np.broadcast_to(~is_there, values.shape))
    with rasterio.Env(GDAL_TIFF_INTERNAL_MASK=True):
        write(tmp_path / "masked.tif", "GTiff", values, compress="lerc")
        with rasterio.open(tmp_path / "masked.tif", "r+") as dataset:
            dataset.write_mask(is_there)
    assert np.array_equal(statistics(tmp_path / "masked.tif"), of_array(masked))
    # A band that says how opaque the others are.
    with_alpha = np.concatenate([values, is_there[None] * 255]).astype("uint8")
    write(tmp_path / "alpha.tif", "GTiff", with_alpha, compress="lerc")
    with rasterio.open(tmp_path / "alpha.tif", "r+") as dataset:
        dataset.colorinterp = [ColorInterp.red, ColorInterp.green, ColorInterp.blue, ColorInterp.alpha]
    assert np.array_equal(statistics(tmp_path / "alpha.tif", bands=[1, 2, 3]), of_array(masked))


def test_arrays_that_are_read_later(values):
    expected = of_array(values, nodata=7)
    for block in [(50, 60), (270, 330), (1, 330), (7, 1), (400, 400)]:
        slow = Slow(values)
        assert np.array_equal(statistics(slow.data_array(block, _FillValue=7)), expected), block
        # Only the thread that asks for the statistics reads, because xarray may not know others.
        assert slow.threads == {threading.get_ident()}
    slow = Slow(values.astype("int64"))
    assert np.array_equal(statistics(slow.data_array(_FillValue=7)), expected)
    assert np.array_equal(statistics(Slow(values).data_array(_FillValue=7).isel(time=1)), expected[:, 7:14])
    for chunks in [(1, 50, 60), (3, 270, 330), (2, (100, 170), (1, 300, 29))]:
        array = data_array(dask.array.from_array(values, chunks=chunks), _FillValue=7)
        assert np.array_equal(statistics(array), expected), chunks
        assert np.array_equal(statistics(array.transpose("x", "time", "y")), expected), chunks
    masked = dask.array.ma.masked_equal(dask.array.from_array(values, chunks=(1, 50, 60)), 7)
    assert np.array_equal(statistics(data_array(masked)), expected)


def test_only_the_blocks_under_the_zones_are_read(values):
    slow = Slow(np.tile(values, (1, 4, 4)))
    places = [zone(520, 610, 3), zone(700, 700, 5)]
    result = zonal_stats(places, slow.data_array(block=(600, 500)), "count", bands=2, output="numpy")
    np.testing.assert_allclose(result["count"], [np.pi * 9, np.pi * 25], rtol=0.01)
    assert sorted(slow.blocks) == [((600, 1080), (500, 1000))]


def test_errors_while_reading_are_raised_as_they_are(tmp_path, values):
    def fail(count):
        if count == 3:
            raise OSError("the disk is on fire")

    for threads in (1, 4):
        slow = Slow(values, before=fail)
        with pytest.raises(OSError, match="the disk is on fire") as caught:
            statistics(slow.data_array(), threads=threads)
        assert not isinstance(caught.value, EngineError)
        assert len(slow.blocks) == 3

    def broken(block):
        raise RuntimeError("no such day")

    computed = dask.array.from_array(values, chunks=(1, 50, 60)).map_blocks(broken, dtype="int16", meta=values[:0])
    with pytest.raises(RuntimeError, match="no such day"):
        statistics(data_array(computed))
    with pytest.raises(ValueError, match="beyond"):
        statistics(Slow(values.astype("int64") + (1 << 60)).data_array())
    with pytest.raises(TypeError, match="a raster cannot have values of type complex64"):
        of_array(values.astype("complex64"))
    write(tmp_path / "part.tif", "GTiff", values)
    rasterio.shutil.copy(tmp_path / "part.tif", tmp_path / "whole.vrt", driver="VRT")
    (tmp_path / "part.tif").unlink()
    with pytest.raises(rasterio.errors.RasterioIOError):
        statistics(tmp_path / "whole.vrt")


def test_ctrl_c_while_python_reads(ctrl_c, values):
    is_reading = threading.Event()

    def wait(count):
        is_reading.set()
        time.sleep(0.05)

    def interrupt():
        is_reading.wait(20)
        time.sleep(0.12)
        _thread.interrupt_main()

    slow = Slow(np.tile(values, (40, 1, 1)), before=wait)
    threading.Thread(target=interrupt, daemon=True).start()
    with pytest.raises(KeyboardInterrupt):
        statistics(slow.data_array())
    count = len(slow.blocks)
    assert 0 < count < 20
    time.sleep(0.2)
    assert len(slow.blocks) == count
    # Nothing is left of it.
    assert np.array_equal(statistics(Slow(values).data_array()), of_array(values))


def test_other_threads_help_to_read(tmp_path, values, monkeypatch):
    # Large enough for several blocks.
    values = np.tile(values, (1, 4, 4))
    path = write(tmp_path / "raster.img", "HFA", values)
    expected = of_array(values)
    opened, open_file = [], rasterio.open
    before = threading.enumerate()

    def notice(*args, **options):
        opened.append(threading.get_ident())
        return open_file(*args, **options)

    answer = reader.Server.answer

    def answer_slowly(self, requests, fetch):
        # Meanwhile the threads of the engine ask for more.
        time.sleep(0.02)
        answer(self, requests, fetch)

    monkeypatch.setattr(reader.Server, "answer", answer_slowly)
    monkeypatch.setattr(rasterio, "open", notice)
    with open_file(path) as dataset:
        assert np.array_equal(statistics(dataset, threads=4), expected)
        assert 1 <= len(set(opened) - {threading.get_ident()}) <= 3
        opened.clear()
        assert np.array_equal(statistics(dataset, threads=1), expected)
        assert not opened
        # If they cannot, it works without them.
        monkeypatch.setattr(rasterio, "open", lambda *args, **options: open_file(tmp_path / "none.img"))
        assert np.array_equal(statistics(dataset, threads=4), expected)
    for thread in set(threading.enumerate()) - set(before):
        thread.join(10)
        assert not thread.is_alive(), thread


def test_rasters_that_nothing_can_read(tmp_path, monkeypatch):
    text = tmp_path / "notes.txt"
    text.write_text("no raster")
    with pytest.raises(EngineError, match="the raster is not a TIFF file, and rasterio cannot read it either"):
        statistics(text)
    with pytest.raises(EngineError, match="cannot open .*missing.tif"):
        statistics(tmp_path / "missing.tif")
    two = xr.Dataset({name: data_array(np.ones((HEIGHT, WIDTH), "f4")) for name in ("rain", "snow")})
    two = two.assign(more=("other", np.zeros(4)))
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        two.to_netcdf(tmp_path / "two.nc", engine="scipy", format="NETCDF3_64BIT")
        with pytest.raises(EngineError, match="can hold several rasters; choose one of them: .*:rain, .*:snow"):
            statistics(tmp_path / "two.nc")
        one = statistics(f"netcdf:{tmp_path / 'two.nc'}:snow", crs=CRS)
    assert np.array_equal(one, of_array(np.ones((HEIGHT, WIDTH), "f4")))
    monkeypatch.setitem(sys.modules, "rasterio", None)
    with pytest.raises(EngineError, match="not a TIFF file. More kinds of rasters can be used if rasterio is installed"):
        statistics(text)


@pytest.fixture(scope="module")
def rioxarray():
    import rioxarray

    yield rioxarray
    # The other tests are about arrays that do not have what it adds.
    del xr.DataArray.rio, xr.Dataset.rio


@pytest.mark.filterwarnings("ignore::UserWarning:rioxarray", "ignore::FutureWarning", "ignore::PendingDeprecationWarning")
def test_files_that_rioxarray_opened(tmp_path, values, monkeypatch, rioxarray):
    path = write(tmp_path / "raster.tif", "GTiff", values, nodata=7, tiled=True, blockxsize=64, blockysize=64)
    with rasterio.open(path, "r+") as dataset:
        dataset.scales, dataset.offsets = (0.5, 1, 2), (0, 3, 1)
    through_array, register, borrow = [], reader.Reader.register, Engine._register_borrowed_array

    def notice_reader(self, engine):
        through_array.append("reader")
        return register(self, engine)

    def notice_borrow(self, *args, **kwargs):
        source = borrow(self, *args, **kwargs)
        if source is not None:
            through_array.append("borrowed")
        return source

    monkeypatch.setattr(reader.Reader, "register", notice_reader)
    monkeypatch.setattr(Engine, "_register_borrowed_array", notice_borrow)

    def open_file(**options):
        return rioxarray.open_rasterio(path, **options)

    def check(array, is_read_directly):
        through_array.clear()
        result = statistics(array)
        assert len(through_array) == (0 if is_read_directly else 1)
        # xarray computes with Float32 here.
        np.testing.assert_allclose(result, statistics(array.load()), rtol=1e-6)
        assert len(through_array) == (1 if is_read_directly else 2)

    np.testing.assert_array_equal(statistics(open_file()), statistics(path))
    for options in ({}, {"masked": True}, {"mask_and_scale": True}, {"lock": False}):
        check(open_file(**options), True)
    check(open_file().sel(band=2), True)
    check(open_file()[::-1], True)
    check(open_file().sel(band=[1, 3]), True)

    # Whatever is different from the file has to come from the array.
    check(open_file()[:, 10:200, 20:], False)
    check(open_file()[:, ::-1], False)
    check(open_file().assign_coords(x=open_file().x + 100), False)
    check(open_file().rio.write_nodata(8), False)
    check(open_file().rio.set_nodata(8), False)
    check(open_file(chunks=100), False)
    check(open_file() + 1, False)
    scaled = open_file()
    scaled.attrs["scales"] = (3.0, 1.0, 2.0)
    check(scaled, False)
    with pytest.raises(ValueError, match="EPSG:32632"):
        statistics(open_file().rio.set_crs("EPSG:32632"))
    with rioxarray.open_rasterio(path).rio.reproject(CRS, resolution=20) as coarse:
        check(coarse, False)

    # Files that need rasterio are read by several threads instead of one.
    lerc = write(tmp_path / "lerc.tif", "GTiff", values, compress="lerc", tiled=True, blockxsize=64, blockysize=64)
    np.testing.assert_allclose(statistics(rioxarray.open_rasterio(lerc)), of_array(values), rtol=1e-13)


def test_data_array_edge_cases():
    import rioxarray  # noqa: F401
    import xarray as xr
    from skarve import data_arrays

    # _crs_of must not clobber set_crs() and must tolerate non-PROJ CRS strings like "LOCAL".
    gm = xr.DataArray(
        np.ones((2, 2), dtype="float32"),
        dims=("y", "x"),
        coords={"y": [10.0, 0.0], "x": [0.0, 10.0]},
    ).assign_coords(
        crs=xr.Variable((), 0, {
            "grid_mapping_name": "lambert_azimuthal_equal_area",
            "longitude_of_projection_origin": 10.0,
            "latitude_of_projection_origin": 52.0,
        })
    )
    gm.attrs["grid_mapping"] = "crs"
    assert isinstance(data_arrays._crs_of(gm), dict)
    overridden = gm.rio.set_crs("EPSG:3035")
    assert "3035" in data_arrays._crs_of(overridden)
    assert overridden.rio.crs is not None and overridden.rio.crs.to_epsg() == 3035

    local = xr.DataArray(
        np.ones((2, 2), dtype="float32"),
        dims=("y", "x"),
        coords={"y": [10.0, 0.0], "x": [0.0, 10.0]},
        attrs={"crs": "LOCAL", "nodata": None},
    )
    assert data_arrays._crs_of(local) == "LOCAL"
    assert data_arrays._nodata_of(local) is None

    str_fill = local.copy()
    str_fill.attrs["_FillValue"] = "-9999"
    assert data_arrays._nodata_of(str_fill) == -9999.0

    # 0-based band coordinates must not wrap around with negative indexing.
    zero_bands = xr.DataArray(
        np.ones((2, 2, 2), dtype="float32"),
        dims=("band", "y", "x"),
        coords={"band": [0, 1], "y": [10.0, 0.0], "x": [0.0, 10.0]},
        attrs={"scales": (2.0, 5.0), "offsets": (1.0, 3.0)},
    )
    assert data_arrays._scales_of(zero_bands, 2) == ([2.0, 5.0], [1.0, 3.0])

    # Non-standard dim order ("x", "row") must not duplicate axis "x".
    weird_dims = xr.DataArray(
        np.arange(6, dtype="float32").reshape(2, 3),
        dims=("x", "row"),
        coords={"x": [0.0, 10.0], "row": [20.0, 10.0, 0.0]},
        attrs={"crs": "EPSG:32631"},
    )
    info = data_arrays.in_memory(weird_dims, lambda crs, _units=None: (crs, [1.0, 1.0]))
    assert info["array"].shape == (3, 2)

    # NaN coordinates must fail evenly-spaced validation.
    nan_coords = xr.DataArray(
        np.ones((3, 3), dtype="float32"),
        dims=("y", "x"),
        coords={"y": [20.0, np.nan, 0.0], "x": [0.0, 10.0, 20.0]},
        attrs={"crs": "EPSG:32631"},
    )
    with pytest.raises(ValueError, match="not evenly spaced"):
        data_arrays.in_memory(nan_coords, lambda crs, _units=None: (crs, [1.0, 1.0]))


def test_borrowed_array_and_data_array_fast_path_parity(values, monkeypatch):
    """Direct zero-copy borrowed NumPy/DataArray paths must match CallerSource bit-for-bit."""
    from skarve import prepare_zones

    f32 = values.astype("float32") / 7.0
    f32[0, 45:55, 35:45] = np.nan
    f32[1, 130:145, 190:210] = np.inf
    f32[2, 10:20, 10:20] = -9999.0
    da = data_array(f32, _FillValue=-9999.0, scales=(0.5, 1.0, 2.0), offsets=(1.0, -2.0, 0.25))
    weights = np.abs(f32[0]) + 1.0

    # Verify fast path actually engages (no Reader.register for eligible arrays/DataArrays).
    readers_used, orig_reg = [], reader.Reader.register
    monkeypatch.setattr(reader.Reader, "register", lambda self, eng: (readers_used.append(1), orig_reg(self, eng))[1])

    res_arr_1 = of_array(f32, nodata=-9999.0, threads=1)
    res_arr_4 = of_array(f32, nodata=-9999.0, threads=4)
    res_da_1 = statistics(da, nodata=[0.0], threads=1)
    res_da_4 = statistics(da, nodata=[0.0], threads=4)
    res_w_fast = zonal_stats(ZONES, f32[0], "weighted_sum weighted_mean", transform=TRANSFORM,
                             weights=weights, nodata=-9999.0, threads=4).to_numpy(float)
    assert readers_used == []

    # Compare bit-for-bit against forced Reader fallback.
    monkeypatch.setattr(Engine, "_register_borrowed_array", lambda *a, **kw: None)
    ref_arr = of_array(f32, nodata=-9999.0, threads=1)
    ref_da = statistics(da, nodata=[0.0], threads=1)
    ref_w = zonal_stats(ZONES, f32[0], "weighted_sum weighted_mean", transform=TRANSFORM,
                        weights=weights, nodata=-9999.0, threads=1).to_numpy(float)
    assert len(readers_used) >= 3

    np.testing.assert_array_equal(res_arr_1, ref_arr)
    np.testing.assert_array_equal(res_arr_4, ref_arr)
    np.testing.assert_array_equal(res_da_1, ref_da)
    np.testing.assert_array_equal(res_da_4, ref_da)
    np.testing.assert_array_equal(res_w_fast, ref_w)

    # Restore borrowed path and test sliced views, Fortran order, big-endian, negative stride, and ZonalPlan.
    monkeypatch.undo()
    sub = f32[:, 10:250, 15:315]
    sub_t = TRANSFORM @ Affine.translation(15, 10)
    np.testing.assert_array_equal(
        statistics(sub, transform=sub_t, nodata=-9999.0, threads=4),
        statistics(np.ascontiguousarray(sub), transform=sub_t, nodata=-9999.0, threads=1),
    )
    np.testing.assert_array_equal(
        of_array(np.asfortranarray(f32), nodata=-9999.0, threads=2),
        ref_arr,
    )
    np.testing.assert_array_equal(
        of_array(f32.astype(">f4"), nodata=-9999.0, threads=2),
        ref_arr,
    )
    with prepare_zones(ZONES, f32, transform=TRANSFORM) as plan:
        np.testing.assert_array_equal(
            plan.zonal_stats(f32, STATS, transform=TRANSFORM, nodata=-9999.0, threads=4).to_numpy(float),
            ref_arr,
        )
        np.testing.assert_array_equal(
            plan.zonal_stats(da, STATS, nodata=[0.0], threads=4).to_numpy(float),
            ref_da,
        )
    # Fallback edge cases: MaskedArray, bool/float16/int64, CRS-less array, and records output.
    masked = np.ma.masked_where(f32[0] == -9999.0, f32[0])
    np.testing.assert_array_equal(
        zonal_stats(ZONES, masked, "sum mean min max", transform=TRANSFORM, threads=2).to_numpy(float),
        zonal_stats(ZONES, f32[0], "sum mean min max", transform=TRANSFORM, nodata=-9999.0, threads=1).to_numpy(float),
    )
    for dt in (np.bool_, np.float16, np.int64):
        casted = (values[0] % 7).astype(dt)
        got = zonal_stats(ZONES, casted, "sum count", transform=TRANSFORM, threads=2).to_numpy(float)
        expected = zonal_stats(ZONES, casted.astype(np.float64), "sum count", transform=TRANSFORM, threads=1).to_numpy(float)
        np.testing.assert_array_equal(got, expected)
    plain_zones = [geom.__geo_interface__ for geom in ZONES.geometry]
    recs = zonal_stats(plain_zones, f32[0], "sum mean min max count", transform=TRANSFORM,
                       nodata=-9999.0, output="records", threads=2)
    assert len(recs) == len(plain_zones)
    assert set(recs[0].keys()) == {"sum", "mean", "min", "max", "count"}
