"""Cells that GDAL calls NoData must be NoData for every Skarve reader."""

from pathlib import Path
import struct
import sys

import numpy as np
import pytest
import rasterio
from rasterio.transform import Affine

from skarve import EngineError, Skarve

sys.path.insert(0, str(Path(__file__).resolve().parent))
from skv_corruption import change_metadata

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


def test_a_snapshot_with_nodata_counted_as_data_is_refused(tmp_path):
    values = np.full((EDGE, EDGE), 7, dtype=np.float32)
    values[10:40, 10:40] = -9999.9
    path, old = str(tmp_path / "a.skv"), str(tmp_path / "old.skv")
    with Skarve() as sk:
        with sk.infuse_array(values, TRANSFORM, CRS, nodata=-9999.9) as array:
            array.compile(path)
        # Earlier versions recorded the NoData value without rounding it, and missed its cells.
        for nodata, accepted in ((-9999.9, False), (1e39, True), (float("nan"), True), (None, True)):
            bits = None if nodata is None else struct.unpack("<Q", struct.pack("<d", nodata))[0]
            data = bytearray(Path(path).read_bytes())
            change_metadata(data, lambda header: header["raw_metadata"]["bands"][0].update(nodata_f64_bits=bits))
            Path(old).write_bytes(data)
            if accepted:
                sk.infuse(old).close()
            else:
                with pytest.raises(EngineError, match="band 0 .* NoData value -9999.9 counted as data; compile"):
                    sk.infuse(old)
