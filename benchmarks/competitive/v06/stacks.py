"""Existing and held-out multi-band inputs. All projections keep requested band order."""
from argparse import Namespace
import json
from pathlib import Path

from agreement import Check, MANIFEST, ROOT
import band_probe
from contract import CRS, HERE, SHAPES, digest, select
import design as d
from evidence import must, read_json
import run


def controls(root, name):
    from fixtures import stack
    import numpy as np
    import pyogrio.raw
    import rasterio
    import shapely
    import oracle
    from shapely import box
    tif = root/(name+".tif")
    data, valid = stack(tif, name, d.NEW_SHAPE, domain="transfer")
    n, h, w = data.shape
    # Pixel-aligned and fractional, several tile crossings, overlap, hole, clipped border.
    shapes = {"inner": box(1.25, 2.5, 632.25, 376.5), "tiny": box(400.125, 27, 401, 27.5),
              "edge": box(w-58.25, -5, w+3, 380.5),
              "cut": box(100, 19, 527, 338).difference(box(173, 108, 431, 127)),
              **{f"box-{i}":box(2+i*19.5, 5+(i%6)*40.25, 45+i*19.5, 65.5+(i%6)*40.25)
                 for i in range(24)}}
    with rasterio.open(tif) as src:
        must(np.array_equal(data,src.read()) and np.array_equal(valid,src.read_masks()>0),
             "Synthetic stack changed in transport")
        answers = {k:oracle.measure(src,g,False) for k,g in shapes.items()}
    wkb = np.array([g.wkb for g in shapes.values()], dtype=object)
    gpkg = root/(name+".gpkg")
    pyogrio.raw.write(gpkg,wkb,[np.array(list(shapes),dtype=object)],["zone_id"],driver="GPKG",
                      layer="zones",crs=CRS,geometry_type="Polygon")
    geometry = digest({k:g.wkb_hex for k,g in shapes.items()})
    return Namespace(key=tif.name, src=tif, zones=gpkg, crs=CRS, fields=["sum","count","mean","min","max"],
                     geometry=geometry, n=n, original=shapes, full=answers, reference=digest(answers))


def existing(args, panel, name):
    import shapely
    job, grid, fields = band_probe.properties(name)
    base = args.root/"brussels" if panel=="belgium" else args.root
    gpkg = base/"frozen/zones"/(name+".gpkg")
    geo = gpkg.with_suffix(".geojson")
    src = base/"frozen"/grid["path"]
    ans = base/"ref"/(name+".json")
    must(run.sha(src)==grid["sha256"] and run.sha(geo)==job["geojson_sha256"]
         and run.sha(ans)==band_probe.references()[name], "Changed area, grid, or independent answer")
    shapes = {f["properties"]["zone_id"]:shapely.geometry.shape(f["geometry"])
              for f in read_json(geo)["features"]}
    return Namespace(key=job["raster"], src=src, zones=gpkg, crs=grid["crs"], fields=fields,
                     geometry=run.sha(geo), n=grid["bands"], original=shapes, full=read_json(ans),
                     reference=run.sha(ans))


def prepare(args, panel):
    import pyogrio.raw
    import pyproj
    import rasterio
    import shapely
    if panel=="belgium":
        p = args.root/"brussels"
        must(read_json(p/"population.json")=={k:v for k,v in band_probe.ORIGINAL.items() if k!="references"}
             and read_json(p/"frozen/holdout.json")==band_probe.MANIFEST, "Belgian raster provenance")
    # Use the same R adapter. Select requested layers inside read_image, before renaming.
    script = (ROOT/"worker.R").read_text()
    key = "    image <- rast(cfg$raster)\n"
    must(script.count(key)==1, "Changed R adapter")
    (args.output/"subset.R").write_text(script.replace(key,key+"    image <- image[[as.integer(cfg$selected)]]\n"))
    cases = {}
    for name in d.CASES_BY_GROUP[panel]:
        i = controls(args.output,name) if panel=="unseen" else existing(args,panel,name)
        meta, _, wkb, cols = pyogrio.raw.read(i.zones, columns=["zone_id"])
        must(list(i.original)==list(i.full)==cols[0].tolist()
             and pyproj.CRS(meta["crs"])==pyproj.CRS(i.crs)
             and shapely.equals_exact(shapely.from_wkb(wkb),list(i.original.values()),0).all(),
             "Changed grid geometry or feature IDs")
        with rasterio.open(i.src) as src:
            must(len(set(src.dtypes))==1 and src.count==i.n,"Wrong stack")
            i.dtype=src.dtypes[0]
        must(all(len(row)==i.n for row in i.full.values()), "Missing band in reference")
        i.checks = {}
        for shape in SHAPES:
            chosen=select(i.n,shape)
            reduced={k:[values[b-1] for b in chosen] for k,values in i.full.items()}
            path=args.output/(name+"-"+shape+".json")
            path.write_text(json.dumps(reduced,allow_nan=False))
            i.checks[shape]=Check(path,i.fields*len(chosen))
        i.script=str(args.output/"subset.R")
        cases[name]=i
    return cases


def config(method,driver,cpu,shape,inp):
    chosen=select(inp.n,shape)
    return dict(engine=driver, cpus=cpu, raster=str(inp.src), zones=str(inp.zones), crs=inp.crs,
                geojson=str(inp.zones.with_suffix(".geojson")), fields=inp.fields, cache_mib=128,
                selected=None if shape=="all" else chosen, bands=len(chosen), original=inp.n,
                subset_r=inp.script, boundary="warm-files")


def launch(cmd, env, cfg):
    if cfg["selected"] is None:
        return cmd,env
    if cfg["engine"] in ("terra-grid", "exactextractr"):
        must(cmd[2]==str(ROOT/"worker.R"), "Unexpected R invocation")
        cmd[2]=cfg["subset_r"]
    else:
        must(cmd[1]==str(ROOT/"worker.py"), "Unexpected reader")
        if cfg["engine"].startswith("skarve"):
            cmd[1]=str(ROOT/"band_worker.py")
        else:
            cmd[1]=str(HERE/"selections.py")
            env["PYTHONPATH"]=str(ROOT)
    return cmd,env
