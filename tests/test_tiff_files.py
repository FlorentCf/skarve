"""TIFF files of any kind give the numbers that were written into them, without GDAL."""

import math
import sys
import warnings

import geopandas
import numpy as np
import pyproj
import pytest
import rasterio
from rasterio.transform import Affine
import shapely

from skarve import EngineError, Skarve, zonal_stats

CRS = "EPSG:32631"
TRANSFORM = Affine(10, 0, 500_000, 0, -20, 6_000_000)
KINDS = ["uint8", "int8", "uint16", "int16", "uint32", "int32", "int64", "uint64", "float16", "float32", "float64"]


def write(path, values, masked=None, scales=None, offsets=None, internal_mask=True, **options):
    options = {"crs": CRS, "transform": TRANSFORM, **options}
    with warnings.catch_warnings(), rasterio.Env(GDAL_TIFF_INTERNAL_MASK=internal_mask):
        warnings.simplefilter("ignore")
        with rasterio.open(path, "w", driver="GTiff", width=values.shape[2], height=values.shape[1],
                           count=len(values), dtype=values.dtype, **options) as dataset:
            dataset.write(values)
            if masked is not None:
                dataset.write_mask(~masked)
            if scales is not None:
                dataset.scales, dataset.offsets = scales, offsets


def random_numbers(random, kind, bits, shape):
    if kind.kind == "f":
        numbers = random.normal(0, 100, shape).astype(kind)
        numbers[random.random(shape) < 0.05] = random.choice([np.nan, np.inf, -np.inf])
        return numbers
    largest = min(2 ** (bits or 53) - 1, np.iinfo(kind).max)
    smallest = max(-(2**53), np.iinfo(kind).min)
    numbers = random.integers(smallest, largest, shape, dtype=kind, endpoint=True)
    if bits is None:
        # The smallest 64-bit integer and half of the largest one are powers of two.
        extremes = [np.iinfo(kind).min, np.iinfo(kind).max // 2 + 1]
        numbers[random.random(shape) < 0.05] = random.choice(np.array(extremes, dtype=kind))
    return numbers


def random_raster(random, path):
    """Write a raster. Returns its numbers, which are NaN where they are missing, and its options."""
    kind = np.dtype(random.choice(KINDS))
    shape = (random.choice([1, 1, 2, 3, 4, 5]), *random.integers(1, 90, 2))
    options = {"compress": random.choice(["none", "lzw", "deflate", "zstd", "packbits"])}
    bits = None
    if kind.name in ("uint8", "uint16") and random.random() < 0.4:
        bits = int(random.integers(1, 8) if kind.name == "uint8" else random.integers(9, 16))
        options["nbits"] = bits
    elif options["compress"] in ("lzw", "deflate", "zstd"):
        options["predictor"] = int(random.integers(1, 4 if kind.kind == "f" else 3))
    if random.random() < 0.5:
        options |= {"tiled": True, "blockxsize": 16 * random.integers(1, 7), "blockysize": 16 * random.integers(1, 7)}
    else:
        options["blockysize"] = random.integers(1, 40)
    options["interleave"] = random.choice(["band", "pixel"])
    options["ENDIANNESS"] = random.choice(["LITTLE", "BIG"])
    options["bigtiff"] = random.choice(["YES", "NO"])
    options["ALPHA"] = "NO"

    numbers = random_numbers(random, kind, bits, shape)
    missing = np.zeros(shape, dtype=bool)
    nodata = None
    if random.random() < 0.6:
        nodata = random.choice([numbers.flat[0], 1 if kind.kind == "u" else -9999 if kind.itemsize > 1 else -99])
        nodata = 7 if nodata != nodata or np.isinf(nodata) else nodata.item()
        numbers[random.random(shape) < 0.2] = nodata
        with np.errstate(over="ignore"):
            nodata = np.array(nodata).astype(kind).item()
    masked = random.random(shape[1:]) < 0.3 if random.random() < 0.3 else None
    scales = offsets = None
    if random.random() < 0.4:
        scales, offsets = random.choice([0.01, 1, -2.5], len(numbers)), random.choice([-273.15, 0, 4], len(numbers))
    if random.random() < 0.3:
        options["profile"] = random.choice(["GeoTIFF", "BASELINE"])
    options["internal_mask"] = bool(random.random() < 0.5)
    write(path, numbers, masked, scales, offsets, nodata=nodata, **options)

    sidecar = path.with_name(path.name + ".aux.xml")
    nodatas = [nodata] * len(numbers)
    if not sidecar.exists() and random.random() < 0.3:
        # Other numbers for missing values, scales and offsets, which replace those in the file.
        nodatas = [band.flat[-1].item() if np.isfinite(band.flat[-1]) else 5 for band in numbers]
        scales, offsets = [2] * len(numbers), [-1] * len(numbers)
        sidecar.write_text("<PAMDataset>" + "".join(
            f'<PAMRasterBand band="{i}"><Scale>2</Scale><Offset>-1</Offset><NoDataValue>{nodata!r}</NoDataValue>'
            "</PAMRasterBand>" for i, nodata in enumerate(nodatas, 1)) + "</PAMDataset>")
    for band, nodata in enumerate(nodatas):
        missing[band] = ~np.isfinite(numbers[band]) | (False if masked is None else masked)
        if nodata is not None:
            missing[band] |= numbers[band] == kind.type(nodata)
    values = numbers.astype("float64")
    if scales is not None:
        values = values * np.reshape(scales, (-1, 1, 1)) + np.reshape(offsets, (-1, 1, 1))
    values[missing] = np.nan
    return values, {"kind": kind.name, "shape": shape, "nodata": nodatas, "mask": masked is not None, **options}


@pytest.mark.parametrize("seed", range(10))
def test_a_file_gives_the_numbers_that_were_written(tmp_path, seed):
    for number in range(20):
        random = np.random.default_rng([seed, number])
        path = tmp_path / f"{number}.tif"
        expected, options = random_raster(random, path)
        what = f"raster {seed}, {number}: {options}"
        bands, height, width = expected.shape
        parts = [(slice(height), slice(width))]
        for _ in range(3):
            top, left = random.integers(0, height), random.integers(0, width)
            parts.append((slice(top, random.integers(top + 1, height + 1)), slice(left, random.integers(left + 1, width + 1))))
        zones = [shapely.box(*TRANSFORM @ (part[1].start or 0, part[0].stop), *TRANSFORM @ (part[1].stop, part[0].start or 0))
                 for part in parts]
        with Skarve() as engine, engine.infuse(str(path)) as source:
            assert source.inspect()["diagnostics"]["reader"] == "skarve_native_geotiff", what
            result = zonal_stats(zones, source, ["count", "sum", "min", "max", "median"], output="numpy")
        for band in range(bands):
            prefix = f"band_{band + 1}_" if bands > 1 else ""
            for i, part in enumerate(parts):
                present = expected[band][part]
                present = np.sort(present[~np.isnan(present)])
                found = [result[prefix + name][i] for name in ("count", "sum", "min", "max", "median")]
                assert found[0] == len(present), f"{what}, band {band + 1}, {part}"
                if len(present):
                    total = math.fsum(present)
                    wanted = [present[0], present[-1], present[(len(present) - 1) // 2]]
                    assert found[2:] == wanted, f"{what}, band {band + 1}, {part}"
                    assert found[1] == pytest.approx(total, rel=1e-12, abs=1e-9 * abs(present).max()), what


def test_files_next_to_a_raster_say_what_it_does_not(tmp_path):
    values = np.arange(12, dtype="float32").reshape(1, 3, 4)
    zone = [shapely.box(500_000, 5_999_960, 500_020, 6_000_000)]
    path = write(tmp_path / "plain.tif", values, transform=None) or tmp_path / "plain.tif"
    with pytest.raises(EngineError, match="does not say where its pixels are"):
        zonal_stats(zone, path)
    world_file = tmp_path / "plain.tfw"
    world_file.write_text("10\n0\n0\n-20\n500005\n5999990\n")
    with Skarve() as engine, engine.infuse(str(path)) as source:
        assert zonal_stats(zone, source, "sum")["sum"].item() == 0 + 1 + 4 + 5
        world_file.write_text("10\n0\n0\n-20\n500015.0\n5999990\n")
        with pytest.raises(EngineError, match="source changed since registration"):
            zonal_stats(zone, source, "sum")
    assert zonal_stats(zone, path, "sum")["sum"].item() == 0 + 4

    # The position in this file is preferred.
    (tmp_path / "plain.tif.aux.xml").write_text(
        "<PAMDataset><GeoTransform>499980, 10, 0, 6000000, 0, -20</GeoTransform>"
        '<PAMRasterBand band="1"><NoDataValue>7</NoDataValue><Scale>2</Scale></PAMRasterBand></PAMDataset>')
    result = zonal_stats(zone, path, ["sum", "pixels"])
    assert result["sum"].item() == 2 * (2 + 3 + 6) and result["pixels"].item() == 3


@pytest.mark.parametrize("crs", [
    "+proj=sinu +R=6371007.181 +units=m",  # products of MODIS and VIIRS
    "+proj=aea +lat_0=23 +lon_0=-96 +lat_1=29.5 +lat_2=45.5 +datum=NAD83 +units=m",  # land cover of the US
    "+proj=lcc +lat_0=38.5 +lon_0=-97.5 +lat_1=38.5 +lat_2=38.5 +R=6371229 +units=m",  # weather model of the US
    "+proj=stere +lat_0=90 +lat_ts=70 +lon_0=-45 +a=6378273 +b=6356889.449 +units=m",  # sea ice
    "+proj=cea +lat_ts=30 +datum=WGS84 +units=m",  # soil moisture
    "+proj=utm +zone=33 +ellps=bessel +units=us-ft",
    "+proj=moll +datum=WGS84 +units=m",  # GeoTIFF has no keys for this one
    "+proj=longlat +a=3396190 +b=3376200",  # Mars
], ids=lambda crs: crs.split()[0][6:])
def test_a_crs_without_an_epsg_code_is_understood(tmp_path, crs):
    values = np.arange(48, dtype="float32").reshape(1, 6, 8)
    on_earth = "3396190" not in crs
    corner = pyproj.Transformer.from_crs(4326, crs, always_xy=True).transform(-60, 72) if on_earth else (-60, 72)
    size = 1000 if on_earth else 0.01
    path = tmp_path / "raster.tif"
    write(path, values, crs=crs, transform=Affine(size, 0, corner[0], 0, -size, corner[1]))
    zone = shapely.box(corner[0] + 2 * size, corner[1] - 5 * size, corner[0] + 6 * size, corner[1] - size)
    zones = geopandas.GeoSeries([zone.segmentize(size / 10)], crs=crs)
    expected = values[0, 1:5, 2:6].sum()
    assert zonal_stats(zones, path, "sum")["sum"].item() == expected
    if on_earth:
        zones = zones.to_crs(4326)
        with pytest.raises(ValueError, match="the zones are in EPSG:4326, but the raster is in "):
            zonal_stats(zones, path)
        assert zonal_stats(zones, path, "sum", reproject=True)["sum"].item() == pytest.approx(expected, rel=1e-5)


def test_what_cannot_be_read_is_named(tmp_path, monkeypatch):
    zone = [shapely.box(500_000, 5_999_960, 500_020, 6_000_000)]
    other = tmp_path / "text.tif"
    other.write_text("This is no raster.")
    with pytest.raises(EngineError, match="the raster is not a TIFF file"):
        zonal_stats(zone, other, crs=CRS)
    jpeg, numbers = tmp_path / "jpeg.tif", tmp_path / "complex.tif"
    write(jpeg, np.full((1, 16, 16), 100, "uint8"), compress="jpeg")
    write(numbers, np.full((1, 16, 16), 100, "complex64"))
    # GDAL can read this, and so can rasterio if there is no GDAL.
    assert zonal_stats(zone, jpeg, "mean")["mean"].item() == pytest.approx(100, abs=2)
    with pytest.raises((EngineError, TypeError), match="complex"):
        zonal_stats(zone, numbers)
    with Skarve() as engine:
        has_gdal = engine.call({"op": "backends"})["gdal"]
    if not has_gdal:
        monkeypatch.setitem(sys.modules, "rasterio", None)
        for path, reason in [(jpeg, "compressed with JPEG"), (numbers, "complex numbers")]:
            with pytest.raises(EngineError, match=f"{reason}, which needs .* with GDAL.* if rasterio is installed"):
                zonal_stats(zone, path)
