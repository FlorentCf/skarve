"""Approximation costs. Only the exact controls in this block are rankable."""
from __future__ import annotations

TERRA = "terra-latest-weights-grid"
METHODS = {
    "sample-center-4": "Approximate · subpixel centers 4×4",
    "sample-center-10": "Approximate · subpixel centers 10×10",
    "sample-regionmask": "Approximate · regionmask 10×10",
    "sample-rio": "Approximate · rio-tiler touched 10×10",
    TERRA: "Approximate · terra weights",
}
PYTHON_METHODS = tuple(k for k in METHODS if k != TERRA)


def method(engine):
    """Use each implementation's actual inclusion rule, without reprojection."""
    import numpy as np
    import shapely

    if engine == "sample-regionmask":
        import regionmask

        def weights(geom, data, transform, crs):
            if crs.to_epsg() != 4326:
                raise ValueError("Regionmask requires a geographic grid")
            h, w = data.shape
            lon = transform.c + (np.arange(w) + .5) * transform.a
            lat = transform.f + (np.arange(h) + .5) * transform.e
            regions = regionmask.Regions([geom], numbers=[1], names=["zone"], abbrevs=["z"])
            return regions.mask_3D_frac_approx(lon, lat, drop=False, wrap_lon=False).values[0]
    elif engine == "sample-rio":
        from rasterio.transform import array_bounds
        from rio_tiler.models import ImageData

        def weights(geom, data, transform, crs):
            bounds = array_bounds(*data.shape, transform)
            image = ImageData(data[np.newaxis, :, :], bounds=bounds, crs=crs)
            return image.get_coverage_array(shapely.geometry.mapping(geom), shape_crs=crs, cover_scale=10)
    elif engine in ("sample-center-4", "sample-center-10"):
        from rasterio.features import rasterize
        from affine import Affine
        k = int(engine.split("-")[-1])

        def weights(geom, data, transform, crs):
            h, w = data.shape
            fine = rasterize([(geom, 1)], out_shape=(h*k, w*k), fill=0, all_touched=False,
                             transform=transform @ Affine.scale(1/k), dtype="uint8")
            return fine.reshape(h, k, w, k).mean(axis=(1, 3))
    else:
        raise ValueError("Unknown sampling rule")
    return weights


def api(cfg):
    import numpy as np
    import pyogrio.raw
    import rasterio
    import shapely
    from sparse_trials import image_window

    operation = method(cfg["engine"])

    def run():
        info, _, wkb, columns = pyogrio.raw.read(cfg["zones"], columns=["zone_id"])
        shapes = shapely.from_wkb(wkb)
        result = []
        with rasterio.open(cfg["raster"]) as src:
            if info["crs"] != src.crs or src.count != 1:
                raise ValueError("Expected registered one-band grid")
            for poly in shapes:
                window = image_window(poly.bounds, src)
                values = src.read(1, window=window, masked=True, out_dtype="float64").filled(0)
                weights = operation(poly, values, src.window_transform(window), src.crs)
                if weights.shape != values.shape or not (np.isfinite(weights).all()
                                                         and weights.min() >= 0 and weights.max() <= 1):
                    raise ValueError("Invalid sampled coverage")
                result.append(float(np.sum(values * weights, dtype="float64")))
        return columns[0].tolist(), [result], []

    return run
