"""Band units and descriptions of a TIFF, as GDAL reports them."""
import numpy as np
import pytest
import rasterio
from rasterio.enums import Resampling
from rasterio.transform import Affine

from skarve import Skarve

UNITS = ("K", "", "kg m-2 s-1", "µg/m³", '"a" < b & c > \'d\' &amp; &lt;')
NAMES = ("t2m", "no unit", "", "<PM2.5> & \"co\"", "é &quot;x&quot;")


def write(path, dtype="float32", scales=None, overviews=False):
    with rasterio.open(
        path, "w", driver="GTiff", width=256, height=256, count=len(UNITS), dtype=dtype, crs="EPSG:32631",
        transform=Affine(10, 0, 500_000, 0, -10, 6_000_000), tiled=True, blockxsize=128, blockysize=128,
    ) as f:
        f.write(np.ones((len(UNITS), 256, 256), dtype))
        f.units, f.descriptions = UNITS, NAMES
        if scales:
            f.scales = scales
        if overviews:
            f.build_overviews([2], Resampling.average)
    with rasterio.open(path) as f:
        # what this test expects is what GDAL reads
        assert tuple(unit or "" for unit in f.units) == UNITS
        assert tuple(name or "" for name in f.descriptions) == NAMES
    return str(path)


def texts(source):
    metadata = source.metadata
    units = tuple(band["unit"] or "" for band in metadata["metadata"]["bands"])
    names = tuple(band["description"] for band in metadata["rawMetadata"]["bands"])
    return units, names


@pytest.mark.parametrize("options", [{}, {"scales": (1.0, 0.5, 1.0, 1.0, 2.0)}], ids=["native", "scaled"])
def test_units_and_descriptions_match_gdal(tmp_path, options):
    path = write(tmp_path / "bands.tif", **options)
    with Skarve() as sk:
        with sk.infuse(path) as source:
            assert texts(source) == (UNITS, NAMES)
            zone = {"type": "Polygon", "coordinates": [[[500_100, 5_999_000], [501_000, 5_999_000], [501_000, 5_999_900], [500_100, 5_999_000]]]}
            assert tuple(band["unit"] or "" for band in source.carve(zone, metrics=["sum"])["bands"]) == UNITS
            source.compile(str(tmp_path / "bands.skv"))
        with sk.infuse({"location": path, "bands": [3, 0]}) as source:
            assert texts(source) == ((UNITS[3], UNITS[0]), (NAMES[3], NAMES[0]))
        with sk.infuse({"location": str(tmp_path / "bands.skv"), "format": "skv"}) as snapshot:
            assert texts(snapshot) == (UNITS, NAMES)


def test_an_overview_keeps_the_units(tmp_path):
    path = write(tmp_path / "pyramid.tif", overviews=True)
    with Skarve() as sk, sk.infuse({"location": path, "overview": 0}) as source:
        assert source.metadata["metadata"]["grid"]["width"] == 128
        assert texts(source) == (UNITS, NAMES)
