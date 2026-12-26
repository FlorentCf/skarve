"""File-to-table benchmark of three specialist Rust pixel-coverage libraries.

This adapter supplies the same (single-band, planar) input window and geometry
marshalling to each. Neither the array nor the mask persists across calls.
"""
from __future__ import annotations

import math


def image_window(bounds, src):
    """Outward-round, pad one pixel, clip to a north-up source."""
    from rasterio.windows import Window

    transform = src.transform
    if transform.b or transform.d or transform.a <= 0 or transform.e >= 0:
        raise ValueError("This adapter requires a north-up raster")
    x0, y0, x1, y1 = bounds
    left, top = (x0 - transform.c) / transform.a, (y1 - transform.f) / transform.e
    right, bottom = (x1 - transform.c) / transform.a, (y0 - transform.f) / transform.e
    left, top = max(0, math.floor(left) - 1), max(0, math.floor(top) - 1)
    right, bottom = min(src.width, math.ceil(right) + 1), min(src.height, math.ceil(bottom) + 1)
    if left >= right or top >= bottom:
        raise ValueError("No raster window for this batch")
    return Window(left, top, right - left, bottom - top)


def polygons(shapes, transform):
    """Convert to packed MultiPolygon coordinates, keeping holes and ID order."""
    import numpy as np
    import shapely

    kind, xy, offsets = shapely.to_ragged_array(shapes, include_z=False)
    if kind == shapely.GeometryType.POLYGON:
        offsets = (*offsets, np.arange(len(shapes) + 1))
    elif kind != shapely.GeometryType.MULTIPOLYGON:
        raise ValueError("Expected polygons")
    xy[:, 0] = (xy[:, 0] - transform.c) / transform.a
    xy[:, 1] = (xy[:, 1] - transform.f) / transform.e
    return (np.ascontiguousarray(xy, dtype=np.float64),
            *(np.ascontiguousarray(a, dtype=np.int64) for a in offsets))


def coverage_api(cfg):
    import coverage_trials
    import numpy as np
    import pyogrio.raw
    import rasterio
    import shapely

    if cfg["fields"] != ["sum"] or cfg["bands"] != 1 or cfg["boundary"] != "warm-files":
        raise ValueError("Expected single-band file-to-table sums")

    def run():
        info, _, wkb, columns = pyogrio.raw.read(cfg["zones"], columns=["zone_id"])
        ids = columns[0].tolist()
        shapes = shapely.from_wkb(wkb)
        with rasterio.open(cfg["raster"]) as src:
            if src.crs != rasterio.crs.CRS.from_user_input(info["crs"]):
                raise ValueError("Source CRSs differ")
            window = image_window(shapely.total_bounds(shapes), src)
            packed = polygons(shapes, src.window_transform(window))
            # Zero contribution from masked cells is valid for sums only.
            values = np.ascontiguousarray(src.read(1, window=window, masked=True).filled(0), dtype=np.float64)
        totals = coverage_trials.sums(cfg["engine"], values, *packed, cfg["cpus"])
        return ids, [totals], []

    return run
