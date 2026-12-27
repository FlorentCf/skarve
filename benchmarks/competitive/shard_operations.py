"""Cross-check low-level Zarr operations, repeat access and transport costs.

This is an untimed release diagnostic. The small synthetic array has partial
edge shards, different value and weight bands, and binary-exact cell fractions.
No Skarve calculation supplies the reference values.
"""
from __future__ import annotations

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import tempfile

from access import serve
from run import sha
from zarr_store import inventory

HEIGHT, WIDTH = 259, 387
TRANSFORM = [10,0,500000,0,-10,6000000]
CRS = "EPSG:32631"
EXTENTS = ((0,0,WIDTH,HEIGHT), (31.25,28.5,162.75,147.25),
           (255.5,126.25,385.25,257.75), (382.25,255.5,386.5,258.75))
WINDOWS = ((0,0,WIDTH,HEIGHT),(31,28,139,112),(247,126,140,133),(382,255,5,4))
POLICIES = {"ordinary":dict(max_concurrency=4),
            "bounded":dict(max_concurrency=4,cache_bytes=65536,max_range_bytes=32768,coalesce_gap_bytes=1024)}
OPERATIONS = ("window","weighted","batch")
SELECTIONS = {"complete":(0,1,2,3),"edges":(1,2,3)}


def fixture():
    import numpy as np
    # Positive weights, negative and positive values. Positions remain identifiable.
    random = np.random.default_rng(216953)
    return np.stack((random.integers(-300,1400,(HEIGHT,WIDTH)),
                     random.integers(1,13,(HEIGHT,WIDTH)))).astype("<f4")


def exact(values, bounds):
    """Integrate separable cell widths directly in pixel coordinates."""
    import numpy as np
    def overlap(n,a,b):
        x = np.arange(n)
        return np.maximum(0,np.minimum(b,x+1)-np.maximum(a,x))
    left,top,right,bottom = bounds
    area = np.outer(overlap(HEIGHT,top,bottom),overlap(WIDTH,left,right))
    pixels = area * values[0]
    return [float(pixels.sum()),float((pixels*values[1]).sum())]


def polygon(bounds):
    from shapely.geometry import box
    left,top,right,bottom=bounds
    return box(500000+10*left,6000000-10*bottom,500000+10*right,6000000-10*top).__geo_interface__


def make_store(path, values, sharded):
    import zarr
    with zarr.config.set({"async.concurrency":1}):
        arr = zarr.create_array(path,shape=values.shape,chunks=(1,32,32),dtype="f4",
                                shards=(1,128,128) if sharded else None,zarr_format=3)
        arr[:] = values
        arr.attrs.update(transform=TRANSFORM,crs=CRS)
    return inventory(path)


def exercise(src, operation, values, subset):
    if operation=="window":
        checks=[]
        for i in subset:
            x,y,w,h = WINDOWS[i]
            reply=src.read_window([x,y,w,h],[1,0])
            digest=sha256()
            for band,raw in zip([1,0],reply["bands"],strict=True):
                blob=values[band,y:y+h,x:x+w].tobytes()
                mask=bytes(raw["mask"])
                if blob!=bytes(raw["values"]) or mask!=b"\xff"*(w*h):
                    raise ValueError(f"Incorrect data bytes or mask for band {band} at {x},{y}")
                digest.update(blob)
                digest.update(mask)
            checks.append(digest.hexdigest())
        return checks
    if operation=="weighted":
        return [[b["fractional_sum"],b["weighted_sum"]] for i in subset
                for b in src.carve(polygon(EXTENTS[i]),bands=[0],weight_band=1,metrics=["sum","weighted_sum"])["bands"]]
    if operation!="batch":
        raise ValueError(operation)
    zones=[dict(id=str(i),version="1",geometry=polygon(EXTENTS[i])) for i in subset]
    job=dict(zones=zones,slices=[dict(id="ab",source=src.id,bands=[0])],crs=CRS,tile_edge=128,
             options=dict(statistics=["sum","weighted_sum"],weight_band=1))
    pages=list(src.engine.cleave(job,max_rows=2))
    rows=[row for page in pages for row in page["rows"]]
    if not pages[-1]["complete"] or [r["zone_id"] for r in rows]!=[x["id"] for x in zones]:
        raise ValueError("Unexpected pagination or zone order")
    return [[b["fractional_sum"],b["weighted_sum"]] for row in rows for b in row["bands"]]


def observe(path, policy, operation, selection, values):
    import skarve
    files = {str(f.relative_to(path.parent)):f for f in path.rglob("*") if f.is_file()}
    with serve(files,0,suffixes=True) as server, skarve.Skarve() as engine:
        spec=dict(format="zarr",location=server.url_for(path.name),
                  http=dict(allow_http=True,**POLICIES[policy]))
        with engine.infuse(spec) as src:
            opening = server.snapshot_metrics()
            subset=SELECTIONS[selection]
            calls = []
            for _ in range(2):
                server.reset_metrics()
                observed=exercise(src,operation,values,subset)
                if operation!="window" and observed!=[exact(values,EXTENTS[i]) for i in subset]:
                    raise ValueError(f"Incorrect {operation} answer: {observed}")
                calls.append(dict(server.snapshot_metrics(),answer=observed))
            if calls[0]["answer"]!=calls[1]["answer"]:
                raise ValueError("Changed answer on repeat")
            return dict(operation=operation,policy=policy,selection=selection,opening=opening,calls=calls)


def check():
    import zarr
    values = fixture()
    results=[]
    for sharded in (False,True):
        with tempfile.TemporaryDirectory() as work:
            path=Path(work)/"test.zarr"
            store=make_store(path,values,sharded)
            tests=[observe(path,k,op,key,values) for k in POLICIES for op in OPERATIONS for key in SELECTIONS]
            results.append(dict(sharded=sharded,store=store,tests=tests))
    return dict(shape=list(values.shape),values_sha256=sha256(values.tobytes()).hexdigest(),
                windows=WINDOWS,extents=EXTENTS,policies=POLICIES,selections=SELECTIONS,zarr=zarr.__version__,
                expected=[exact(values,b) for b in EXTENTS],library_sha256=sha(os.environ["SKARVE_LIBRARY"]),
                checks=results)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out",type=Path,required=True)
    parsed=p.parse_args()
    parsed.out.write_text(json.dumps(check(),indent=2,sort_keys=True,allow_nan=False)+"\n")
