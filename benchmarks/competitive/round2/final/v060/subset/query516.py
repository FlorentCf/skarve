"""Follow the observed Rust callback behavior through supported public query boundaries."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

from candidate516 import BASE, HERE, SHA
from local516 import c, field, fixture, geometry, reference

FILES = ["candidate516.py","local516.py","query516.py","query516.mjs"]


def reset(path,image):
    path.write_bytes(image)
    os.utime(path,(1700000000,1700000000))


def change(path,kind,image):
    before = path.stat()
    if kind=="overwrite":
        time.sleep(0.012)
        with path.open("r+b") as f:
            f.seek(-1,2)
            f.write(bytes([image[-1]^1]))
        os.utime(path,ns=(before.st_atime_ns,before.st_mtime_ns))
        after = path.stat()
        assert (after.st_mtime_ns,after.st_size)==(before.st_mtime_ns,before.st_size)
        assert before.st_ctime_ns!=after.st_ctime_ns
    elif kind=="replace":
        other = path.with_suffix(".other")
        reset(other,image)
        other.replace(path)
        assert before.st_ino!=path.stat().st_ino
    elif kind=="append":
        with path.open("ab") as f:
            f.write(b"x")
    else:
        raise ValueError(kind)


def query(src,method,cfg):
    if method=="window":
        return src.read_window(cfg["window"],[19,0,13,6])
    if method=="table":
        return src.zonal_stats([cfg["zone"]]*16,["sum"],bands=[20,1,14,7],
                               crs=c.CRS,threads=4,output="records")
    return src.carve(cfg["zone"],metrics=["sum"])


def check(answer,method,cfg):
    if method=="window":
        assert len(answer["bands"])==4
    elif method=="table":
        assert len(answer)==16
        for row in answer:
            for b in (20,1,14,7):
                assert row[f"band_{b}_sum"]==cfg["expected"][b-1]
    else:
        assert [b["fractional_sum"] for b in answer["bands"]]==cfg["expected"]


def status(fn):
    try:
        fn()
    except Exception as exc:
        if re.search(r"changed|invalidated|mismatch|no longer matches",str(exc),re.I):
            return "changed"
        if re.search(r"closed|unknown source|not registered",str(exc),re.I):
            return "closed"
        return "unexpected"
    return "accepted"


def python(sk,cfg):
    path = Path(cfg["copy"])
    image = Path(cfg["skv"]).read_bytes()
    rows = []
    for kind in ["overwrite","replace","append"]:
        for method in ["window","table","carve"]:
            reset(path,image)
            with sk.infuse(path) as src:
                check(query(src,method,cfg),method,cfg)
                change(path,kind,image)
                failed = status(lambda:query(src,method,cfg))
                reset(path,image)
                blocked = status(lambda:query(src,"window",cfg))
            with sk.infuse(path) as fresh:
                check(query(fresh,method,cfg),method,cfg)
            rows.append(dict(kind=kind,method=method,failed=failed,blocked=blocked))
    return rows


def panel(work,previous):
    import skarve
    root = work/"previous" if previous else work
    folder = root/"transactions"
    folder.mkdir()
    observations = []
    with skarve.Skarve() as sk:
        binary = c.environment(work,previous=previous)["SKARVE_LIBRARY"]
        if binary not in Path("/proc/self/maps").read_text():
            raise ValueError("Unexpected library")
        for kind in ["nodata","mask"]:
            fixture(sk,folder,kind)
            for edge in [128,256]:
                i,j = edge-17,edge+15
                q = [4*i,4*i,4*j,4*j]
                cfg = dict(engine=str(root/"engine/bindings/node/index.mjs"),
                           copy=str(folder/"active.skv"),skv=str(folder/f"{kind}-{edge}.skv"),
                           zone=geometry(q),window=[i,i,j-i,j-i],
                           expected=[r[2] for r in reference(*field(kind),q)])
                rows = python(sk,cfg)
                node = json.loads(subprocess.check_output(["node",HERE/"query516.mjs"],
                                  text=True,input=json.dumps(cfg),timeout=120))
                observations.append(dict(kind=kind,edge=edge,python=rows,node=node,
                                         expected=cfg["expected"]))
    return observations


if __name__=="__main__":
    if sys.argv[1]=="--previous":
        print(c.encode(panel(Path(sys.argv[2]),True)))
    else:
        work,dest = map(Path,sys.argv[1:])
        result = c.stamps(work,["contract.py"])
        result["drivers"] = {f:c.digest((HERE/f).read_bytes()) for f in FILES}
        result[SHA] = panel(work,False)
        result[BASE] = json.loads(subprocess.check_output(
            [sys.executable,"-B",__file__,"--previous",work],env=c.environment(work,previous=True)))
        dest.write_text(c.encode(result)+"\n")
