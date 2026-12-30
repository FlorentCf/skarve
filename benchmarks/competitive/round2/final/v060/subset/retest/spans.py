"""Untimed checks for strided samples, clipping, and both sides of the layout boundary."""
import json
from pathlib import Path
import subprocess
import sys

from revision import BASE, HERE, ROOT, SHA
from span_oracle import IMAGES, SIZE, METHODS, METRICS, shapes
import surface060 as surface
from surface060 import c

CASES = (
    (511,513,2,"uint16",True,False), (512,513,2,"uint16",True,True),
    (513,511,2,"uint16",True,True), (513,512,2,"uint16",False,False),
    (512,512,2,"uint16",True,False), (513,513,2,"uint16",True,False),
    (513,513,5,"uint8",True,True), (515,517,1,"float32",True,False),
    (517,515,3,"float32",True,True), (648,389,7,"float32",True,False),
    (389,648,3,"int16",False,False), (521,530,2,"float64",False,False),
)
FILES = ("revision.py","driver.py","spans.py","span_oracle.py")


def boundary(sk, folder, previous):
    rows = []
    for i,case in enumerate(CASES):
        tif = folder/f"edge-{i}.tif"
        paths = [folder/f"edge-{i}-{k}.skv" for k in ("plain","auto","128","256")]
        if previous:
            rows.append([surface.observe(surface.proof,sk,p,case) for p in paths])
        else:
            expected = surface.make(tif,*case)
            opts = ({},{"chunk_edge":"auto","predictor":"auto"},{"chunk_edge":128},{"chunk_edge":256})
            builds = [surface.observe(surface.convert,sk,p,case,tif,q)
                      for p,q in zip(paths,opts,strict=True)]
            rows.append(dict(case=case,expected=expected,builds=builds))
    return rows


def geometry():
    for poly in shapes():
        ring = [[x/8,SIZE-y/8] for x,y in poly]
        yield dict(type="Polygon",coordinates=[ring+ring[:1]])


def grids(sk,folder,case):
    import numpy as np
    import rasterio
    from fixtures import image
    dtype,n,missing = case
    b,y,x = np.ogrid[:n,:SIZE,:SIZE]
    z = (17*x+13*y+43*b)%241
    a = (z+1 if dtype=="uint8" else (z-120)/8).astype(dtype)
    if missing:
        a[(x+7*y+19*b)%31==0] = 0 if dtype=="uint8" else -999
    name = f"{dtype}-{int(missing)}"
    nd = (0 if dtype=="uint8" else -999) if missing else None
    tif = image(folder/(name+".tif"),a,(0.,1.,0.,float(SIZE),0.,-1.),nodata=nd,pixel=True,tiled=True)
    with rasterio.open(tif) as src:
        assert set(src.block_shapes)=={(128,128)} and src.profile["interleave"]=="pixel"
    paths = dict(direct=tif,plan=tif)
    with sk.infuse(tif) as src:
        for edge in (128,256):
            target = folder/f"{name}-{edge}.skv"
            src.compile(target,chunk_edge=edge,predictor="auto")
            sk.verify_skv(target)
            paths["skv"+str(edge)] = target
    return paths


def spans(sk,folder):
    import skarve
    zones = list(geometry())
    result = []
    for case in IMAGES:
        paths = grids(sk,folder,case)
        ids = list(range(case[1],0,-1))
        rows = []
        with skarve.prepare_zones(zones,paths["direct"],tile_size=(128,128),crs=c.CRS,threads=4) as plan:
            for method in METHODS:
                for threads in (1,4):
                    for stats in METRICS:
                        if method=="plan":
                            table = plan.zonal_stats(paths[method],list(stats),bands=ids,
                                                     threads=threads,output="records")
                        else:
                            table = skarve.zonal_stats(zones,paths[method],list(stats),bands=ids,
                                                   threads=threads,crs=c.CRS,output="records")
                        keys = [f"band_{b}_{k}" for b in ids for k in stats]
                        rows.append([method,threads,stats,[[r[k] for k in keys] for r in table]])
        result.append(dict(image=case,tif=c.digest(paths["direct"].read_bytes()),rows=rows))
    return result


def compare(work,previous):
    import skarve
    d = work/"check-shapes"
    d.mkdir(exist_ok=True)
    folder = d/("approved" if previous else "current")
    folder.mkdir()
    with skarve.Skarve() as sk:
        binary = c.environment(work,previous=previous)["SKARVE_LIBRARY"]
        if binary not in Path("/proc/self/maps").read_text():
            raise ValueError("Wrong binary")
        return dict(edges=boundary(sk,d,previous),spans=spans(sk,folder))


def execute(work):
    raw = c.stamps(work,["contract.py","fixtures.py"])
    raw["drivers"] = {f:c.digest((HERE/f).read_bytes()) for f in FILES}
    raw["shapes"] = c.digest(list(geometry()))
    raw[SHA] = compare(work,False)
    raw[BASE] = json.loads(subprocess.check_output([sys.executable,"-B",__file__,"--previous",work],
                                                env=c.environment(work,previous=True)))
    return raw


if __name__=="__main__":
    if sys.argv[1]=="--previous":
        print(c.encode(compare(Path(sys.argv[2]),True)))
    else:
        work,dest = map(Path,sys.argv[1:])
        dest.write_text(c.encode(execute(work))+"\n")
