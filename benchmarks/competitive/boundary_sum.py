"""Sum-only algorithmic control based on Green's theorem.

For a pixel field f with zero exterior, let F(x,y) be its integral from
minus infinity to x, holding y fixed. The integral of f over a polygon
is the signed line integral of F dy around its boundary. Clip the segments
vertically, split at row and column boundaries, then apply the midpoint
rule. It is exact on each segment because F there is linear. Horizontal
edges have zero dy. This computes a planar integral, without approximating
the polygon by a mask or asking a geometry library for cell intersections.

Storage is O(grid area). Scratch is proportional to the boundary crossings
of the entire batch. Floating-point row sums and cancellations matter.
"""
from __future__ import annotations

from pathlib import Path

import numpy as np


def row_prefix(values):
    if values.ndim!=2:
        raise ValueError("Expected one band")
    a = np.asarray(np.ma.filled(values,0), dtype=np.float64)
    if not np.isfinite(a).all():
        raise ValueError("Nonfinite unmasked input")
    table = np.zeros((a.shape[0],a.shape[1]+1),dtype=np.float64)
    np.cumsum(a,axis=1,out=table[:,1:])
    return table


def expand(counts):
    """For counts [0,2,1], emit owner [1,1,2] and local offset [0,1,0]."""
    ids = np.repeat(np.arange(len(counts)),counts)
    offsets = np.arange(len(ids))-(np.cumsum(counts)-counts)[ids]
    return ids,offsets


def integrate(table,packed):
    xy, rings, parts, polys = packed
    h,w = table.shape[0],table.shape[1]-1
    if h<1 or w<1 or not np.isfinite(xy).all():
        raise ValueError("Invalid grid or coordinates")
    # Include the closing edge of each ring, never the gap between rings.
    start,end = rings[:-1],rings[1:]-1
    if np.any(end-start<3) or not np.array_equal(xy[start],xy[end]):
        raise ValueError("Unclosed or short ring")
    x,y = xy.T
    next_x,next_y = np.roll(x,-1),np.roll(y,-1)
    dy = next_y-y
    dy[end] = 0
    orientation = np.sign(np.add.reduceat((x+next_x)*dy,start))
    if (orientation==0).any():
        raise ValueError("Degenerate ring")
    # No assumption about ring winding. Subtract every hole from its exterior.
    sign = -orientation
    sign[parts[:-1]] *= -1

    top = np.clip(np.minimum(y,next_y),0,h)
    bottom = np.clip(np.maximum(y,next_y),0,h)
    row0 = np.floor(top).astype(np.int64)
    counts = np.where(dy!=0,np.ceil(bottom).astype(np.int64)-row0,0)
    edge,offset = expand(counts)
    row = row0[edge]+offset
    ya,yb = np.maximum(top[edge],row),np.minimum(bottom[edge],row+1)
    slope = (next_x[edge]-x[edge])/dy[edge]
    xa,xb = x[edge]+(ya-y[edge])*slope,x[edge]+(yb-y[edge])*slope
    left,right = np.minimum(xa,xb),np.maximum(xa,xb)

    # Keep portions to the right of the grid. Their F is a full-row total.
    # No split is needed on runs where x is constant.
    first = np.clip(np.floor(left)+1,0,w+1).astype(np.int64)
    stop = np.clip(np.ceil(right),0,w+1).astype(np.int64)
    cuts = np.maximum(0,stop-first)
    owner,k = expand(cuts+1)
    lo = np.where(k==0,left[owner],first[owner]+k-1)
    hi = np.where(k==cuts[owner],right[owner],first[owner]+k)
    dx = (right-left)[owner]
    fraction = np.divide(hi-lo,dx,out=np.ones_like(dx),where=dx!=0)
    signed_dy = ((yb-ya)*np.sign(dy[edge]))[owner]*fraction
    mid = np.clip((lo+hi)*.5,0,w)
    col = np.minimum(mid.astype(np.int64),w-1)
    j = row[owner]
    p,q = table[j,col],table[j,col+1]
    terms = (p+(q-p)*(mid-col))*signed_dy
    # Allocate an entry even for rings without any in-range edge.
    total = np.bincount(edge[owner],weights=terms,minlength=len(x))
    by_ring = np.add.reduceat(total,start)*sign
    return np.add.reduceat(np.add.reduceat(by_ring,parts[:-1]),polys[:-1])


def api(cfg):
    import pyogrio.raw
    import rasterio
    import shapely

    from rectangles import load_table
    from sparse_trials import image_window, polygons

    def run():
        meta,_,wkb,values = pyogrio.raw.read(cfg["zones"],columns=["zone_id"])
        shapes = shapely.from_wkb(wkb)
        if cfg["engine"]=="prefix-map":
            crs,affine,table = load_table(Path(cfg["raster"]))
        else:
            with rasterio.open(cfg["raster"]) as src:
                window = image_window(shapely.total_bounds(shapes),src)
                crs,affine = src.crs.to_string(),src.window_transform(window)
                table = row_prefix(src.read(1,window=window,masked=True))
        if meta["crs"]!=crs or affine.b or affine.d or affine.a<=0 or affine.e>=0:
            raise ValueError("Unsupported grid")
        sums = integrate(table,polygons(shapes,affine))
        return values[0].tolist(),[sums.tolist()],[]

    return run
