"""Cells that GDAL calls NoData must be NoData for every Skarve reader."""

import numpy as np
import pytest
import rasterio
from rasterio.transform import Affine

from skarve import Skarve

EDGE = 96
CRS = "EPSG:32631"
TRANSFORM = Affine(10, 0, 500_000, 0, -10, 6_000_000)
ZONE = {
    "type": "Polygon",
    "coordinates": [[
        [500_005, 5_999_995], [500_955, 5_999_995], [500_955, 5_999_045], [500_005, 5_999_045],
        [500_005, 5_999_995],
    ]],
}
METRICS = ["mean", "min", "count", "median"]


def summary(source):
    band = source.carve(ZONE, metrics=METRICS)["bands"][0]
    return [band[key] for key in ("coverage_weighted_mean", "min", "valid_cell_count", "median")]


# Float32 samples can only approximate most decimal numbers, so files often declare a NoData value
# that no sample equals exactly. The second one is how NumPy prints the lowest Float32.
@pytest.mark.parametrize("nodata", [-9999.0, -9999.9, -3.4028235e38, float(np.finfo("f4").min), 1e-3])
def test_float32_nodata_matches_gdal(tmp_path, nodata):
    values = np.full((EDGE, EDGE), 7, dtype=np.float32)
    values[10:40, 10:40] = nodata
    path = str(tmp_path / "a.tif")
    with rasterio.open(path, "w", driver="GTiff", height=EDGE, width=EDGE, count=1, dtype="float32",
                       nodata=nodata, crs=CRS, transform=TRANSFORM) as dataset:
        dataset.write(values, 1)
    with rasterio.open(path) as dataset:
        gdal = dataset.read(1, masked=True)
        gdal_nodata = dataset.nodata
    expected = [float(gdal.mean()), float(gdal.min()), int(gdal.count()), 7.0]
    assert expected == [7.0, 7.0, EDGE * EDGE - 900, 7.0]

    with Skarve() as sk:
        with sk.infuse(path) as tiff:
            assert tiff.metadata["metadata"]["bands"][0]["nodata"] == gdal_nodata
            assert summary(tiff) == expected
            tiff.compile(str(tmp_path / "a.skv"))
        with sk.infuse(str(tmp_path / "a.skv")) as skv:
            assert summary(skv) == expected
        with sk.infuse_array(values, TRANSFORM, CRS, nodata=nodata) as array:
            assert summary(array) == expected
