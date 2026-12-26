"""PostGIS Raster via ST_IntersectionFractions, using a local private Unix socket only.

Warm SQL session, embedded tiles and GiST. Geometry is read and streamed on every call.
Start a disposable cluster with postgres.sh. Neither grids nor geometry need extensions
on the client. The vector inputs are already co-registered with the raster.
"""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

from agreement import CASES, MANIFEST, REG, ROOT
from run import emit, sha


# A covered tile has a precomputed sum. Crop boundary tiles to a window
# padded by two cells on all sides. Clipping to the exact bounding box
# drops edge contributions even with touched=true on some of these inputs.
SQL = """
WITH z AS (
  SELECT id, ST_GeomFromWKB(wkb,4326) AS g
  FROM unnest(%s::text[],%s::bytea[]) AS a(id,wkb)
)
SELECT z.id, coalesce(q.total,0)
FROM z
CROSS JOIN LATERAL (
  SELECT sum(CASE
    WHEN ST_Covers(z.g,t.footprint) THEN t.total
    ELSE (
      SELECT sum(x*f)
      FROM (SELECT ST_Clip(t.rast,1,
                      ST_Expand(ST_Envelope(z.g),2*ST_ScaleX(t.rast),-2*ST_ScaleY(t.rast)),
                      true,true) AS window OFFSET 0) w
      CROSS JOIN LATERAL unnest(
        ST_DumpValues(w.window,1,true),
        ST_DumpValues(ST_IntersectionFractions(w.window,z.g),1,true)
      ) AS pixels(x,f)
      WHERE x IS NOT NULL AND f>0
    ) END) AS total
  FROM {table} AS t
  WHERE t.footprint && z.g AND ST_Intersects(t.footprint,z.g)
) q
"""


def connect(cfg):
    sys.path.insert(0,str(cfg["client"]))
    import psycopg
    host = Path(cfg["socket"]).resolve()
    if not host.is_dir() or host.stat().st_uid != os.getuid() or host.stat().st_mode & 0o077:
        raise ValueError("Private Unix socket directory required")
    if psycopg.__version__ != "3.3.11":
        raise RuntimeError("Unexpected client version")
    connection = psycopg.connect(host=str(host),port=55428,dbname="postgres",autocommit=True,
                                 options="-c statement_timeout=175000 -c jit=off -c max_parallel_workers_per_gather=0")
    props = connection.execute("""SELECT current_setting('listen_addresses'),inet_server_addr(),
        current_setting('shared_buffers'),current_setting('server_version'),postgis_lib_version(),
        postgis_geos_version(),postgis_gdal_version()""").fetchone()
    if props[:2] != ("",None) or props[4]!="3.7.1":
        raise RuntimeError("Private PostGIS 3.7.1 required")
    if os.sched_getaffinity(connection.info.backend_pid) != os.sched_getaffinity(0):
        raise RuntimeError("Client and server CPU budgets differ")
    return connection, props[2:]


def sql_for(table):
    if not re.fullmatch("bs_[a-f0-9]{12}_t[0-9]{2,3}_r[123]",table):
        raise ValueError("Unexpected table name")
    return SQL.format(table=table)


def register(args, meta, cpu_ids):
    build = json.loads((args.db_build/"host.json").read_bytes())
    if build["cpu_ids"] != cpu_ids or build["program"] != sha(__file__) or build["holdout"] != meta["holdout"]:
        raise ValueError("Database built on a different configuration")
    if build["replicates"] != REG["secondary"]["compile_reps"] and args.stage != "diagnostic":
        raise ValueError("Diagnostic database")
    configs = {k:int(k.split("-")[1]) for k in args.engines if k.startswith("postgis-")}
    tables = {}
    with (args.db_build/"builds.jsonl").open() as stream:
        rows = list(map(json.loads,stream))
    for engine,tile in configs.items():
        tables[engine] = {}
        for raster in {CASES[c]["raster"] for c in args.cases}:
            row, = (r for r in rows if r["tile"] == tile and r["rep"] == build["replicates"]
                    and r["raster"] == raster)
            if row["sha256"] != MANIFEST["rasters"][raster]["sha256"] or row["status"] != "ok":
                raise ValueError("Database source mismatch")
            tables[engine][raster] = {k:row[k] for k in ("table","fingerprint")}
    args.tables = tables
    meta["tables"] = tables
    meta["scripts"]["postgis.py"] = sha(__file__)
    meta["db_build"] = sha(args.db_build/"builds.jsonl")
    meta["client_sha256"] = sha(args.db_client/"psycopg"/"__init__.py")


def backend(pid):
    # VmHWM includes shared mappings. Never add it to the client VmHWM as
    # a measurement of unique or simultaneous resident memory.
    root = Path("/proc")/str(pid)
    status = (root/"status").read_text().splitlines()
    peak = float(next(line.split()[1] for line in status if line.startswith("VmHWM:")))/1024
    stats = (root/"stat").read_text().rsplit(")",1)[1].split()
    try:
        counters = {line.split(":")[0]:int(line.split()[1]) for line in (root/"io").read_text().splitlines()}
    except OSError:
        counters = {}
    return {"cpu_ms": (int(stats[11])+int(stats[12]))*1000/os.sysconf("SC_CLK_TCK"),"rss_mib":peak,
            "logical_read":counters.get("rchar"),"physical_read":counters.get("read_bytes")}


def fingerprint(conn,table):
    sql_for(table)
    return conn.execute(f"""
        SELECT count(*),md5(string_agg(md5(ST_AsBinary(rast)) || md5(ST_AsBinary(footprint))
                           || coalesce(total::text,'null'),'' ORDER BY rid))
        FROM {table}""").fetchone()


def database_api(cfg):
    import pyogrio
    if cfg["crs"]!="EPSG:4326" or cfg["bands"]!=1 or cfg["fields"]!=["sum"]:
        raise ValueError("Unsupported database input")
    pg = cfg["pg"]
    conn,_ = connect(pg)
    query = sql_for(pg["table"])
    if list(fingerprint(conn,pg["table"])) != pg["fingerprint"]:
        raise ValueError("Raster table changed")
    pid = conn.info.backend_pid

    def run():
        meta,_,wkb,values = pyogrio.raw.read(cfg["zones"],columns=["zone_id"])
        if meta["crs"]!="EPSG:4326":
            raise ValueError("Unexpected geometry CRS")
        rows = conn.execute(query,(values[0].tolist(),wkb.tolist()),prepare=True,binary=True).fetchall()
        return [r[0] for r in rows],[[r[1] for r in rows]],[]

    run.server_counters = lambda:backend(pid)
    return run


def prep(conn, args, name, size, rep):
    raster = MANIFEST["rasters"][name]
    source = args.work/raster["path"]
    if (raster["crs"]!="EPSG:4326" or raster["bands"]!=1 or raster["nodata"] is None
            or sha(source)!=raster["sha256"]):
        raise ValueError("Single-band WGS84 raster with a finite NoData sentinel required")
    table = f'bs_{raster["sha256"][:12]}_t{size}_r{rep}'
    sql_for(table)
    # A new empty cluster per experiment. Do not overwrite any tables.
    command = [args.prefix/"bin/raster2pgsql","-s","4326","-t",f"{size}x{size}","-Y","-c",source,table]
    client = [args.prefix/"bin/psql","-X","-q","-v","ON_ERROR_STOP=1","-h",args.socket,
              "-p","55428","-d","postgres"]
    env = dict(PATH=str(args.prefix/"bin")+":/usr/bin:/bin",LD_LIBRARY_PATH=str(args.prefix/"lib"),
               GDAL_DATA=str(args.prefix/"share/gdal"),PROJ_DATA=str(args.prefix/"share/proj"),
               PROJ_NETWORK="OFF",GDAL_NUM_THREADS="1")
    start = time.perf_counter_ns()
    with subprocess.Popen(command,stdout=subprocess.PIPE,env=env,stderr=subprocess.DEVNULL) as loader:
        subprocess.run(client,env=env,stdin=loader.stdout,check=True,timeout=140)
        loader.stdout.close()
        if loader.wait(timeout=10):
            raise RuntimeError("Raster import failed")
    conn.execute(f"""ALTER TABLE {table}
      ADD COLUMN footprint geometry GENERATED ALWAYS AS (ST_ConvexHull(rast)) STORED,
      ADD COLUMN total double precision GENERATED ALWAYS AS ((ST_SummaryStats(rast,1,true)).sum) STORED""")
    conn.execute(f"CREATE INDEX ON {table} USING gist(footprint)")
    conn.execute(f"VACUUM ANALYZE {table}")
    elapsed = (time.perf_counter_ns()-start)*1e-6
    f = fingerprint(conn,table)
    disk = conn.execute("SELECT pg_total_relation_size(%s::regclass)",(table,)).fetchone()[0]
    return dict(status="ok",cpus=1,rep=rep,raster=name,tile=size,table=table,ms=elapsed,bytes=disk,
                original=raster["bytes"],sha256=raster["sha256"],fingerprint=f)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work","prefix","socket","out","client"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve(),required=True)
    parser.add_argument("--tiles",nargs="+",type=int,choices=(32,64,128,256),default=[64,128])
    parser.add_argument("--cases",nargs="+",choices=CASES,default=["three","boxes","admin"])
    parser.add_argument("--diagnostic",action="store_true")
    args = parser.parse_args()
    ids = sorted(os.sched_getaffinity(0))
    os.sched_setaffinity(0,ids[:1])
    conn, props = connect(vars(args))
    count = 1 if args.diagnostic else REG["secondary"]["compile_reps"]
    args.out.mkdir(exist_ok=True,parents=True)
    with (args.out/"host.json").open("x") as f:
        print(json.dumps(dict(program=sha(__file__),holdout=sha(ROOT/"holdout.json"),cpu_ids=ids,
                              started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                              cpus=[1],replicates=count,tiles=args.tiles,versions=props,
                              loader_sha256=sha(args.prefix/"bin/raster2pgsql"),
                              client_sha256=sha(args.prefix/"bin/psql")),indent=2),file=f)
    with (args.out/"builds.jsonl").open("x") as stream:
        for name in sorted({CASES[c]["raster"] for c in args.cases}):
            for size in args.tiles:
                for i in range(1,count+1):
                    result = prep(conn,args,name,size,i)
                    emit(stream,result)
                    print(name,size,i,result["fingerprint"][0],round(result["ms"],1),flush=True)


if __name__=="__main__":
    main()
