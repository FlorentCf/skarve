"""Fresh-process memory snapshots following the same fixed and sequential operator paths.

No timing from this separate diagnostic is used in the paid comparison.
"""
from pathlib import Path
import gc
import json
import os
import subprocess
import sys
import traceback

from contract import HERE, encode, stamps


def memory():
    gc.collect()
    stats = {}
    for line in Path("/proc/self/smaps_rollup").read_text().splitlines():
        key, _, value = line.partition(":")
        if key in ("Rss","Pss","Private_Clean","Private_Dirty"):
            stats[key] = int(value.split()[0])*1024
    peak = next(int(line.split()[1])*1024 for line in Path("/proc/self/status").read_text().splitlines()
                if line.startswith("VmHWM:"))
    return dict(rss=stats["Rss"],pss=stats["Pss"],private=stats["Private_Clean"]+stats["Private_Dirty"],
                peak=peak)


def details(call, method):
    """Report only public accounting, persistence methods and visible array payloads."""
    # Only access the bound operator in our own adapter. The non-bundle
    # adapter has no value for the unrelated bundle field list.
    cells=dict(zip(call.__code__.co_freevars,call.__closure__,strict=True))
    if method.startswith("plan"):
        item=cells["obj"].cell_contents
    elif method=="terrio-reducer":
        item=cells["reducer"].cell_contents
    else:
        item=cells["plan"].cell_contents[3]
    attrs = [k for k in dir(item) if not k.startswith("_")]
    result=dict(kind=type(item).__name__,public=sorted(attrs))
    for k in ("retained_bytes","nbytes","memory_bytes","size_bytes","byte_size"):
        if k in attrs:
            v=getattr(item,k)
            if type(v) is int:
                result[k]=v
    if method.startswith("geohalo"):
        csr=item.occupancy_matrix
        if all(hasattr(csr,k) for k in ("data","indices","indptr")):
            result["csr_bytes"]=sum(a.nbytes for a in (csr.data,csr.indices,csr.indptr))
    return result


def apply(cfg):
    import lifecycle
    import worker
    import agreement
    method=cfg["method"]
    path=Path(cfg["raster"])
    files=cfg.get("grid_files",[str(path)]*4)
    if len(files)!=4:
        raise ValueError("Wrong layer count")
    dest=Path(cfg["folder"])/("probe.npz" if method=="geohalo-npz" else "probe.skzp")
    create=(lifecycle.skarve_plan if method.startswith("plan") else
            lifecycle.reducer if method=="terrio-reducer" else lifecycle.stencil)(cfg)
    out={"assigned":sorted(os.sched_getaffinity(0))}
    extra={}
    memory()
    out["before"]=memory()
    call,close=create(extra,dest)
    out["prepared"]=memory()
    answers=[]
    try:
        for i,src in enumerate(files):
            ids,cols=call(src)
            if not i:
                out["first"]=memory()
                out["object"]=details(call,method)
            if len(cols)!=1:
                raise ValueError("Wrong statistic count")
            if i and previous!=ids:
                raise ValueError("Changed IDs")
            previous=ids
            answers.extend(cols)
        out["fourth"]=memory()
    finally:
        if close:
            close()
    del call,close
    out["released"]=memory()
    out["sizes"]={k:v for k,v in extra.items() if k.endswith("_bytes")}
    out["files_open"]=worker.kept_open(cfg)
    book=agreement.Check(cfg["truth"],["sum"]*4)
    out["check"]=book.check(dict(ids=ids,columns=answers))
    return out


def process(work):
    import design as d
    import pairs
    import operators
    import run
    from evidence import must
    args=pairs.init(work)
    args.output.mkdir()
    raw=stamps(work,("retention.py",*pairs.FILES))
    raw.update(results=[],extensions=operators.fingerprint(args.operators),sources={})
    ids=sorted(os.sched_getaffinity(0))
    for panel in ("fixed","arrivals"):
        source=pairs.inputs(args,panel)
        for name,inp in source.items():
            raw["sources"][name]=dict(geometry=inp.geometry,raster=run.sha(inp.src),reference=inp.reference,
                                      count=len(inp.checks["all"].keys),layers=list(map(run.sha,inp.paths)))
        for cpu in d.cpu_order(panel):
            run.select_cpus(ids,cpu)
            for name,inp in source.items():
                print(panel,cpu,name,flush=True)
                for method in d.REUSE:
                    cfg=pairs.setup(args,panel,cpu,method,name,inp,{},"all")
                    cfg.update(truth=str((work/"changing" if panel=="arrivals" else args.output)/(name+".json")))
                    cfg.setdefault("folder",str(args.output))
                    cmd,env=pairs.launcher(args,cfg)
                    must(cmd[1]==str(HERE/"lifecycle.py"),"Wrong adapter")
                    row=dict(panel=panel,case=name,cpus=cpu,engine=method)
                    try:
                        result=subprocess.run([cmd[0],"-B",__file__,"--child",encode(cfg)],env=env,
                                              text=True,capture_output=True,timeout=240)
                        if result.returncode:
                            row["exit"]=result.returncode
                        else:
                            row.update(json.loads(result.stdout.strip().splitlines()[-1]))
                    except subprocess.TimeoutExpired:
                        row["timeout"]=True
                    raw["results"].append(row)
            run.select_cpus(ids,len(ids))
    return raw


if __name__=="__main__":
    if sys.argv[1]=="--child":
        import run
        import pairs
        cfg=json.loads(sys.argv[2])
        try:
            print(encode(apply(cfg)))
        except Exception as exc:
            last=traceback.extract_tb(exc.__traceback__)[-1]
            print(encode(dict(error=type(exc).__name__,location=f"{Path(last.filename).name}:{last.lineno}",
                              reason=run.safe(exc,pairs.init(Path(cfg["truth"]).parent.parent)))))
    else:
        work,dest=map(Path,sys.argv[1:])
        dest.write_text(encode(process(work))+"\n")
