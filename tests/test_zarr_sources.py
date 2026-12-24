"""Zarr stores written by xarray, zarr-python and GDAL, read as their own libraries read them."""

import os
import time

import numpy as np
import pytest
import rasterio
from rasterio.transform import Affine

from skarve import EngineError, Skarve, zonal_stats

xr = pytest.importorskip("xarray")
zarr = pytest.importorskip("zarr")
numcodecs = pytest.importorskip("numcodecs")

CRS = "EPSG:32631"
LEFT, TOP, STEP = 500_000, 6_000_000, 10


def zone(columns, rows):
    (x0, x1), (y1, y0) = (LEFT + STEP * c for c in columns), (TOP - STEP * r for r in rows)
    ring = [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]
    return {"type": "Polygon", "coordinates": [ring]}


def dataset(values):
    """A georeferenced dataset with the variables that rioxarray adds."""
    rows, columns = values.shape
    coords = {
        "y": TOP - STEP * (np.arange(rows) + 0.5),
        "x": LEFT + STEP * (np.arange(columns) + 0.5),
    }
    crs = {"crs_wkt": CRS, "GeoTransform": f"{LEFT} {STEP} 0 {TOP} 0 -{STEP}"}
    band = xr.DataArray(values, dims=("y", "x"), coords=coords, attrs={"grid_mapping": "spatial_ref"})
    return xr.Dataset({"v": band, "spatial_ref": ((), 0, crs)})


def measure(store, columns=(0, 40), rows=(0, 40), **options):
    with Skarve() as sk, sk.infuse({"location": str(store), "format": "zarr", **options}) as source:
        band = source.carve(zone(columns, rows), metrics=["mean", "count"])["bands"][0]
        return band.get("coverage_weighted_mean"), band["valid_cell_count"], source.metadata["metadata"]


def with_gap(nodata, dtype):
    values = np.full((100, 100), 7, dtype)
    values[:20, :20] = nodata
    return values


@pytest.mark.parametrize("version", [2, 3])
@pytest.mark.parametrize(
    "dtype, gap, fill",
    [
        ("i2", -9999, -9999),
        ("i2", 0, 0),
        ("i2", 0, None),
        ("f4", -9999, -9999.0),
        ("f4", -9999.9, -9999.9),
        ("f8", 0, 0.0),
        ("f4", np.nan, np.nan),
        ("f4", np.nan, None),
        ("f4", 0, None),
    ],
)
def test_xarray_nodata(tmp_path, version, dtype, gap, fill):
    data = dataset(with_gap(gap, dtype))
    if fill is not None:
        data["v"].encoding["_FillValue"] = np.dtype(dtype).type(fill)
    data.to_zarr(tmp_path / "s.zarr", zarr_format=version)
    expected = xr.open_zarr(tmp_path / "s.zarr")["v"].values[:40, :40]
    mean, count, _ = measure(tmp_path / "s.zarr", variable="v")
    assert (mean, count) == (np.nanmean(expected), np.isfinite(expected).sum())


@pytest.mark.parametrize("version", ["ZARR_V2", "ZARR_V3"])
@pytest.mark.parametrize(
    "dtype, gap, nodata",
    [("i2", -9999, -9999), ("i2", 0, 0), ("i2", 0, None), ("f4", -9999.9, -9999.9)],
)
def test_gdal_nodata(tmp_path, version, dtype, gap, nodata):
    with rasterio.Env() as env:
        if "Zarr" not in env.drivers():
            pytest.skip("this GDAL has no Zarr driver")
    path = tmp_path / "g.zarr"
    values = with_gap(gap, dtype)
    profile = dict(driver="Zarr", FORMAT=version, height=100, width=100, count=1, dtype=values.dtype)
    transform = Affine(STEP, 0, LEFT, 0, -STEP, TOP)
    with rasterio.open(path, "w", **profile, nodata=nodata, crs=CRS, transform=transform) as out:
        out.write(values, 1)
    with rasterio.open(path) as written:
        expected = written.read(1, masked=True)[:40, :40]
        value = written.nodata
    mean, count, metadata = measure(path)
    assert (mean, count) == (expected.mean(), expected.count())
    assert metadata["bands"][0]["nodata"] == value
    assert metadata["grid"]["transform"] == list(transform.to_gdal())


@pytest.mark.parametrize("version", [2, 3])
def test_transform_left_behind_by_xarray(tmp_path, version):
    data = dataset(np.arange(10_000, dtype="f4").reshape(100, 100))
    changed = {
        "sliced": data.isel(x=slice(30, 90), y=slice(20, 80)),
        "flipped": data.isel(y=slice(None, None, -1)),
        "coarsened": data[["v"]].coarsen(x=2, y=2).mean().assign(spatial_ref=data.spatial_ref),
    }
    for name, other in changed.items():
        path = tmp_path / name
        other.to_zarr(path, zarr_format=version)
        with pytest.raises(EngineError, match="does not match the coordinates"):
            measure(path, variable="v")

    # Without the outdated attribute, the coordinates place the raster.
    sliced = changed["sliced"]
    del sliced["spatial_ref"].attrs["GeoTransform"]
    sliced.to_zarr(tmp_path / "fixed", zarr_format=version)
    mean, count, metadata = measure(tmp_path / "fixed", (30, 40), (20, 25), variable="v")
    assert (mean, count) == (data["v"].values[20:25, 30:40].mean(), 50)
    assert metadata["grid"]["transform"] == [LEFT + 300, STEP, 0, TOP - 200, 0, -STEP]


def store(path, left=LEFT, cells=256, chunk=32, **options):
    attributes = {"GeoTransform": f"{left} {STEP} 0 {TOP} 0 -{STEP}", "crs": CRS}
    array = zarr.create_array(
        path,
        shape=(cells, cells),
        chunks=(chunk, chunk),
        dtype="f4",
        compressors=None,
        attributes=attributes,
        **options,
    )
    array[...] = 1
    return path


def overwrite(path, value=5):
    """Change a file without changing its name or length."""
    size = path.stat().st_size
    with open(path, "r+b") as file:
        file.write(np.full(size // 4, value, "f4").tobytes())
    os.utime(path, (time.time() + 10,) * 2)


@pytest.mark.parametrize("mosaic", [False, True], ids=["store", "mosaic"])
@pytest.mark.parametrize("kept_in", ["nothing", "index", "cache", "cleave_cache"])
def test_overwritten_chunk(tmp_path, kept_in, mosaic):
    spec = str(store(tmp_path / "a.zarr", zarr_format=2))
    if mosaic:
        other = store(tmp_path / "b.zarr", left=LEFT + 256 * STEP, zarr_format=2)
        spec = {"locations": [spec, str(other)], "format": "mosaic"}
    whole, options = zone((0, 256), (0, 256)), {}

    def total():
        if kept_in != "cleave_cache":
            result = sk.measure_source(whole, CRS, source="s", statistics=["sum"], **options)
            return result["bands"][0]["fractional_sum"]
        job = {
            "zones": [{"id": "z", "version": "1", "geometry": whole}],
            "slices": [{"id": "s", "source": "s"}],
            "crs": CRS,
            "options": {"statistics": ["sum"]},
        }
        rows = [row for page in sk.cleave(job) for row in page["rows"]]
        return rows[0]["bands"][0]["fractional_sum"]

    with Skarve() as sk:
        if "cache" in kept_in:
            sk.call({"op": "configure_file_cache", "bytes": 32 << 20})
        sk.infuse(spec, id="s")
        if kept_in == "index":
            sk.prepare_source(tmp_path / "index", source="s")
            options["index"] = str(tmp_path / "index")
        assert [total(), total()] == [65536, 65536]
        overwrite(tmp_path / "a.zarr" / "3.3")
        with pytest.raises(EngineError, match="changed since registration"):
            total()


def test_saved_index_of_a_large_array_does_not_outlive_its_chunks(tmp_path):
    path = store(tmp_path / "a.zarr", cells=480, chunk=8, zarr_format=2)  # 3,600 chunks
    whole = zone((0, 480), (0, 480))
    index = str(tmp_path / "index")
    query = dict(source="s", statistics=["sum"], index=index)
    with Skarve() as sk, sk.infuse(str(path), id="s"):
        sk.prepare_source(index, source="s")
    with Skarve() as sk, sk.infuse(str(path), id="s"):
        assert sk.measure_source(whole, CRS, **query)["bands"][0]["fractional_sum"] == 480 * 480
    overwrite(path / "20.20")
    with Skarve() as sk, sk.infuse(str(path), id="s"):
        with pytest.raises(EngineError, match="identity mismatch"):
            sk.measure_source(whole, CRS, **query)
        total = sk.measure_source(whole, CRS, source="s", statistics=["sum"])
        assert total["bands"][0]["fractional_sum"] == 480 * 480 + 4 * 64


def compressors(version):
    """Whatever zarr-python can compress chunks with."""
    names, shuffles = ("blosclz", "lz4", "lz4hc", "zlib", "zstd"), ("noshuffle", "shuffle", "bitshuffle")
    if version == 2:
        yield from (None, numcodecs.Zlib(1), numcodecs.GZip(1), numcodecs.Zstd(3))
        yield from (numcodecs.Blosc(name, 5, shuffle) for name in names for shuffle in range(3))
    else:
        yield from (None, zarr.codecs.GzipCodec(), zarr.codecs.ZstdCodec(), zarr.codecs.ZstdCodec(checksum=True))
        yield from (zarr.codecs.BloscCodec(cname=name, shuffle=shuffle) for name in names for shuffle in shuffles)


@pytest.mark.parametrize("version", [2, 3])
@pytest.mark.parametrize("dtype", ["u1", "i2", "f4", "f8"])
# Blosc writes chunks with less than 128 values in another way.
@pytest.mark.parametrize("size, chunk", [(30, 10), (300, 160)])
def test_compressors(tmp_path, version, dtype, size, chunk):
    rows, columns = np.indices((size, size))
    values = ((rows + 2 * columns) // 9 + np.random.default_rng(1).integers(0, 3, (size, size))).astype(dtype)
    place = {"proj:code": CRS, "proj:transform": [STEP, 0, LEFT, 0, -STEP, TOP]}
    third = size // 3
    zones = [zone((0, size), (0, size)), zone((third, size), (0, third))]
    expected = [[part.sum(), part.min(), part.max()] for part in (values, values[:third, third:])]
    for i, compressor in enumerate(compressors(version)):
        store = tmp_path / f"{i}.zarr"
        options = {"shape": values.shape, "chunks": (chunk, chunk), "dtype": dtype, "attributes": place}
        array = zarr.create_array(store, compressors=compressor, zarr_format=version, **options)
        array[:] = values
        table = zonal_stats(zones, store, ["sum", "min", "max"], crs=CRS, output="numpy")
        assert np.array_equal(np.stack([table[name] for name in ("sum", "min", "max")], 1), expected), compressor
