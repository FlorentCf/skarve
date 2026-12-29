"""Supplement typed windows with independently encoded raw metadata and limits."""
from pathlib import Path
import json
import struct
import subprocess
import sys

import numpy as np
import rasterio
import shapely
import skarve

import gate as g
from contract import CRS, HERE, LAYOUT_KEYS, TYPES, digest, encode, environment, options, stamps
from fixtures import collection, image, stack

FIELDS = (*LAYOUT_KEYS, "bands", "working_bound_bytes", "predictor_scratch_peak_bytes",
          "peak_scratch_file_bytes", "source_retained_bytes", "maximum_group_bytes",
          "mask_bytes", "sample_bytes", "logical_digest", "byte_length")
FILES = ("metadata.py", "contract.py", "fixtures.py", "gate.py")


def bits(x):
    return struct.pack(">d", x).hex() if x is not None else None


def build(path, kind):
    if kind != "scaled":
        stack(path, kind)
    else:
        n, h, w = 21, 131, 265
        b, y, x = np.ogrid[:n, :h, :w]
        data = (b*24 + y*3 - x).astype("int16")
        data[(x+b*7+y*13) % 23 == 0] = -9999
        image(path, data, (0., 1., 0., float(h), 0., -1.), nodata=-9999, tiled=True, pixel=False)
        with rasterio.open(path, "r+") as out:
            out.scales = [(i+1)/8 for i in range(n)]
            out.offsets = [i-7.5 for i in range(n)]
            out.descriptions = [f"field {i}" for i in range(n)]
            out.units = ["m" if i%2 else "ft" for i in range(n)]
    with rasterio.open(path) as src:
        data, valid = src.read(), src.read_masks()>0
        meta = [dict(scalarType={"uint8":"byte"}.get(t, t), nodataBits=bits(src.nodatavals[i]),
                     scaleBits=bits(src.scales[i]), offsetBits=bits(src.offsets[i]),
                     description=src.descriptions[i] or "", unit=src.units[i] or "",
                     maskFlags=sum(m.value for m in src.mask_flag_enums[i]), originalBandIndex=i)
                for i,t in enumerate(src.dtypes)]
        scaled = data*np.array(src.scales)[:,None,None]+np.array(src.offsets)[:,None,None]
    return data, valid, meta, scaled


def convert(tif, target, kwargs):
    with skarve.Skarve() as engine, engine.infuse(tif) as src:
        receipt = src.compile(str(target), **kwargs)
        return {k:receipt.get(k) for k in FIELDS}


def windows(src, shape):
    n, h, w = shape
    order = list(reversed(range(n)))
    results = []
    for i in range(0, n, 3):
        part = src.read_window([0, 0, w, h], order[i:i+3])
        results.append(dict(reserved=part["reservedBytes"], groups=part["rawReadGroups"],
                            bands=[dict(sourceBand=b["sourceBand"],
                                        metadata=dict(**b["metadata"], scalarType=b["scalarType"]),
                                        samples=digest(bytes(b["values"])), mask=digest(bytes(b["mask"])))
                                   for b in part["bands"]]))
    return results


def check(path, shape, zones):
    n, h, w = shape
    with skarve.Skarve() as engine:
        if path.suffix==".skv":
            engine.verify_skv(str(path))
        with engine.infuse(path) as src:
            raw = src.metadata["rawMetadata"]
            reads = g.observe(windows, src, shape)
            view = src.inspect()
            metrics = view.get("diagnostics",{}).get("metrics",{})
            out = dict(bytes=path.stat().st_size, sha256=digest(path.read_bytes()),
                       metadata=raw, layout={k:view.get("access_layout",{}).get(k) for k in LAYOUT_KEYS},
                       peaks={k:v for k,v in metrics.items() if "peak" in k}, reads=reads,
                       output=g.negative(src.read_window,[0,0,w,h],[0],max_bytes=1),
                       work=g.negative(src.read_window,[0,0,w,h],[0],working_bytes=1))
    out["queries"] = g.observe(skarve.zonal_stats, zones, path, ["count","sum","mean","min","max"],
                               crs=CRS, include=g.ID, threads=4, output="records",
                               bands=list(range(n,0,-1)))
    return out


def evaluate(root, kind):
    tif = root/(kind+".tif")
    data, valid, meta, scaled = build(tif, kind)
    n, h, w = data.shape
    shapes = {"grid":shapely.box(0,0,w,h), "corner":shapely.box(w-1.25,0,w+1,19.5)}
    zones = collection(shapes)
    cells = g.coverage(shapes,w,h,0,h)
    expected = [dict(zone_id=k) for k in shapes]
    for j in reversed(range(n)):
        answer = g.truth(cells, scaled[j], valid[j])
        for row,values in zip(expected, answer, strict=True):
            row.update({f"band_{j+1}_{k}": values[k] for k in ("count","sum","mean","min","max")})
    out = dict(shape=list(data.shape), expected=expected, metadata=meta,
               raw=g.sample_proof(data[::-1], valid[::-1]),
               source=g.observe(check,tif,data.shape,zones), outputs={})
    for label, kwargs in {**options(n), "uncompressed":{"codec":"none","predictor":"auto"},
                          "override":{"codec":"none","predictor":"byte_delta_v1"},
                          "legacy":{}, "legacy_delta":{"predictor":"byte_delta_v1"}}.items():
        target = root/(label+".skv")
        if label.startswith("legacy"):
            result = subprocess.run([sys.executable,"-B",str(HERE/"gate.py"),"--previous",str(tif),
                                     str(target),encode(kwargs)], capture_output=True,text=True,
                                    env=environment(g.WORK,previous=True))
            receipt = json.loads(result.stdout) if result.returncode==0 else {"exit":result.returncode}
        else:
            receipt = g.observe(convert,tif,target,kwargs)
        out["outputs"][label] = dict(options=kwargs, receipt=receipt,
                                     answer=g.observe(check,target,data.shape,zones) if target.exists() else None)
    low = root/"low.skv"
    before = set(root.iterdir())
    out["limit"] = dict(result=g.negative(convert,tif,low,{"max_output_bytes": 32768}),
                        created=sorted(p.name for p in set(root.iterdir())-before))
    return out


if __name__=="__main__":
    g.WORK, dest = map(Path, sys.argv[1:])
    groups = {}
    for kind in (*TYPES, "scaled"):
        folder = g.WORK/"metadata"/kind
        folder.mkdir(parents=True)
        print("Checking", kind, flush=True)
        groups[kind] = g.observe(evaluate,folder,kind)
    dest.write_text(encode(g.sanitize(dict(**stamps(g.WORK,FILES),results=groups)))+"\n")
