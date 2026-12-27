"""Exercise the documented grid embeddings and decision rules without timing the engine."""
from __future__ import annotations

import argparse
from itertools import product
import json
import os
from pathlib import Path
import sys
import tempfile
import traceback

import affine_oracle as oracle
from agreement import ROOT
from evidence import must,read_json
from reproduce import check_revision
from run import sha


def paths(grid):
    return ("tif","skv") if grid in oracle.INDEXABLE else ("tif",)


def jobs():
    for g,p in product(oracle.GRIDS,oracle.PALETTES):
        for file in paths(g):
            yield from product([g],[p],[file],oracle.REQUESTS,(1,4),(1,2))


def scripts():
    return {f:sha(ROOT/f) for f in ("affine_probe.py","affine_oracle.py")}


def shapes(grid):
    for name,parts in oracle.footprints():
        for turn in oracle.TURN:
            def coords(ring):
                points=[]
                for x,y in oracle.reorder(ring,turn):
                    a,b=oracle.transform(grid,x,y)
                    must(a==float(a) and b==float(b),"Inexact world coordinate")
                    points.append((float(a),float(b)))
                return points
            yield name+"_"+turn,[[coords(r) for r in polygon] for polygon in parts]


def zones(path,grid):
    import numpy as np
    import pyogrio
    import shapely as sh
    geometry=[]
    names=[]
    for name,parts in shapes(grid):
        features=[sh.Polygon(ext,holes) for ext,*holes in parts]
        zone=sh.MultiPolygon(features)
        must(zone.is_valid and not zone.is_empty,"Invalid geometry")
        names.append(name)
        geometry.append(zone)
    crs=oracle.GRIDS[grid][0]
    pyogrio.raw.write(path,np.asarray([x.wkb for x in geometry],dtype=object),
                      [np.asarray(names,dtype=object)],["zone_id"],driver="GPKG",layer="zones",
                      crs=crs,geometry_type="MultiPolygon")
    meta,_,geom,cols=pyogrio.raw.read(path)
    must(meta["crs"]==crs and list(cols[0])==names and
         all(a.equals_exact(sh.from_wkb(b),0) for a,b in zip(geometry,geom,strict=True)),
         "On-disk coordinates, CRS or order differ")
    return names,oracle.digest(list(shapes(grid)))


def image(path,grid,palette):
    import numpy as np
    import rasterio
    from affine import Affine
    crs,affine=oracle.GRIDS[grid]
    n=oracle.SIZE
    data=[oracle.value_mask(palette,x,y) for y,x in product(range(n),repeat=2)]
    raw,valid=zip(*data)
    values=np.asarray(raw,dtype="int16").reshape(n,n)
    mask=np.asarray(valid,dtype="uint8").reshape(n,n)*255
    with rasterio.Env(GDAL_TIFF_INTERNAL_MASK=True):
        with rasterio.open(path,"w",driver="GTiff",width=n,height=n,count=1,dtype="int16",
                           nodata=oracle.NODATA,crs=crs,transform=Affine(*affine),
                           compress="lzw",predictor=2) as dst:
            dst.write(values,1)
            if palette=="signed":
                dst.write_mask(mask)
        with rasterio.open(path) as src:
            must(len(src.files)==1 and src.crs.to_string()==crs and src.transform==Affine(*affine)
                 and src.nodata==oracle.NODATA and np.array_equal(src.read(1),values) and
                 np.array_equal(src.read_masks(1),mask),"On-disk samples, grid or mask differ")
    return dict(sha256=sha(path),image=oracle.digest(data))


def failure(exc):
    frames=[(Path(t.filename).name,t.lineno) for t in traceback.extract_tb(exc.__traceback__)
            if Path(t.filename).parent==ROOT]
    return dict(error=type(exc).__name__,frames=frames)


def collect(work):
    lib=work/"engine/target/release/libraster_engine.so"
    sys.path.insert(0,str(work/"engine/bindings/python"))
    os.environ.update(SKARVE_LIBRARY=str(lib),RASTER_ENGINE_LIB=str(lib),
                      SKARVE_THREADS="4",RAYON_NUM_THREADS="4")
    import skarve
    candidate=check_revision((work/"engine.sha").read_text().strip())
    must(oracle.receipt()==read_json(oracle.LOCK),"Mistaken reference")
    cpus=sorted(os.sched_getaffinity(0))[:4]
    must(len(cpus)==4,"Missing CPU budget")
    os.sched_setaffinity(0,cpus)
    out=dict(candidate=candidate,library=sha(lib),cpus=cpus,programs=scripts(),
             reference=sha(oracle.LOCK),geometry={},inputs={},tables={},attempts=[])
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        for grid in oracle.GRIDS:
            file=root/(grid+".gpkg")
            names,out["geometry"][grid]=zones(file,grid)
            for palette in oracle.PALETTES:
                tag=grid+"-"+palette
                tif,skv=(root/(tag+ext) for ext in (".tif",".skv"))
                info=out["inputs"][tag]=image(tif,grid,palette)
                if grid in oracle.INDEXABLE:
                    try:
                        with skarve.Skarve() as engine, engine.infuse(tif) as src:
                            src.compile(str(skv),chunk_edge=64,summaries=True)
                        info["skv"]=sha(skv)
                    except Exception as e:
                        info["compile_failure"]=failure(e)
                for g,p,fmt,request,threads,rep in jobs():
                    if (g,p)!=(grid,palette):
                        continue
                    entry=dict(grid=grid,palette=palette,file=fmt,request=request,threads=threads,rep=rep)
                    out["attempts"].append(entry)
                    if fmt=="skv" and "compile_failure" in info:
                        entry.update(error="Unavailable")
                        continue
                    fields=list(oracle.REQUESTS[request])
                    try:
                        rows=skarve.zonal_stats(str(file),str(tif if fmt=="tif" else skv),
                              fields,output="records",include=["zone_id"],threads=threads)
                        must([r["zone_id"] for r in rows]==names,"Wrong feature order")
                        table=[[r[k] for k in fields] for r in rows]
                        entry["table"]=oracle.digest(table)
                        out["tables"][entry["table"]]=table
                    except Exception as e:
                        entry.update(failure(e))
    return out


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("output",type=Path)
    args=p.parse_args()
    with args.output.open("x") as stream:
        print(json.dumps(collect(args.work),separators=(",",":"),allow_nan=False),file=stream)
