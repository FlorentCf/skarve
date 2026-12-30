"""Independent, untimed compact-zone and stamp tests. Run engines only on public Actions."""
import json
from pathlib import Path
import subprocess
import sys

from candidate516 import BASE, HERE, ROOT, SHA

sys.path.insert(0, str(ROOT/"v06"))
import contract as c
c.HEAD, c.BASE = SHA, BASE

W, H, N = 527, 389, 20
STATS = ["count", "pixels", "sum", "mean", "min", "max"]
SELECTIONS = ("last", "first", "spread", "all")
EDGES = (64, 128, 256)
IMAGES = ("nodata", "mask")


def areas():
    # Coordinates in quarter pixels, measured from upper left.
    def box(x, y, i):
        return 4*x-117-i%4, 4*y-110+i%7, 4*x+116+i%5, 4*y+123-i%9
    mixed = [box(x, y, i) for i, (x, y) in enumerate(
        [(256,256), (128,128), (64,64), (96,80), (384,256), (512,384),
         (512,80), (240,128), (192,160), (0,0), (527,389), (128,256),
         (384,128), (448,320), (288,240), (256,128)])]
    return {"one": mixed[:1], "below": mixed[:15], "threshold": mixed,
            "skew": [box(255+i%5, 256-i%4, i) for i in range(31)] + mixed[-2:],
            "wide": [(-17, 3, 2109, 1553), (377, 222, 1553, 1351),
                     (2047, 2, 2108, 1557), (0, 1535, 2107, 1556)] + mixed}


def geometry(q):
    l, t, r, b = q
    return {"type":"Polygon", "coordinates":[[[x/4, H-y/4] for x,y in
            ((l,t), (r,t), (r,b), (l,b), (l,t))]]}


def field(kind):
    import numpy as np
    b, y, x = np.ogrid[:N, :H, :W]
    a = (x*11 + y*7 + b*19) % 241 - 120
    if kind == "nodata":
        ok = (x + 3*y + 11*b) % 29 != 0
        a[~ok] = -4096
    else:
        ok = np.broadcast_to((3*x + y) % 17 != 0, a.shape)
    return a, ok


def reference(a, ok, q):
    """Integer weighted total and valid area, without a raster or geometry library."""
    import numpy as np
    l, t, r, b = q
    def overlap(n, lo, hi):
        p = np.arange(n)*4
        w = (np.minimum(hi, p+4)-np.maximum(lo, p)).clip(min=0)
        return slice(max(0, lo//4), min(n, (hi+3)//4)), w[w>0]
    sx, dx = overlap(W, l, r)
    sy, dy = overlap(H, t, b)
    w = dy[:,None]*dx
    out = []
    for z, valid in zip(a[:,sy,sx], ok[:,sy,sx], strict=True):
        weights = w[valid]
        values = z[valid]
        total, units = int((values*weights).sum()), int(weights.sum())
        out.append([units/16, len(values), total/16, total/units,
                    int(values.min()), int(values.max())])
    return out


def expected(kind):
    import numpy as np
    a, ok = field(kind)
    return {name:np.asarray([reference(a,ok,q) for q in rows], dtype="<f8")
            for name,rows in areas().items()}


def fixture(sk, folder, kind):
    import numpy as np
    import rasterio
    a, ok = field(kind)
    path = folder/f"{kind}.tif"
    with rasterio.Env(GDAL_TIFF_INTERNAL_MASK=True), rasterio.open(
        path, "w", driver="GTiff", width=W, height=H, count=N,
        dtype="float32", crs=c.CRS, transform=rasterio.Affine(1,0,0,0,-1,H),
        tiled=True, blockxsize=96, blockysize=80, interleave="band", compress="LZW",
        nodata=-4096 if kind=="nodata" else None) as f:
        f.write(a.astype("float32"))
        if kind=="mask":
            f.write_mask(ok[0].astype("uint8")*255)
    with rasterio.open(path) as f:
        assert set(f.block_shapes)=={(80,96)}
        assert np.array_equal(f.read(), a) and np.array_equal(f.read_masks()>0, ok)
    paths = [path]
    with sk.infuse(path) as src:
        for edge in EDGES:
            out = folder/f"{kind}-{edge}.skv"
            src.compile(out, chunk_edge=edge, predictor="byte_delta_v1")
            sk.verify_skv(out)
            paths.append(out)
    return paths


def numeric(folder, work, previous):
    import numpy as np
    import skarve
    data = {}
    with skarve.Skarve() as sk:
        binary = c.environment(work,previous=previous)["SKARVE_LIBRARY"]
        if binary not in Path("/proc/self/maps").read_text():
            raise ValueError("Wrong loaded binary")
        for kind in IMAGES:
            refs = expected(kind)
            paths = fixture(sk, folder, kind)
            for path in paths:
                rows = []
                for name, boxes in areas().items():
                    zones = [geometry(q) for q in boxes]
                    for selection in SELECTIONS:
                        bands = c.select(N,selection)
                        cols = [((f"band_{b}_" if len(bands)>1 else "")+s)
                                for b in bands for s in STATS]
                        ref = refs[name][:,np.asarray(bands)-1,:].reshape(len(boxes),len(cols))
                        for threads in (1,4):
                            result = skarve.zonal_stats(zones,path,STATS,bands=bands,
                                         crs=c.CRS,threads=threads,output="records")
                            a = np.array([[r[k] for k in cols] for r in result],dtype="<f8")
                            assert a.shape==ref.shape and np.isfinite(a).all()
                            bad = np.argwhere(~np.isclose(a,ref,rtol=1e-12,atol=1e-10))
                            errors = [[int(i),cols[j],a[i,j].item(),ref[i,j].item()]
                                      for i,j in bad[:2]]
                            rows.append([name,selection,threads,a.size,c.digest(a.tobytes()),
                                         c.digest(ref.tobytes()),float(abs(a-ref).max()),len(bad),errors])
                data[path.name] = {"digest":c.digest(path.read_bytes()),"checks":rows}
    return data


def rust(root,folder):
    release = root/"engine/target/release"
    env = release/"deps"
    binary = folder/"stamp"
    for dep in sorted(env.glob("libserde_json-*.rlib")):
        result = subprocess.run(["rustc", "--edition=2024", "-L", "dependency="+str(env),
            "--extern", "raster_engine="+str(release/"libraster_engine.rlib"),
            "--extern", "serde_json="+str(dep), HERE/"stamp.rs", "-o", binary])
        if result.returncode==0:
            return json.loads(subprocess.check_output([binary],cwd=folder,timeout=240))
    raise RuntimeError("Could not compile external Rust consumer")


def panel(work, previous):
    root = work/"previous" if previous else work
    folder = root/"local-objects"
    folder.mkdir()
    return dict(numbers=numeric(folder,work,previous),stamps=rust(root,folder))


if __name__=="__main__":
    if sys.argv[1]=="--previous":
        print(c.encode(panel(Path(sys.argv[2]),True)))
    else:
        work,dest = map(Path,sys.argv[1:])
        result = c.stamps(work,["contract.py"])
        result["drivers"] = {f:c.digest((HERE/f).read_bytes())
                             for f in ["local516.py","stamp.rs","candidate516.py"]}
        result[SHA] = panel(work,False)
        result[BASE] = json.loads(subprocess.check_output(
            [sys.executable,"-B",__file__,"--previous",work],env=c.environment(work,previous=True)))
        dest.write_text(c.encode(result)+"\n")
