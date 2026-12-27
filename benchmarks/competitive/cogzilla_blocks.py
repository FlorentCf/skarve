"""Pay for pixel-aligned pieces and band batches on the three over-budget images.

All three have one polygon, entirely inside an unrotated raster. Each source
pixel in each band belongs to only one part. Use native, full-resolution reads.
"""
from __future__ import annotations

import json
import math
import sys

from cogzilla_parts import EDGE, window

CAP = 512
CASES = ("landsat", "fragments", "stack")


def ceildiv(x, y):
    return (x + y - 1) // y


def plan(nx, ny, bands, separate, block_width, block_height):
    """Minimize rectangular calls, then clips, without consulting observed time."""
    if min(nx, ny, bands, block_width, block_height) < 1:
        raise ValueError("Invalid source layout")
    choices = []
    for x in range(1, min(nx, EDGE // block_width, CAP) + 1):
        for y in range(1, min(ny, EDGE // block_height, CAP // x) + 1):
            b = min(bands, CAP // (x * y)) if separate else bands
            clips = ceildiv(nx, x) * ceildiv(ny, y)
            calls = clips * ceildiv(bands, b)
            choices.append((calls, clips, -b, -(x * y), x, y))
    if not choices:
        raise ValueError("No compatible native block grouping")
    _, _, negative_bands, _, x, y = min(choices)
    return x, y, -negative_bands


def pieces(shape, ds):
    import shapely

    if shape.geom_type != "Polygon" or shape.is_empty or not shape.is_valid:
        raise ValueError("Expected one valid polygon")
    x0, y0, x1, y1 = window(shape.bounds, ds.transform)
    if x0 < 0 or y0 < 0 or x1 > ds.width or y1 > ds.height:
        raise ValueError("Expected an interior window")
    (bh, bw), = set(ds.block_shapes)
    separate = ds.profile["interleave"] == "band"
    left, top = x0 // bw, y0 // bh
    right, bottom = ceildiv(x1, bw), ceildiv(y1, bh)
    dx, dy, nb = plan(right - left, bottom - top, ds.count, separate, bw, bh)
    for y in range(top, bottom, dy):
        for x in range(left, right, dx):
            if dx == right - left and dy == bottom - top:
                piece = shape
            else:
                west, north = ds.transform @ (bw * x, bh * y)
                east, south = ds.transform @ (bw * min(x + dx, right), bh * min(y + dy, bottom))
                piece = shape.intersection(shapely.box(west, south, east, north))
                if piece.area == 0:
                    continue
                if piece.geom_type not in ("Polygon", "MultiPolygon"):
                    raise ValueError("Unexpected residual geometry")
            yield piece, [list(range(i, min(i + nb, ds.count + 1))) for i in range(1, ds.count + 1, nb)]


def combine(rows, fields):
    if fields == ["sum"]:
        # For a masked slice sum is either missing or zero.
        return [math.fsum(r["sum"] for r in rows if r["sum"] is not None)]
    if fields != ["sum", "count", "mean", "min", "max"]:
        raise ValueError("Unexpected statistics for the satellite experiment")
    active = [r for r in rows if r["count"]]
    if not active:
        return [0, 0, None, None, None]
    count = math.fsum(r["count"] for r in active)
    total = math.fsum(r["sum"] for r in active)
    return [total, count, total / count, min(r["min"] for r in active), max(r["max"] for r in active)]


def api(config):
    import cogzilla
    import pyarrow as pa
    import pyogrio
    import rasterio
    import shapely

    if config["boundary"] != "warm-files" or config["engine"] != "cogzilla-blocks":
        raise ValueError("Expected the separate block-budget comparison")
    fields, n = config["fields"], config["bands"]
    stats = [k for k in fields if k != "mean"]

    def submit(reader, table, bands, identity):
        rows = reader.zonal_stats(table, id_field="zone_id", bands=bands,
                                  stats=stats, max_size=0, exact=True).to_dicts()
        if len(rows) != 1 or rows[0]["id"] != identity:
            raise ValueError("Different output ID or count")
        row = rows[0]
        # Multi-band keys use positions in this request, not the original
        # TIFF's band numbers. For [15, ..., 20], b1 is source band 15.
        for position, b in enumerate(bands, 1):
            prefix = "" if len(bands) == 1 else f"b{position}_"
            yield b, {k: row[prefix + k] for k in stats}

    def run():
        meta, table = pyogrio.read_arrow(config["zones"])
        column = meta["geometry_name"]
        zone_id, = table["zone_id"].to_pylist()
        shape = shapely.from_wkb(table[column][0].as_py())
        with rasterio.open(config["raster"]) as ds:
            if ds.count != n or ds.crs != rasterio.crs.CRS.from_user_input(meta["crs"]):
                raise ValueError("Unexpected bands or CRS")
            requests = list(pieces(shape, ds))
        if not requests:
            raise ValueError("No positive pieces")
        ctx = cogzilla.Context(cache_mb=config["cache_mib"])
        reader = cogzilla.open_cog(config["raster"], ctx=ctx)
        results = [[] for _ in range(n)]
        calls = 0
        for piece, groups in requests:
            # Preserve the input geometry field's WKB and CRS metadata.
            batch = table.set_column(table.schema.get_field_index(column), table.schema.field(column),
                                     pa.array([piece.wkb]))
            for bands in groups:
                for band, row in submit(reader, batch, bands, zone_id):
                    results[band - 1].append(row)
                calls += 1
        if any(len(rows) != len(requests) for rows in results):
            raise ValueError("Incomplete or repeated band")
        run.extra = dict(source_windows=len(requests), zonal_calls=calls)
        return [zone_id], [[v] for rows in results for v in combine(rows, fields)], []
    return run


def main():
    from worker import kept_open, once, peak_mib

    config = json.loads(sys.argv[1])
    run = None
    for _ in sys.stdin:
        try:
            if run is None:
                run = api(config)
                initial = peak_mib()
            reply = once(run)
            reply.update(open_inputs_after=kept_open(config), setup_rss_mib=initial,
                         pandas_loaded="pandas" in sys.modules, numpy_loaded="numpy" in sys.modules)
            print(json.dumps(reply, allow_nan=False, separators=(",", ":")), flush=True)
        except Exception as error:
            print(json.dumps(dict(ok=False, error=f"{type(error).__name__} {error}")), flush=True)


if __name__ == "__main__":
    main()
