"""Request-count diagnostic for one full-extent sum, excluded from speed rankings."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import tempfile

from access import serve
from zarr_store import inventory


def create(path):
    import numpy as np
    import zarr
    values = np.random.default_rng(1).normal(500,100,(1024,1024)).round().astype("f4")
    raster = zarr.create_array(path,shape=values.shape,chunks=(128,128),shards=(512,512),dtype="f4")
    raster[:] = values
    raster.attrs.update(transform=[10,0,500000,0,-10,6000000],crs="EPSG:32631")
    return values.sum(dtype="float64").item()


def read(path,mode,limit=None):
    import skarve
    import zarr
    from shapely.geometry import box
    zone = box(500000,5989760,510240,6000000)
    files = {str(f.relative_to(path.parent)):f for f in path.rglob("*") if f.is_file()}
    with serve(files,0,suffixes=True) as server:
        url = server.url_for(path.name)
        opts = dict(allow_http=True)
        if limit is not None:
            opts["max_requests"] = limit
        spec = dict(location=url,format="zarr",http=opts)
        results = []
        if mode=="zarr-python":
            raster = zarr.open_array(url,mode="r",zarr_format=3)
            def query():
                return raster[:].sum(dtype="float64").item()
        else:
            engine = skarve.Skarve()
            raster = engine.infuse(spec)
            def query():
                if mode=="carve":
                    return raster.carve(zone,metrics=["sum"])["bands"][0]["fractional_sum"]
                return skarve.zonal_stats([zone],raster,["sum"],output="records")[0]["sum"]
        opening = server.snapshot_metrics()
        try:
            for _ in range(2):
                server.reset_metrics()
                try:
                    value = query()
                except skarve.EngineError as e:
                    if limit is None or "max_requests" not in str(e):
                        raise
                    results.append(dict(server.snapshot_metrics(),limit_reached=True))
                    break
                results.append(dict(server.snapshot_metrics(),sum=value))
        finally:
            if mode!="zarr-python":
                raster.close()
                engine.close()
        return dict(reader=mode,request_limit=limit,opening=opening,queries=results)


def check():
    import zarr
    with tempfile.TemporaryDirectory() as work:
        path = Path(work)/"shards.zarr"
        expected = create(path)
        trials = [read(path,mode,limit) for mode,limit in (("carve",None),("carve",14),
                  ("zonal_stats",None),("zonal_stats",14),("zarr-python",None))]
        for trial in trials:
            for result in trial["queries"]:
                if result.get("limit_reached"):
                    if result["total_requests"]>trial["request_limit"]:
                        raise ValueError("Exceeded the configured request count")
                elif result["sum"]!=expected:
                    raise ValueError("Unexpected change to the full-extent sum")
        return dict(expected=expected,zarr=zarr.__version__,store=inventory(path),trials=trials)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out",type=Path,required=True)
    args=p.parse_args()
    args.out.write_text(json.dumps(check(),indent=2,sort_keys=True,allow_nan=False)+"\n")
