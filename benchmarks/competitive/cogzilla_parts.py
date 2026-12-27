"""An explicit native-grid alternative for the Cogzilla long-side limit.

Use exactly one value band and the affine north-up grids in the terrain experiment.
Pay for reading the grid, constructing the pieces, submitting them and combining
the answers. The unmodified one-call adapter remains in the same experiment.
"""
from __future__ import annotations

import math

EDGE = 3584


def window(bounds, transform):
    left,bottom,right,top=bounds
    if transform.b or transform.d or transform.a<=0 or transform.e>=0:
        raise ValueError("This partition needs an unrotated north-up grid")
    x,y=(~transform) @ (left,top)
    u,v=(~transform) @ (right,bottom)
    return math.floor(x),math.floor(y),math.ceil(u),math.ceil(v)


def partition(shape, transform, edge=EDGE):
    """Clip at pixel edges in the native CRS. Exclude line and point contacts."""
    import shapely
    if not 1<=edge<=EDGE:
        raise ValueError("Unsafe partition size")
    x0,y0,x1,y1=window(shape.bounds,transform)
    if x1-x0<=edge and y1-y0<=edge:
        yield shape
        return
    for y in range(y0,y1,edge):
        for x in range(x0,x1,edge):
            west,north=transform @ (x,y)
            east,south=transform @ (min(x+edge,x1),min(y+edge,y1))
            clip=shape.intersection(shapely.box(west,south,east,north))
            for part in shapely.get_parts(clip):
                if part.geom_type=="Polygon" and part.area>0:
                    yield part
                elif part.area>0:
                    raise ValueError("Unexpected positive-area geometry")


def split(table, column, transform, edge=EDGE):
    import shapely
    import pyarrow as pa
    ids=table["zone_id"].to_pylist()
    shapes=shapely.from_wkb(table[column].to_pylist())
    mapping={}
    parts=[]
    for i,shape in enumerate(shapes):
        for piece in partition(shape,transform,edge):
            mapping[f"p{len(parts)}"]=i
            parts.append(piece)
    if not parts or len(set(ids))!=len(ids) or set(mapping.values())!=set(range(len(ids))):
        raise ValueError("Missing or repeated terrain zone")
    # Keep the original WKB and CRS metadata. Only zone identifiers change.
    schema=pa.schema([table.schema.field("zone_id"),table.schema.field(column)])
    return ids,mapping,pa.Table.from_arrays([pa.array(list(mapping)),pa.array(shapely.to_wkb(parts))],schema=schema)


def merge(pieces,mapping,size,fields):
    """A planar mean needs the sum over total coverage, never the mean of means."""
    groups=[[] for _ in range(size)]
    remaining=dict(mapping)
    for result in pieces:
        i=remaining.pop(result["id"])
        if result["count"]:
            groups[i].append(result)
    if remaining:
        raise ValueError("Missing piece result")
    columns=[]
    for field in fields:
        values=[]
        for group in groups:
            if field in ("count","sum"):
                v=math.fsum(item[field] for item in group)
            elif not group:
                v=None
            elif field=="mean":
                v=math.fsum(item["sum"] for item in group)/math.fsum(item["count"] for item in group)
            elif field in ("min","max"):
                v=(min if field=="min" else max)(item[field] for item in group)
            else:
                raise ValueError(field)
            values.append(v)
        columns.append(values)
    return columns


def api(config):
    import cogzilla
    import pyarrow
    import pyogrio
    import rasterio
    import shapely
    fields=config["fields"]
    if (config["bands"]!=1 or "count" not in fields or set(fields)-{"count","min","max","sum","mean"}
            or ("mean" in fields and "sum" not in fields)):
        raise ValueError("Expected the terrain statistic bundle")
    stats=[k for k in fields if k!="mean"]

    def run():
        meta,table=pyogrio.read_arrow(config["zones"])
        with rasterio.open(config["raster"]) as grid:
            if not grid.crs or grid.crs!=rasterio.crs.CRS.from_user_input(meta["crs"]):
                raise ValueError("Mismatch between raster and zone coordinates")
            transform=grid.transform
        ids,mapping,table=split(table,meta["geometry_name"],transform)
        ctx=cogzilla.Context(cache_mb=config.get("cache_mib",128))
        reader=cogzilla.open_cog(config["raster"],ctx=ctx)
        # A concurrent batch of large parts can exhaust the reader's working
        # budget. Keep a single context open and submit those parts serially.
        batches=[table] if len(table)==len(ids) else (table.slice(i,1) for i in range(len(table)))
        rows=[]
        for batch in batches:
            result=reader.zonal_stats(batch,id_field="zone_id",bands=[1],stats=stats,max_size=0,exact=True)
            rows.extend(result.to_dicts())
        return ids,merge(rows,mapping,len(ids),fields),[]
    return run
