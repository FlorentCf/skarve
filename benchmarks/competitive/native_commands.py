"""Fresh native processes with matched CSV or full-geometry GeoJSON output."""
from __future__ import annotations

import argparse
import csv
import datetime
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

from agreement import CASES, MANIFEST, REG, ROOT
from evidence import expected_order
from run import check_case, emit, sha

CASES_SUM = ["three","thirty","retail","hex","drive","admin","boxes"]
ROSTER = ["skarve", "skarve-skv", "cpp-feature", "cpp-raster", "cpp-parallel",
          "cpp-parallel-small", "gdal-feature", "gdal-raster"]
GEOMETRY_ROSTER = [*ROSTER, "terrio-cli"]
TERRIO_DIGEST = "3ff1fe95b88f5e3509ebb03f59316fb5271de467c0b4fe9d7beb9be905fc3485"


def command(args, engine, name, n, dest):
    key = CASES[name]["raster"]
    raster = args.work / MANIFEST["rasters"][key]["path"]
    zones = args.work/"zones"/f"{name}.gpkg"
    if engine=="skarve-skv":
        raster = args.skv/str(n)/(key+".skv")
    return native_args(args, engine, raster, zones, n, dest, "zone_id", ["sum"], 128)


def native_args(args, engine, raster, zones, n, dest, field, stats, cache):
    features = Path(dest).suffix == ".geojson"
    env = {k:os.environ[k] for k in ("PATH","TMPDIR","LANG","HOME") if k in os.environ}
    env.update(SKARVE_THREADS=str(n), RAYON_NUM_THREADS=str(n), GDAL_NUM_THREADS=str(n),
               GDAL_CACHEMAX=str(cache), PROJ_NETWORK="OFF", OPENBLAS_NUM_THREADS="1",
               OMP_NUM_THREADS=str(n), MKL_NUM_THREADS="1")
    if engine.startswith("skarve"):
        cmd = [args.binary,"zonal-stats",zones,raster,"--stats",",".join(stats),"--include",field,"--output",dest]
    elif engine == "terrio-cli":
        if not features or stats != ["sum"] or field != "zone_id":
            raise ValueError("The Terrio CLI comparison requires matched GeoJSON output")
        cmd = [args.terrio,"zonal-stats",zones,dest,"--raster",raster,"--threads",str(n),
               "--fractional","--stats","sum","--prefix","value"]
    else:
        env.update(GDAL_DATA=str(args.bench/"share/gdal"),PROJ_DATA=str(args.bench/"share/proj"),
                   LD_LIBRARY_PATH=f"{args.bench}/lib:{args.tbb}/lib")
        if engine.startswith("cpp-"):
            strategy = {"cpp-feature":"feature-sequential", "cpp-raster":"raster-sequential",
                        "cpp-parallel":"raster-parallel", "cpp-parallel-small":"raster-parallel"}[engine]
            cmd = [args.exact, "-p", zones, "-r", raster, "-f",field, "--strategy",strategy,
                   "--threads",str(n), "-s",*stats,"-o",dest]
            if engine.endswith("-small"):
                cmd.extend(["--max-cells","1"])
            if features:
                cmd.append("--include-geom")
        else:
            cmd = [args.bench/"bin/gdal", "raster","zonal-stats","--zones",zones,"--pixels","fractional",
                   "--strategy",engine.split("-")[1],"--include-field",field,
                   *(word for stat in stats for word in ("--stat",stat)),
                   *(["--include-geom"] if features else []),
                   "--output-format","GeoJSON" if features else "CSV","--quiet",raster,dest]
    return [str(args.meter), *map(str,cmd)], env


def csv_result(path):
    ids, values = [], []
    with path.open(newline="") as stream:
        read = csv.DictReader(stream)
        if sorted(read.fieldnames or []) != ["sum","zone_id"]:
            raise ValueError(f"Unexpected columns {read.fieldnames}")
        for r in read:
            if None in r or None in r.values():
                raise ValueError("Malformed CSV row")
            ids.append(r["zone_id"])
            values.append(None if r["sum"] == "" else float(r["sum"]))
    return dict(ids=ids, columns=[values])


def polygons(path):
    """Keep polygon rings and vertices. Allow a degenerate one-part MultiPolygon wrapper."""
    import shapely
    data = json.loads(path.read_bytes())
    if data.get("type") != "FeatureCollection" or not data.get("features"):
        raise ValueError("Expected a feature collection")
    if data.get("crs") and data["crs"]["properties"]["name"] not in (
            "EPSG:4326", "urn:ogc:def:crs:OGC:1.3:CRS84", "urn:ogc:def:crs:EPSG::4326"):
        raise ValueError("Unexpected coordinate system")
    props, shapes = {}, {}
    for row in data["features"]:
        values = row["properties"]
        zone = values["zone_id"]
        if row.get("type") != "Feature" or not isinstance(zone,str) or zone in props or not row.get("geometry"):
            raise ValueError("Expected one geometry per zone")
        shape = shapely.geometry.shape(row["geometry"])
        if shape.geom_type not in ("Polygon","MultiPolygon") or shape.is_empty:
            raise ValueError("Expected polygon geometry")
        if shape.geom_type=="MultiPolygon" and len(shape.geoms)==1:
            shape = shape.geoms[0]
        props[zone], shapes[zone] = values,shape
    return props,shapes


def geojson_result(path, engine, expected):
    import shapely
    props, shapes = polygons(path)
    if shapes.keys() != expected.keys() or not shapely.equals_exact(
            [expected[k] for k in shapes],list(shapes.values()),1e-10,normalize=True).all():
        raise ValueError("Feature geometry changed")
    stat = "value_b1_sum" if engine == "terrio-cli" else "sum"
    if any(set(values)!={"zone_id",stat} for values in props.values()):
        raise ValueError("Unexpected output attributes")
    return dict(ids=list(props),columns=[[p[stat] for p in props.values()]])


def once(args, engine, name, n, check, expected=None):
    if expected is not None:
        return measure(args,engine,name,n,command,lambda dest:check.check(geojson_result(dest,engine,expected)),
                       180,geojson=True)
    return measure(args,engine,name,n,command,lambda dest:check.check(csv_result(dest)),180)


def measure(args, engine, name, n, launch, verify, limit, *, geojson=False):
    with tempfile.TemporaryDirectory(dir=args.logs) as work:
        dest = Path(work)/("features.geojson" if geojson else "table.csv")
        cmd, env = launch(args,engine,name,n,dest)
        try:
            proc = subprocess.run(cmd,env=env,capture_output=True,text=True,timeout=limit+5,check=True)
            code, ns, cpu, rss, logical, physical = map(int,proc.stdout.split())
            ms = ns / 1e6
            record = dict(ms=ms,client_ms=ms,time_ms=ms,cpu_ms=cpu/1000,rss_mib=rss/1024,
                          logical_read=logical if logical >= 0 else None, physical_read=physical if physical >= 0 else None)
            if code:
                with (args.logs/f"{engine}.stderr").open("a") as log:
                    print(name,code,proc.stderr,file=log)
                return dict(ok=False,status="timeout" if code == -14 else "failed",
                            error=f"Exit {code}", **record)
            proof = verify(dest)
            record["geojson_bytes" if geojson else "csv_bytes"] = dest.stat().st_size
            return dict(ok=True,status="ok" if proof["valid"] else "invalid",check=proof,**record)
        except subprocess.TimeoutExpired:
            return dict(ok=False,status="timeout",error="Command time limit")
        except (ValueError,TypeError,KeyError,OSError,subprocess.CalledProcessError) as exc:
            with (args.logs/f"{engine}.stderr").open("a") as log:
                print(name,exc,file=log)
            return dict(ok=False,status="failed",error=type(exc).__name__)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work","skv","reference","output","logs","meter","bench","tbb","binary","exact","library"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve(),required=True)
    parser.add_argument("--sha",required=True)
    parser.add_argument("--cpus",type=int,nargs="+",default=[1,4])
    parser.add_argument("--cases",nargs="+",choices=CASES_SUM,default=CASES_SUM)
    parser.add_argument("--diagnostic",action="store_true")
    parser.add_argument("--terrio",type=Path,help="Use the matched GeoJSON roster with this Terrio binary")
    args = parser.parse_args()
    args.output.mkdir(exist_ok=True,parents=True)
    args.logs.mkdir(exist_ok=True,parents=True)
    ids = sorted(os.sched_getaffinity(0))
    pairs = 0 if args.diagnostic else REG["secondary"]["repetitions"]
    meta = dict(commit=args.sha,cpus=args.cpus,cpu_ids=ids,stage="diagnostic" if args.diagnostic else "secondary",
                cases=args.cases,pairs=pairs,boundary="cli",engines=ROSTER,cache_mib=128,
                library_sha256=sha(args.library), binary_sha256=sha(args.binary), exact_sha256=sha(args.exact),
                gdal_sha256=sha(args.bench/"bin/gdal"),meter_sha256=sha(args.meter),program=sha(__file__),
                registration=sha(ROOT/"registration.json"),holdout=sha(ROOT/"holdout.json"),
                reference={name:sha(args.reference/f"{name}.json") for name in args.cases},
                cpu_model=next((x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                               if x.startswith("model name")), None),
                platform=platform.platform(),started=datetime.datetime.now(datetime.timezone.utc).isoformat())
    if args.terrio:
        args.terrio = args.terrio.resolve()
        if sha(args.terrio) != TERRIO_DIGEST:
            parser.error("Expected the pinned Terrio v0.15.0 linux-x86_64 binary")
        meta.update(boundary="cli-geojson",engines=GEOMETRY_ROSTER,terrio_sha256=sha(args.terrio))
    keys = [f"{n}/{CASES[case]['raster']}.skv" for n in args.cpus for case in args.cases]
    meta["indexes"] = {key:sha(args.skv/key) for key in sorted(set(keys))}
    with (args.output/"host.json").open("x") as stream:
        print(json.dumps(meta,indent=2),file=stream)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in args.cases:
            gate = check_case(args,name)
            expected = polygons(args.work/"zones"/f"{name}.geojson")[1] if args.terrio else None
            for n in args.cpus:
                if n < 1 or n > len(ids):
                    parser.error("Unavailable CPU count")
                os.sched_setaffinity(0,ids[:n])
                unavailable = {}
                for i in range(pairs+1):
                    for j,engine in enumerate(expected_order(meta,name,n,i)):
                        result = unavailable.get(engine) or once(args,engine,name,n,gate,expected)
                        emit(stream,dict(workload=name,engine=engine,cpus=n,stage=meta["stage"],boundary=meta["boundary"],
                                         planned=pairs,rep=i,order=j,**result))
                        if i==0:
                            print(name,n,engine,result["status"],str(result.get("error",""))[:90],flush=True)
                            if not result["ok"]:
                                unavailable[engine] = dict(ok=False,status="unavailable",error="Failed warm-up")


if __name__ == "__main__":
    main()
