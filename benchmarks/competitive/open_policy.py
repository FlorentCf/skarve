"""Untimed, same-file cross-check of the two public GeoTIFF HTTP policies."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import sys

from access import serve
from agreement import CASES, MANIFEST, Check, ROOT
from run import sha

NAMES = ("three","thirty","landsat","fragments","stack")
LIMITS = dict(allow_http=True, max_requests=4096, max_download_bytes=128 << 20, timeout_seconds=30)
POLICIES = {
    # The Belgian single-feature adapter makes concurrency explicit.
    "baseline": LIMITS,
    "source": dict(LIMITS, max_concurrency=1, max_range_bytes=4<<20, cache_bytes=4<<20,
                   metadata_prefetch_bytes=0, fused_open=False, redirects=0, require_strong_etag=True),
    "table": dict(LIMITS, max_concurrency=16, max_range_bytes=8<<20, cache_bytes=16<<20,
                  metadata_prefetch_bytes=65536, fused_open=True, redirects=5, require_strong_etag=False),
    "tuned": dict(LIMITS, max_concurrency=8, max_range_bytes=8<<20, cache_bytes=16<<20,
                  metadata_prefetch_bytes=32768, small_read_page_bytes=32768, fused_open=True),
}
# Hold all table parameters fixed while permitting a bounded extra read.
for kib in (32,256):
    POLICIES[f"gap{kib}"] = dict(POLICIES["table"],coalesce_gap_bytes=kib<<10)
PROFILES = [(api,key) for api in ("carve","zonal_stats") for key in POLICIES] + [("zonal_stats","url")]


def options(url,api,policy):
    if (api,policy) not in PROFILES:
        raise ValueError("Invalid source policy")
    if policy=="url":
        return url
    params = POLICIES[policy].copy()
    if api=="carve" and policy=="baseline":
        params.update(max_concurrency=1)
    return dict(location=url,http=params)


def trace(server):
    """Retain the first operation and a scheduling-independent multiset of byte ranges."""
    entries = []
    class Logged(server.RequestHandlerClass):
        def _sleep_rtt(self):
            with self.server.lock:
                entries.append((self.command,self.headers.get("Range"),"If-Match" in self.headers))
            super()._sleep_rtt()

    server.RequestHandlerClass = Logged
    return entries


def intervals(gets):
    """Disjoint union of half-open byte ranges, including any read-ahead."""
    union = []
    for a,b,*_ in sorted(gets):
        if union and a<=union[-1][1]:
            union[-1][1] = max(union[-1][1],b)
        else:
            union.append([a,b])
    return union


def digest(values):
    return hashlib.sha256(json.dumps(values,separators=(",",":")).encode()).hexdigest()


def summarize(log,counts,size,ranges=None):
    gets = []
    for method,header,conditional in log:
        if method=="HEAD" and header is None:
            continue
        match = re.fullmatch(r"bytes=(\d+)-(\d+)",header or "")
        if method!="GET" or not match:
            raise ValueError("Expected complete range requests")
        left,right = map(int,match.groups())
        if not 0<=left<=right<size:
            raise ValueError("Request outside object")
        gets.append((left,right+1,conditional))
    expected = {200:len(log)-len(gets),206:len(gets)}
    if (not gets or counts["status_counts"]!={k:v for k,v in expected.items() if v}
            or len(log)!=counts["total_requests"] or len(gets)!=counts["get_requests"]
            or expected[200]!=counts["head_requests"]
            or counts["body_bytes"]!=sum(b-a for a,b,_ in gets)):
        raise ValueError("Range log differs from server counters")
    gets.sort()
    if ranges is not None:
        ranges[digest(gets)] = gets
    union = intervals(gets)
    unique = sum(b-a for a,b in union)
    return dict(first_method=log[0][0], first_range=log[0][1], heads=expected[200], gets=len(gets),
                conditional_gets=sum(c for _,_,c in gets), body_bytes=counts["body_bytes"],
                unique_bytes=unique, duplicated=counts["body_bytes"]-unique,
                ranges_sha256=digest(gets),union_sha256=digest(union),segments=len(union))


def query(spec,api,feature,crs,bands):
    import skarve
    shape = feature["geometry"]
    if api=="carve":
        with skarve.Skarve() as engine:
            with engine.infuse(spec) as raster:
                result = raster.carve(shape,crs=crs,metrics=["sum"],backend="native")
                return [item["fractional_sum"] for item in result["bands"]]
    result = skarve.zonal_stats([shape],spec,["sum"],output="records",threads=1)
    if len(result)!=1:
        raise ValueError("Expected one table row")
    keys = [f"band_{i+1}_sum" for i in range(bands)] if bands>1 else ["sum"]
    return [result[0][key] for key in keys]


def examine(work,reference,name,ranges):
    task = CASES[name]
    raster = MANIFEST["rasters"][task["raster"]]
    image = work/raster["path"]
    polygons = work/"zones"/(name+".geojson")
    answer = reference/(name+".json")
    sources = json.loads((ROOT/"data/definitions/planar.json").read_bytes())
    if (sha(polygons)!=task["geojson_sha256"] or sha(answer)!=sources[name]["sha256"]
            or image.stat().st_size!=raster["bytes"]):
        raise ValueError("Changed source or reference")
    feature, = json.loads(polygons.read_bytes())["features"]
    gate = Check(answer,["sum"]*raster["bands"])
    records = []
    with serve({"source.tif":image},0) as server:
        if server.files["/source.tif"]["etag"]!='"'+raster["sha256"]+'"':
            raise ValueError("Served a different raster")
        log = trace(server)
        for api,key in PROFILES:
            server.reset_metrics()
            log.clear()
            spec = options(server.url_for("source.tif"),api,key)
            values = query(spec,api,feature,raster["crs"],raster["bands"])
            check = gate.check(dict(ids=[feature["properties"]["zone_id"]],columns=[[v] for v in values]))
            if not check["valid"]:
                raise ValueError((name,api,key,check))
            record = summarize(log,server.snapshot_metrics(),raster["bytes"],ranges)
            records.append(dict(api=api,policy=key,answer_sha256=check["answer_sha256"],
                                max_scaled=check["max_scaled"],**record))
    return records


def collect(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path.insert(0,str(args.bindings.resolve()))
    output = dict(library=sha(args.library),policies=POLICIES,measurements={})
    ranges = {}
    for name in NAMES:
        k = output["measurements"][name] = examine(args.work,args.reference,name,ranges)
        print(name,*[(r["heads"],r["gets"],r["body_bytes"]) for r in k],flush=True)
    with args.ranges.open("xb") as file:
        with gzip.GzipFile(filename="",mode="wb",mtime=0,fileobj=file) as stream:
            stream.write((json.dumps(ranges,separators=(",",":"),sort_keys=True)+"\n").encode())
    with args.output.open("x") as stream:
        json.dump(output,stream,indent=2,allow_nan=False)
        print(file=stream)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","bindings","library","output","ranges"):
        p.add_argument("--"+key,type=Path,required=True)
    collect(p.parse_args())
