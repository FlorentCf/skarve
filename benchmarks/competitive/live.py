"""Anonymous GETs on two public COGs. Run only on explicit replication, never in unit tests."""
from __future__ import annotations

import argparse
import json
import math
import os
from pathlib import Path
import platform
import re
from types import SimpleNamespace
import urllib.request

from agreement import Check, FIELDS, ROOT, REG
from evidence import must, read_json
from population import digest, encode
from run import rounds, runtime, select_cpus, sha

DEFINITION = ROOT/"data/definitions/live.json"
TARGETS = ("skarve-https-default","skarve-https-tuned")
RIVALS = ("exact-feature","exact-raster","gdal-feature","gdal-raster","terrio","cogzilla")
ENGINES = TARGETS + RIVALS
BOUNDARY = "live-s3"
N = REG["secondary"]["repetitions"]
BANDS = FIELDS["standard5"]
WC = "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_N51E003_Map.tif"
TILE = "Copernicus_DSM_COG_10_N50_00_E004_00_DEM"
DEM = f"https://copernicus-dem-30m.s3.amazonaws.com/{TILE}/{TILE}.tif"
DESIGN = {
    "live_cover":dict(url=WC,center=[4.42,51.22],radius=10000,shape=[36000,36000],
                      label="WorldCover, 10 km near Antwerp, anonymous HTTPS",raster="worldcover_10m_cog"),
    "live_dem":dict(url=DEM,center=[4.55,50.55],radius=12000,shape=[3600,2400],
                    label="Copernicus, 12 km in Belgium, native tile via HTTPS",raster="copernicus_live"),
}
SOURCE = ("live.py","live_call.py","worker.py","run.py","access.py","agreement.py","oracle.py",
          "env/gdal-linux-64.lock","requirements.lock","registration.json","env/sources.json")


def geometry(spec):
    """Match the 128-vertex projected circles used in the original cloud comparison."""
    from pyproj import Transformer
    cx, cy = Transformer.from_crs(4326,32631,always_xy=True).transform(*spec["center"])
    back = Transformer.from_crs(32631,4326,always_xy=True)
    r = spec["radius"]
    points = [list(back.transform(cx+r*math.cos(2*math.pi*i/128),cy+r*math.sin(2*math.pi*i/128)))
              for i in range(128)]
    return dict(type="Polygon",coordinates=[points+[points[0]]])


def freeze():
    return {name:dict(**spec,geometry=digest(encode(geometry(spec)))) for name,spec in DESIGN.items()}


def headers(response):
    tag = response.headers["ETag"]
    length = int(response.headers["Content-Length"])
    must(tag and re.fullmatch(r'"[0-9a-f]{32}(-[0-9]+)?"',tag) and 0 < length < 1<<30,
         "Expected public GeoTIFF with immutable object tag")
    return dict(etag=tag,bytes=length)


def head(url):
    must(url in (WC,DEM),"Unexpected cloud origin")
    with urllib.request.urlopen(urllib.request.Request(url,method="HEAD"),timeout=45) as response:
        return headers(response)


def download(url, dst, snapshot):
    must(url in (WC,DEM),"Unexpected cloud origin")
    request = urllib.request.Request(url,headers={"If-Match":snapshot["etag"]})
    with urllib.request.urlopen(request,timeout=120) as stream, dst.open("xb") as file:
        must(stream.status==200 and headers(stream)==snapshot,"Source changed")
        remaining = snapshot["bytes"]
        while remaining:
            piece = stream.read(min(remaining,1<<20))
            must(piece,"Short input")
            file.write(piece)
            remaining -= len(piece)
        must(not stream.read(1),"Unexpected data after end of source")


def prepare(work, report):
    import geopandas as gpd
    import rasterio
    import shapely
    from oracle import measure
    from terrain import WORLD_DIGEST
    must(read_json(DEFINITION)==freeze(),"Changed cloud workload definition")
    inputs = {}
    for name,spec in DESIGN.items():
        path = work/(name+".tif")
        snapshot = head(spec["url"])
        download(spec["url"],path,snapshot)
        checksum = sha(path)
        if name=="live_cover":
            must(checksum==WORLD_DIGEST,"WorldCover no longer matches the known source")
        polygon = shapely.geometry.shape(geometry(spec))
        vectors = work/(name+".gpkg")
        gpd.GeoDataFrame(dict(zone_id=[name]),geometry=[polygon],crs=4326).to_file(vectors,driver="GPKG")
        check = gpd.read_file(vectors)
        must(list(check.zone_id)==[name] and check.crs.to_epsg()==4326
             and shapely.equals_exact(polygon,check.geometry.iloc[0],0),"Changed vector geometry")
        with rasterio.open(path) as src:
            must(src.crs.to_epsg()==4326 and src.count==1 and list(src.shape)==spec["shape"]
                 and shapely.box(*src.bounds).covers(polygon),"Unexpected native grid")
            values, = measure(src,polygon,False)
        reference = {name:[{key:float(values[key]) for key in BANDS}]}
        (work/(name+".json")).write_bytes(encode(reference))
        inputs[name] = dict(source=snapshot,sha256=checksum,reference=reference,
                            geometry=read_json(DEFINITION)[name]["geometry"])
    (report/"sources.json").write_bytes(encode(inputs))


def launcher(args, config):
    command, env = runtime(args,config)
    must(command[1]==str(ROOT/"worker.py"), "Expected the Python driver")
    command[1] = str(ROOT/"live_call.py")
    # Use the system trust store for the public inputs. No credentials in the child.
    env.update(GDAL_HTTP_TIMEOUT="30",GDAL_HTTP_CONNECTTIMEOUT="20",
               GDAL_HTTP_MAX_RETRY="0",CURL_CA_BUNDLE="/etc/ssl/certs/ca-certificates.crt")
    return command,env


def block(args, stream, name, url, repeats):
    opts = dict(zones=str(args.work/(name+".gpkg")), fields=BANDS, bands=1,cpus=1,
                cache_mib=128,boundary="http-tuned",raster=url,crs="EPSG:4326")
    configs = {k:dict(engine=k,**opts) for k in ENGINES}
    gate = Check(args.work/(name+".json"),BANDS)
    rounds(args,name,1,BOUNDARY,configs,repeats,stream,"secondary",gate=gate)


def options(work, report, bench, library, bindings):
    return SimpleNamespace(work=work,output=report,logs=work/"logs",reference=work,
                           bench=bench,library=library,bindings=bindings,r=work,skv=work,
                           memory_mib=None,cache_mib=128,launcher=launcher)


def measure(work, report, bench, library, bindings, engine):
    from runner_review import full_receipt
    from live_review import announce
    args = options(work,report,bench,library,bindings)
    args.logs.mkdir(exist_ok=True)
    keep = sorted(os.sched_getaffinity(0))
    select_cpus(keep,1)
    inputs = read_json(report/"sources.json")
    processor = next(line.split(":",1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                     if line.startswith("model name"))
    meta = dict(commit=engine,library_sha256=sha(library),cpu_model=processor,cpu_ids=keep[:1],
                scripts={p:sha(ROOT/p) for p in SOURCE},engines=list(ENGINES),cases=list(DESIGN),
                reference={k:sha(work/(k+".json")) for k in DESIGN},python=platform.python_version(),
                cpus=[1],pairs=N,stage="secondary",boundary=BOUNDARY,cache_mib=128,
                registration=sha(ROOT/"registration.json"))
    package = full_receipt(meta)
    meta.update({k:package[k] for k in ("cogzilla","module","source","gdal_lock")})
    (report/"host.json").write_bytes(encode(meta))
    with (report/"trials.jsonl").open("x") as stream:
        for name,spec in DESIGN.items():
            must(head(spec["url"])==inputs[name]["source"],"Changed object before query")
            block(args,stream,name,spec["url"],N)
            must(head(spec["url"])==inputs[name]["source"],"Changed object after query")
    announce(report)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("command",choices=["prepare","measure"])
    p.add_argument("--work",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    args=p.parse_args()
    work, report=args.work.resolve(),args.report.resolve()
    if args.command=="prepare":
        prepare(work,report)
    else:
        measure(work,report,work/"gdal",Path(os.environ["SKARVE_LIBRARY"]),
                Path(os.environ["PYTHONPATH"]),os.environ["ENGINE_SHA"])
