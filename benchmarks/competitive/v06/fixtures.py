"""Small public fixtures and untimed per-pixel references, no engine dependencies."""
import math
from pathlib import Path

import numpy as np
import rasterio
import shapely

from contract import CRS, DIMS, TYPES, SEED, digest

TR = (1000., 1., 0., 2032., 0., -1.)
STATS = ["count", "sum", "mean", "min", "max", "median", "majority"]
WEIGHT = ["weights", "weighted_sum", "weighted_mean"]
NODATA = -9999


def image(path, arr, tr=TR, *, nodata=None, mask=None, scale=None, pixel=True, tiled=False):
    a = arr[None] if arr.ndim == 2 else arr
    n, h, w = a.shape
    extra = dict(blockxsize=128, blockysize=128) if tiled else {}
    affine = rasterio.Affine.from_gdal(*tr)
    with rasterio.Env(GDAL_TIFF_INTERNAL_MASK=True), rasterio.open(
        path, "w", driver="GTiff", width=w, height=h, crs=CRS, transform=affine, compress="LZW",
        dtype=a.dtype, count=n, interleave="pixel" if pixel else "band", nodata=nodata,
        alpha="NO", tiled=tiled, **extra
    ) as f:
        f.write(a)
        if mask is not None:
            f.write_mask(np.array(mask, dtype="uint8") * 255)
        if scale:
            f.scales = [scale[0]] * n
            f.offsets = [scale[1]] * n
    with rasterio.open(path) as src:
        assert src.transform == affine and np.array_equal(a, src.read(), equal_nan=True)
        assert np.array_equal(src.read_masks() > 0, np.broadcast_to(
            mask if mask is not None else (a != nodata if nodata is not None else True), a.shape))
        if scale:
            assert list(zip(src.scales, src.offsets)) == [scale] * n
    return path


def collection(shapes):
    return {"type": "FeatureCollection", "features": [
        {"type": "Feature", "properties": {"zone_id": k},
         "geometry": shapely.geometry.mapping(g) if g is not None else None}
        for k, g in shapes.items()]}


def polygons():
    from shapely import box, Polygon, MultiPolygon
    return {"outer": box(1000, 2000, 1032, 2032),
            "hole": box(1003, 2005, 1026, 2029).difference(box(1005, 2012, 1019, 2015)),
            "several": MultiPolygon([box(999, 1999, 1002, 2001), box(1029, 2015, 1034, 2017)]),
            "small": box(1004.125, 2005.125, 1004.375, 2005.5),
            "overlap": box(1004.125, 2005.25, 1021.5, 2028.625),
            "triangle": Polygon([(1001., 2001.), (1017., 2001.), (1001., 2017.)]),
            "touch": box(1032, 2022, 1034, 2023), "empty": None}


def coverage(shapes, w, h, x0, y0):
    """GEOS intersection in pixel units, no prepared stencil or Skarve code."""
    y, x = np.indices((h, w))
    x, y = x+x0, y0-y
    boxes = shapely.box(x, y-1, x+1, y)
    return {key: shapely.area(shapely.intersection(geom, boxes)) if geom is not None
            else np.zeros((h, w)) for key, geom in shapes.items()}


def truth(cells, values, valid, weights=None, area=False):
    result = []
    for key, mass in cells.items():
        idx = valid & (mass > 0)
        pairs = sorted(zip(values[idx].tolist(), mass[idx].tolist()))
        count = math.fsum(c for v, c in pairs)
        total = math.fsum(v*c for v, c in pairs)
        classes = {}
        rank, run = None, 0
        for v, c in pairs:
            classes[v] = classes.get(v, 0) + c
            run += c
            if rank is None and 2*run >= count:
                rank = v
        row = dict(zone_id=key, count=count, sum=total, mean=total/count if count else None,
                   min=pairs[0][0] if pairs else None, max=pairs[-1][0] if pairs else None,
                   median=rank, majority=max(classes, key=classes.get) if classes else None)
        if weights is not None:
            jj = idx & (weights > 0) & np.isfinite(weights)
            den = math.fsum((weights[jj]*mass[jj]).tolist())
            num = math.fsum((weights[jj]*mass[jj]*values[jj]).tolist())
            row.update(weights=den, weighted_sum=num, weighted_mean=num/den if den else None)
        if area:  # Constant raster on every valid cell. Independent of projected area distortion.
            row.update(weighted_mean=row["mean"])
        result.append(row)
    return result


def stack(path, kind, size=DIMS, domain="contract"):
    """Different seeds and dimensions for the unopened performance holdout."""
    dtype, n = TYPES[kind]
    h, w = size
    b, y, x = np.ogrid[:n, :h, :w]
    rng = np.random.default_rng(int(digest([SEED, kind, domain])[:16], 16))
    if kind == "byte":
        a = ((b*37 + x//4 + y//7) % 253 + 1).astype(dtype)
    elif kind == "smooth":
        a = ((x*3 + y - b*531) % 24001 - 12000).astype(dtype)
    else:
        a = rng.integers(-2**22, 2**22, (n, h, w)).astype(dtype)/128
    mask, nd = None, None
    if kind in ("smooth", "double"):
        mask = ((x[0]+3*y[0]) % 17 != 0)
        valid = np.broadcast_to(mask, a.shape)
    else:
        nd = 0 if kind == "byte" else -65536
        a[(x + 3*y + b*11) % 19 == 0] = nd
        valid = a != nd
    image(path, a, (0., 1., 0., float(h), 0., -1.), nodata=nd, mask=mask,
          tiled=True, pixel=kind in ("byte", "noise"))
    return a, valid
