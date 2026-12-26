"""Fixed-zone coverage operators and file-to-table controls.

A stored operator is specific to *both* grid and zones. It does not contain
any sample values. Reopen the original raster and read samples on every call.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from sparse_trials import image_window
from gdal_burn import FRESH as BURN_FRESH, INDEX as BURN_INDEX


FRESH = ("geohalo", "extractrs", "pixtract", BURN_FRESH)
CACHED = ("geohalo-ram", "extractrs-ram", "geohalo-npz", BURN_INDEX)
EXTRA = FRESH + CACHED


def fingerprint(root):
    """Fingerprint installed Python and extension code without absolute paths."""
    root = Path(root)
    result = {}
    for package in ("geohalo", "extractrs", "controlledburn", "pixtract"):
        digest = hashlib.sha256()
        paths = sorted(p for p in (root/package).rglob("*") if p.suffix in (".py", ".so"))
        for path in paths:
            digest.update(str(path.relative_to(root)).encode())
            digest.update(hashlib.sha256(path.read_bytes()).digest())
        if paths:
            result[package] = digest.hexdigest()
    return result


def imports(engine):
    import numpy
    import pyogrio.raw
    import rasterio
    import shapely
    if engine.startswith("geohalo"):
        import geohalo
        import geopandas
    elif engine.startswith("extractrs"):
        import extractrs
    elif engine == "pixtract":
        import controlledburn
        import pixtract
    else:
        raise ValueError(f"Unknown operator {engine}")


def signature(src):
    return [src.width, src.height, src.crs.to_string(), *src.transform[:6]]


def prepare(cfg, src):
    """Build weights with the public low-level APIs. Keep every real ID."""
    import numpy as np
    import pyogrio.raw
    import shapely

    meta, _, wkb, columns = pyogrio.raw.read(cfg["zones"], columns=["zone_id"])
    names = columns[0].tolist()
    if src.crs != meta["crs"]:
        raise ValueError("Source CRSs differ")
    shapes = shapely.from_wkb(wkb)
    window = image_window(shapely.total_bounds(shapes), src)
    transform = src.window_transform(window)
    engine = cfg["engine"]
    if engine.startswith("geohalo"):
        import geohalo
        import geopandas as gpd

        if src.crs.to_epsg() != 4326:
            raise ValueError("Unsupported grid CRS in GeoHalo")
        lons = transform.c + (np.arange(window.width)+0.5)*transform.a
        lats = transform.f + (np.arange(window.height)+0.5)*transform.e
        polygons = gpd.GeoSeries(shapes, index=names, crs=src.crs)
        op = geohalo.Stencil.compute(lats, lons, polygons, spherical_correction=False)
        if op.keys.tolist() != names:
            raise ValueError("Wrong keys in stencil")
    else:
        import extractrs
        op = extractrs.build_cache(wkb.tolist(), list(range(len(names))), *src.window_bounds(window),
                                   transform.a, -transform.e, method="exact")
        if op.ids().tolist() != list(range(len(names))):
            raise ValueError("Missing or reordered coverage rows")
    return signature(src), window, names, op


def store_npz(plan, path):
    key, window, names, op = plan
    path.write_bytes(op.to_npz())
    sidecar = path.with_suffix(".json")
    # Stencil already contains the zone identifiers in row order.
    sidecar.write_text(json.dumps([key, window.flatten()], separators=(",", ":"), allow_nan=False)+"\n")
    return path.stat().st_size + sidecar.stat().st_size


def load_npz(path):
    import geohalo
    from rasterio.windows import Window

    key, parts = json.loads(path.with_suffix(".json").read_bytes())
    op = geohalo.Stencil.from_npz(path.read_bytes())
    if op.spherical_correction:
        raise ValueError("Unexpected area correction")
    return key, Window(*parts), op.keys.tolist(), op


def apply(plan, src, engine):
    import numpy as np
    key, window, names, op = plan
    if signature(src) != key:
        raise ValueError("Changed grid")
    # Zeros for empty cells are valid for linear sums only. No renormalization.
    grid = src.read(1, window=window, masked=True).filled(0)
    if engine.startswith("geohalo"):
        # GeoHalo's public CSR matrix has south-to-north row order.
        values = op.occupancy_matrix @ np.ascontiguousarray(grid[::-1], dtype=np.float64).ravel()
    else:
        import extractrs
        grid = np.ascontiguousarray(grid, dtype=np.float64)
        values = extractrs.apply_stat(op, grid, float("nan"), "sum")
    if len(values) != len(names):
        raise ValueError("Incomplete operator result")
    return names, [values.tolist()], []


def planned(cfg):
    """Controlledburn's Python binding, with pixtract's window planner and reducer."""
    import controlledburn
    import pixtract
    import pyogrio.raw

    _, _, wkb, columns = pyogrio.raw.read(cfg["zones"], columns=["zone_id"])
    names = columns[0].tolist()
    sources = pixtract.plan_sources(cfg["raster"])
    result = controlledburn.burn(wkb.tolist(), **pixtract.burn_args(sources.grid))
    cells = pixtract.cells_from_burn(result)
    stats = pixtract.zonal_stats(cfg["raster"], cells, mem=cfg["cache_mib"] << 20,
                                 backend="rasterio", max_workers=cfg["cpus"], n_id=len(names))
    if stats["id"].tolist() != list(range(len(names))):
        raise ValueError("Wrong pixtract IDs")
    return names, [stats["sum"].tolist()], []


def operator_api(cfg):
    import rasterio

    engine = cfg["engine"]
    imports(engine)
    if cfg["boundary"] != "warm-files" or cfg["bands"] != 1 or cfg["fields"] != ["sum"]:
        raise ValueError("Unsupported operator comparison")
    if engine == "pixtract":
        return lambda: planned(cfg)
    cache = None
    if engine.endswith("-ram"):
        with rasterio.open(cfg["raster"]) as src:
            cache = prepare(cfg, src)

    def run():
        with rasterio.open(cfg["raster"]) as src:
            if engine.endswith("-npz"):
                plan = load_npz(Path(cfg["operator"]))
            elif cache is not None:
                plan = cache
            else:
                plan = prepare(cfg, src)
            return apply(plan, src, engine)

    return run
