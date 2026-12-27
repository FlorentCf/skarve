"""Run one workload on one machine using deterministic, interleaved paired rounds."""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import random
import re
import resource
import subprocess
import sys
import time

from agreement import CASES, FIELDS, MANIFEST, REG, ROOT, Check, fields, finite_number
from access import PROXY, BudgetExceeded, in_flight_io, measured_call, read_reply, serve
from operators import EXTRA as OPERATORS
from gdal_burn import BURN, INDEX as BURN_INDEX
from sampling import METHODS as APPROX, PYTHON_METHODS, TERRA
from retile import REPACKED
from zarr_store import ARRAYS, LAYOUTS, READERS

PRIMARY = REG["primary"]
ALL = PRIMARY["targets"] + PRIMARY["comparators"]
R_ENGINES = ("terra", "exactextractr", "terra-grid", "terra-latest", "terra-latest-grid",
             "controlledburn", "gridburn", "cbr", "exactextractr-dev", TERRA)
EXACT_DEV = ("exact-feature-dev", "exact-raster-dev")
EXACT_LOCAL = ("exact-feature-local", "exact-raster-local")
RECTANGLES = ("numpy-direct", "numpy-integral")
DATABASE = ("postgis-32","postgis-64","postgis-128","postgis-256")
SAGA = ("saga-grid","saga-original")
COVERAGE = ("controlledburn-rs", "controlledburn-033", "burnscars", "exactcover")
CARVE = ("skarve-carve","skarve-carve-skv","skarve-rsi")
PRELOAD = ("skarve-preload","skarve-preload-skv")
OGR_ROWS = ("gdal-feature-rows","gdal-raster-rows")
PLANAR = ("geos-grid","duck-spatial")
PREFIX = ("prefix-direct","prefix-map")


def sha(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def emit(stream, row):
    print(json.dumps(row, separators=(",", ":"), allow_nan=False), file=stream, flush=True)


def register_geotrellis(args, meta):
    for driver in ("GeoTile.scala", "env/geo-jvm/pom.xml"):
        meta["scripts"][driver] = sha(ROOT/driver)
    meta["java"] = subprocess.check_output(["java","--version"],text=True).splitlines()[0]
    jars = (args.geotrellis/"classpath").read_text().strip().split(os.pathsep)
    paths = list(map(Path,jars))+list((args.geotrellis/"classes").glob("*.class"))
    meta["jvm_sha256"] = {p.name:sha(p) for p in paths}
    if "GeoTile.class" not in meta["jvm_sha256"] or len(meta["jvm_sha256"]) != len(paths):
        raise ValueError("Missing or ambiguous JVM class files")


def safe(message, args):
    # Avoid recording local paths, worker environments or stack traces in shared output.
    result = str(message)
    for path in (args.work, args.output, args.reference, args.skv, args.bench, args.r, args.library.parent, ROOT):
        result = result.replace(str(path), f"<{path.name}>")
    return re.sub(r"(?:/[^\s'\"]+){2,}", "<path>", result).replace("\n", " ")[:280]


def config(args, engine, name, cpus, boundary):
    job = CASES[name]
    raster = MANIFEST["rasters"][job["raster"]]
    path = args.work / raster["path"]
    if engine in REPACKED or getattr(args,"owned_cog",False):
        path = args.cog / str(cpus) / job["raster"]
        engine = engine.removesuffix("-cog")
    if engine in ("skarve-skv","skarve-carve-skv","skarve-preload-skv"):
        # A two-CPU scaling study may explicitly reuse the four-CPU build.
        path = args.skv / str(args.reuse_index or cpus) / (job["raster"] + ".skv")
    elif engine == "numpy-integral":
        path = args.integral / str(cpus) / f"night-{REG['secondary']['compile_reps']}.npy"
    elif engine == "prefix-map":
        path = args.row_prefix/str(cpus)/f"{path.stem}-{REG['secondary']['compile_reps']}.npy"
    extra = {}
    if getattr(args,"layout",None):
        from zarr_store import location
        path = location(args.store,args.layout)
        extra["layout"] = args.layout
    if engine == "eider":
        extra["eider"] = str(args.eider)
    if engine=="skarve-rsi":
        extra["rsi"] = str(args.rsi/str(cpus)/(job["raster"]+".rsi"))
    if engine=="geos-grid":
        extra["grid_so"] = str(args.geos_grid)
    if engine=="duck-spatial" and (args.duck_spatial/"spatial.duckdb_extension").is_file():
        extra["duck_file"] = str(args.duck_spatial/"spatial.duckdb_extension")
    if engine in DATABASE:
        extra["pg"] = dict(socket=str(args.db_socket),client=str(args.db_client),
                           **args.tables[engine][job["raster"]])
    if engine in SAGA:
        extra.update(saga=str(args.saga),meter=str(args.meter))
    if engine in ("geohalo-npz", BURN_INDEX):
        from operator_builds import destination
        extra["operator"] = str(destination(args.operator_data, cpus, name, engine=engine))
    return dict(engine=engine, raster=str(path), zones=str(args.work / "zones" / f"{name}.gpkg"),
                geojson=str(args.work / "zones" / f"{name}.geojson"), crs=raster["crs"],
                fields=FIELDS[job["stats"]], bands=raster["bands"], cpus=cpus, boundary=boundary,
                cache_mib=args.cache_mib, **extra)


def runtime(args, cfg):
    env = {k: os.environ[k] for k in ("PATH", "HOME", "TMPDIR", "LANG", "NUMBA_CACHE_DIR", "TZ") if k in os.environ}
    cpus = str(cfg["cpus"])
    env.update(PROJ_NETWORK="OFF", OPENBLAS_NUM_THREADS="1", MKL_NUM_THREADS="1", NUMEXPR_NUM_THREADS="1")
    if cfg["boundary"] not in ("default", "http"):
        env.update(SKARVE_THREADS=cpus, GDAL_NUM_THREADS=cpus, OMP_NUM_THREADS=cpus, RAYON_NUM_THREADS=cpus,
                   GDAL_CACHEMAX=str(args.cache_mib), POLARS_MAX_THREADS=cpus, TOKIO_WORKER_THREADS=cpus)
    if cfg["boundary"] == "http-tuned":
        env.update(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR", GDAL_HTTP_MULTIRANGE="YES",
                   CPL_VSIL_CURL_ALLOWED_EXTENSIONS=".tif,.skv", CPL_VSIL_CURL_CHUNK_SIZE="32768")
    engine = cfg["engine"]
    # Exactly the same adapter calls the same Rust entry point. Only the
    # dependency version in this isolated worker's module differs.
    command_cfg = dict(cfg,engine="controlledburn-rs") if engine=="controlledburn-033" else cfg
    payload = json.dumps(command_cfg, separators=(",", ":"))
    if engine in ("geotrellis", "geotrellis-fractional"):
        root = None
        jars = (args.geotrellis/"classpath").read_text().strip()
        command = ["java", f"-XX:ActiveProcessorCount={cpus}", "-Xmx2g", "-Xms64m",
                   f"-Djava.util.concurrent.ForkJoinPool.common.parallelism={max(1,int(cpus)-1)}",
                   "-cp", f"{args.geotrellis}/classes:{jars}", "GeoTile",
                   cfg.get("rule","fractional"), cfg["raster"],cfg["zones"]]
    elif engine in R_ENGINES:
        root = args.r
        command = [str(root/"bin/Rscript"), "--vanilla", str(ROOT/"worker.R"), payload]
    elif engine.startswith(("gdal-", "exact-")) or engine in BURN or engine == "geos-grid":
        root = args.burn_prefix if engine in BURN else args.bench
        command = [str(root/"bin/python"), str(ROOT/"worker.py"), payload]
        if engine in BURN:
            env["GDAL_DRIVER_PATH"] = f"{args.burn_plugin}:{root}/lib/gdalplugins"
    else:
        root = None
        command = [sys.executable, str(ROOT/"worker.py"), payload]
        if engine.startswith("skarve"):
            env["SKARVE_LIBRARY"] = str(args.library)
            env["PYTHONPATH"] = str(args.bindings)
    if root:
        env.update(PROJ_DATA=str(root/"share/proj"), GDAL_DATA=str(root/"share/gdal"),
                   LD_LIBRARY_PATH=str(root/"lib"), PATH=f"{root}/bin:{env['PATH']}")
    if engine.startswith("terra-latest"):
        if not args.r_extra or not (args.r_extra/"terra"/"DESCRIPTION").is_file():
            raise RuntimeError("Missing isolated terra installation")
        env["R_LIBS_USER"] = str(args.r_extra)
        if args.tbb:
            env["LD_LIBRARY_PATH"] += ":" + str(args.tbb/"lib")
    if engine == "controlledburn":
        if not args.burn or not (args.burn/"controlledburn"/"DESCRIPTION").is_file():
            raise RuntimeError("Missing controlledburn installation")
        env["R_LIBS_USER"] = str(args.burn)
    if engine=="gridburn":
        env["R_LIBS_USER"] = str(args.gridburn)
    if engine=="cbr":
        env["R_LIBS_USER"]=str(args.cbr)
    if engine in COVERAGE:
        env["PYTHONPATH"] = str(args.coverage_current if engine=="controlledburn-033" else args.coverage_trials)
    if engine in OPERATORS and engine not in BURN:
        env["PYTHONPATH"] = str(args.operators)
    if engine=="duck-spatial" and "duck_file" not in cfg:
        env["PYTHONPATH"] = str(args.duck_spatial)
    if engine == "eider":
        env["PYTHONPATH"] = str(args.eider/"libs")
    if engine in PYTHON_METHODS:
        command[0] = str(args.sampling / "bin/python")
    if engine == "exactextractr-dev":
        env["R_LIBS_USER"] = str(args.r_dev)
    if engine in EXACT_DEV:
        env["PYTHONPATH"] = str(args.exact_dev)
    if engine in EXACT_LOCAL:
        env["PYTHONPATH"] = str(args.exact_local)
    if "layout" in cfg:
        if cfg["boundary"].startswith("http"):
            env.update(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR")
            env.pop("CPL_VSIL_CURL_ALLOWED_EXTENSIONS",None)
        if engine in ARRAYS:
            packages = [str(args.store/"libs")]
            if engine.startswith("skarve"):
                packages.append(str(args.bindings))
            env["PYTHONPATH"] = os.pathsep.join(packages)
    return command, env


class Process:
    def __init__(self, args, cfg):
        self.args = args
        self.cfg = cfg
        self.child = None
        self.problem = None
        self.log = None

    def close(self):
        if self.child is not None:
            self.child.stdin.close()
            try:
                self.child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.child.kill()
                self.child.wait()
            self.child.stdout.close()
            self.child = None
        if self.log:
            self.log.close()
            self.log = None

    def call(self):
        if self.problem:
            return dict(ok=False, status="unavailable", error=self.problem)
        try:
            return self.read()
        except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as exc:
            self.problem = safe(exc, self.args)
            if self.child is not None and self.child.poll() is None:
                self.child.kill()
            self.close()
            if isinstance(exc, BudgetExceeded):
                return dict(ok=False, status="over-budget", error=self.problem, rss_mib=exc.rss_mib)
            return dict(ok=False, status="timeout" if isinstance(exc, TimeoutError) else "failed",
                        error=self.problem)

    def read(self):
        cfg, args = self.cfg, self.args
        cold = cfg["boundary"] == "cold"
        if cold:
            before = resource.getrusage(resource.RUSAGE_CHILDREN)
        if self.child is None:
            command, env = getattr(args, "launcher", runtime)(args, cfg)
            path = Path(cfg["raster"])
            if not cfg["raster"].startswith("http") and not (path.is_dir() if "layout" in cfg else path.is_file()):
                raise RuntimeError("Missing compiled or direct input")
            self.log = (args.logs / f"{cfg['engine']}.stderr").open("a")
            parent_start = time.perf_counter_ns()
            self.child = subprocess.Popen(command, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                          stderr=self.log, cwd=args.logs)
        else:
            parent_start = time.perf_counter_ns()
        child = self.child
        child.stdin.write(b"run\n")
        child.stdin.flush()
        answer = json.loads(read_reply(child, args.memory_mib))
        if cold and answer.get("ok"):
            for key, value in in_flight_io(child.pid).items():
                answer["query_"+key] = answer.get(key)
                answer[key] = value
        if cold or cfg["boundary"].startswith("http"):
            # Do not let shared process caches or /vsicurl/ avoid the next request.
            self.close()
            if child.returncode:
                raise RuntimeError(f"Nonzero exit after returning data ({child.returncode})")
        client = (time.perf_counter_ns() - parent_start) * 1e-6
        if cold:
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
            answer["query_cpu_ms"] = answer.get("cpu_ms")
            answer["cpu_ms"] = 1000*((after.ru_utime-before.ru_utime)+(after.ru_stime-before.ru_stime))
        if args.memory_mib and answer.get("ok"):
            if not finite_number(answer.get("rss_mib")):
                raise RuntimeError("No RSS measurement")
            if answer["rss_mib"] > args.memory_mib:
                raise BudgetExceeded(answer["rss_mib"], args.memory_mib)
        if answer.get("error"):
            answer["error"] = safe(answer["error"], args)
        answer["client_ms"] = client
        return answer


def check_case(args, name):
    spec = CASES[name]
    raster = MANIFEST["rasters"][spec["raster"]]
    if sha(args.work / raster["path"]) != raster["sha256"]:
        raise ValueError(f"{name} raster differs from frozen input")
    if sha(args.work / "zones" / f"{name}.geojson") != spec["geojson_sha256"]:
        raise ValueError(f"{name} geometry differs from frozen input")
    import geopandas as gpd
    import shapely as sh
    features = json.loads((args.work / "zones" / f"{name}.geojson").read_text())["features"]
    expected = [f["properties"]["zone_id"] for f in features]
    vectors = gpd.read_file(args.work / "zones" / f"{name}.gpkg", layer="zones")
    if (list(vectors.zone_id) != expected or vectors.crs != raster["crs"] or
            not sh.equals_exact(vectors.geometry.values,
                                [sh.geometry.shape(f["geometry"]) for f in features], 0).all()):
        raise ValueError(f"{name} GeoPackage differs from frozen geometry")
    gate = Check(args.reference / (name + ".json"), fields(name))
    if expected != gate.keys:
        raise ValueError(f"{name} reference IDs differ from holdout")
    return gate


def evaluate(reply, gate, boundary):
    data = reply.pop("table", None)
    if not reply.get("ok"):
        reply.setdefault("status", "unsupported" if "unsupported" in reply.get("error", "").lower() else "failed")
        return reply
    if not data or any(not finite_number(reply.get(k)) or reply[k] <= 0 for k in ("ms", "client_ms")):
        return dict(ok=False, status="failed", error="No result or invalid time")
    check = gate.check(data)
    reply.update(status="ok" if check["valid"] else "invalid", check=check)
    if boundary in ("warm-files","bundle","arrivals") and reply.get("open_inputs_after") != 0:
        reply.update(status="invalid", error="Unverified file release or retained input handle")
    reply["time_ms"] = reply["client_ms"] if boundary == "cold" else reply["ms"]
    return reply


def trial(args, name, cpus, boundary, engines, pairs, stream, stage):
    configs = {key:config(args, key, name, cpus, boundary) for key in engines}
    if "sabre" in configs:
        from sabre import serve as serve_query
        root = Path(configs["sabre"]["raster"]).parent
        with serve_query(args.sabre, root, args.logs/"sabre-server.log", cpus) as instance:
            configs["sabre"]["sabre"] = instance
            rounds(args, name, cpus, boundary, configs, pairs, stream, stage)
    elif boundary.startswith("http"):
        files = {Path(c["raster"]).name:Path(c["raster"]) for c in configs.values()}
        layout = bool(getattr(args,"layout",None))
        if layout:
            root, = files.values()
            files = {str(f.relative_to(root.parent)):f for f in root.rglob("*") if f.is_file()}
        with serve(files, args.rtt_ms,suffixes=layout) as server:
            for c in configs.values():
                c["raster"] = server.url_for(Path(c["raster"]).name)
            rounds(args, name, cpus, boundary, configs, pairs, stream, stage, server)
    else:
        rounds(args, name, cpus, boundary, configs, pairs, stream, stage)


def select_cpus(cpu_ids, count):
    """Always select from the original allocation, even after a smaller budget."""
    if not 1 <= count <= len(cpu_ids) or len(set(cpu_ids)) != len(cpu_ids):
        raise ValueError("Invalid CPU allocation or budget")
    allowed = set(cpu_ids[:count])
    os.sched_setaffinity(0, allowed)
    if os.sched_getaffinity(0) != allowed:
        raise RuntimeError("The kernel did not grant the requested CPUs")


def worker_cpus(pid):
    """Snapshot the union of surviving thread affinities after a warm query."""
    observed = set(os.sched_getaffinity(pid))
    for tid in (Path("/proc")/str(pid)/"task").iterdir():
        try:
            observed.update(os.sched_getaffinity(int(tid.name)))
        except ProcessLookupError:
            continue  # This thread exited after enumeration.
    return sorted(observed)


def rounds(args, name, cpus, boundary, configs, pairs, stream, stage, server=None, *, gate=None):
    assigned = sorted(os.sched_getaffinity(0))
    if len(assigned) != cpus:
        raise RuntimeError("Parent affinity disagrees with trial budget")
    if gate is None:
        gate = check_case(args, name)
    workers = {key: Process(args, value) for key,value in configs.items()}
    seed = f"{REG['seed']}/{name}/{boundary}/{cpus}/{stage}"
    print(f"{name} {boundary} {cpus} CPUs, {pairs} measured rounds", flush=True)
    try:
        for i in range(pairs + 1):
            order = list(workers)
            random.Random(f"{seed}/{i}").shuffle(order)
            for pos, engine in enumerate(order):
                worker = workers[engine]
                reply = evaluate(measured_call(worker, server), gate, boundary)
                if boundary in ("warm-files","bundle","arrivals") and reply.get("ok"):
                    observed = worker_cpus(worker.child.pid)
                    reply.update(assigned_cpus=assigned, observed_cpus=observed)
                    if not observed or not set(observed) <= set(assigned):
                        raise RuntimeError("Worker affinity exceeded the trial budget")
                emit(stream, dict(workload=name, cpus=cpus, boundary=boundary, engine=engine,
                                 stage=stage, planned=pairs, rep=i, order=pos, **reply))
                if i == 0:
                    print(" ", engine, reply.get("status"), reply.get("error", "")[:115],
                          str(reply.get("check", {}).get("first") or "")[:129], flush=True)
                if i == 0 and not reply.get("ok"):
                    # An unsupported API or a worker crash should not be retried
                    # 21 times. Keep all planned slots as explicit exclusions.
                    worker.problem = reply.get("error", "warm-up failed")
    finally:
        for worker in workers.values():
            worker.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("work", "reference", "output", "skv", "logs", "bench", "r", "bindings", "library"):
        parser.add_argument("--"+name, type=Path, required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--cases", nargs="+", choices=list(CASES), default=PRIMARY["workloads"])
    parser.add_argument("--cpus", nargs="+", type=int, default=[1, 4])
    parser.add_argument("--engines", nargs="+", default=ALL)
    parser.add_argument("--boundary", default="warm-files")
    parser.add_argument("--stage", choices=("primary","confirmation","secondary","diagnostic"), default="primary")
    parser.add_argument("--owned-cog",action="store_true",help="All methods begin with the same existing COG")
    parser.add_argument("--store",type=Path)
    parser.add_argument("--layout",choices=list(LAYOUTS))
    parser.add_argument("--cache-mib", type=int, default=128)
    parser.add_argument("--memory-mib", type=int, help="Terminate over-budget workers on Linux")
    parser.add_argument("--rtt-ms", type=int, choices=REG["secondary"]["cases"]["loopback_ms"])
    parser.add_argument("--r-extra", type=lambda p:Path(p).resolve(), help="Directory containing current CRAN terra")
    parser.add_argument("--tbb", type=lambda p:Path(p).resolve(), help="Prefix for the optional oneTBB build")
    parser.add_argument("--burn", type=lambda p:Path(p).resolve(), help="Library containing controlledburn")
    parser.add_argument("--gridburn", type=lambda p:Path(p).resolve(), help="Library containing gridburn and libgeos")
    parser.add_argument("--coverage-trials", type=lambda p:Path(p).resolve(), help="Directory of coverage_trials.so")
    parser.add_argument("--coverage-current", type=lambda p:Path(p).resolve(), help="Rebuilt extension using controlledburn 0.3.3")
    parser.add_argument("--cbr", type=lambda p:Path(p).resolve(), help="Separate R library containing cbr")
    parser.add_argument("--integral", type=lambda p:Path(p).resolve(), help="Prefix from rectangles.py")
    parser.add_argument("--sabre", type=lambda p:Path(p).resolve(), help="Local sabre-server binary")
    for key in ("db-build","db-socket","db-client","saga","meter","operators","operator-data",
                "burn-prefix","burn-plugin","geotrellis","rsi","geos-grid","duck-spatial","row-prefix",
                "sampling","r-dev","exact-dev","exact-local","eider","cog"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve())
    parser.add_argument("--reuse-index", type=int, help="Reuse the specified build budget in a secondary study")
    args = parser.parse_args()
    for key in ("work", "reference", "output", "skv", "logs", "bench", "r", "bindings", "library"):
        setattr(args, key, getattr(args, key).resolve())
    args.output.mkdir(parents=True, exist_ok=True)
    args.logs.mkdir(exist_ok=True, parents=True)
    if any(len(set(xs)) != len(xs) for xs in (args.engines, args.cases, args.cpus)):
        parser.error("Repeated engines, cases or budgets")
    if set(args.engines) - set((*ALL, *R_ENGINES, *RECTANGLES, *DATABASE, *SAGA, *COVERAGE, *OPERATORS,
                                *CARVE, *PRELOAD, *OGR_ROWS, *PLANAR, *PREFIX, *PYTHON_METHODS, *EXACT_DEV, *EXACT_LOCAL,
                                "sabre", "geotrellis-fractional","eider","cogzilla-parts",*REPACKED,*ARRAYS)):
        parser.error("Unknown engine")
    if "cogzilla-parts" in args.engines:
        from terrain import CASES as TERRAIN
        if (args.stage not in ("diagnostic","secondary") or args.boundary!="warm-files"
                or set(args.cases)-set(TERRAIN)):
            parser.error("The partitioned control is for the supplemental terrain study only")
    if args.layout or args.store or set(args.engines).intersection(ARRAYS):
        if (not args.layout or not args.store or set(args.engines)-set((*READERS,*ARRAYS)) or
                args.stage not in ("diagnostic","secondary") or args.boundary not in ("warm-files","http","http-tuned")
                or set(args.cases)-{"three","thirty","retail","drive","hex"}):
            parser.error("Use a supported Zarr layout, store, reader and population workload")
    if set(args.engines).intersection((*PRELOAD,*OGR_ROWS)):
        if args.boundary not in ("warm-files","constrained","cold") or args.stage not in ("diagnostic","secondary"):
            parser.error("Import controls require a supplemental file, startup or RSS trial")
    if args.owned_cog:
        from retile import DRIVERS
        if (args.stage not in ("diagnostic","secondary") or not args.cog or args.reuse_index or
                set(args.engines)!=(set(DRIVERS)-{"eider"}|{"skarve-skv"})):
            parser.error("Expected complete existing COG comparison at the same build and query budget")
    if args.owned_cog or set(args.engines).intersection(("eider",*REPACKED)):
        if args.boundary!="warm-files" or set(args.cases)-{"three","thirty","retail","hex","drive","boxes","admin"}:
            parser.error("Repacking study requires original file-to-table single-band sums")
        if set(args.engines).intersection(("eider","eider-cog")) and not args.eider:
            parser.error("Supply the Eider installation")
        if set(args.engines).intersection(REPACKED) and not args.cog:
            parser.error("Supply the retained lossless COGs")
    if set(APPROX).intersection(args.engines):
        if args.boundary != "warm-files" or set(args.cases) - {"three", "thirty", "drive"}:
            parser.error("Sampled coverage study requires the population circles or road catchments")
        if set(PYTHON_METHODS).intersection(args.engines) and not args.sampling:
            parser.error("Use --sampling with a separate environment for regionmask and rio-tiler")
    if set(args.engines).intersection(PREFIX):
        from transfer import CASES as TRANSFER
        if args.boundary!="warm-files" or set(args.cases)-{"three","thirty","retail","drive","hex","admin","boxes",*TRANSFER}:
            parser.error("Row integration requires the single-band warm-files sum subset")
        if "prefix-map" in args.engines and not args.row_prefix:
            parser.error("Specify --row-prefix for prefix-map")
    for engine in set(args.engines).intersection(PLANAR):
        if (not getattr(args,engine.replace("-","_")) or args.boundary!="warm-files" or
                any(fields(name)!=["sum"] for name in args.cases)):
            parser.error(f"Supply --{engine} for single-band warm-files sums")
    if set(args.engines).intersection(CARVE):
        if args.boundary == "persistent":
            if set(args.engines).intersection(CARVE) != {"skarve-rsi"} or set(args.cases)-{"visit","return"}:
                parser.error("Direct and SKV controls already use carve for 25-request sessions")
        elif args.boundary != "prepared" or set(args.cases)-{"three","thirty","retail","drive"}:
            parser.error("Carve paths require prepared Djibouti population sums")
        if "skarve-rsi" in args.engines and not args.rsi:
            parser.error("Provide the original-boundary summary index prefix --rsi")
    if "geotrellis-fractional" in args.engines:
        if (not args.geotrellis or args.boundary!="warm-files" or
                any(fields(name)!=["sum"] for name in args.cases)):
            parser.error("Supply --geotrellis for single-band GeoTrellis file-to-table sums")
    if set(args.engines).intersection(OPERATORS):
        if ((set(args.engines).intersection(OPERATORS)-set(BURN) and not args.operators)
                or args.boundary!="warm-files" or
                any(fields(name)!=["sum"] for name in args.cases)):
            parser.error("Coverage operators require --operators and single-band warm-files sums")
        if set(BURN).intersection(args.engines) and not (args.burn_prefix and args.burn_plugin):
            parser.error("Supply --burn-prefix and --burn-plugin for the GDAL BURN study")
        if set(args.engines).intersection(("geohalo-npz",BURN_INDEX)) and not args.operator_data:
            parser.error("Missing --operator-data for saved coverages")
    if set(args.engines).intersection(COVERAGE):
        if (not args.coverage_trials or args.boundary != "warm-files" or
                any(fields(name) != ["sum"] for name in args.cases)):
            parser.error("Coverage trials require --coverage-trials and single-band warm-files sums")
    if "controlledburn-033" in args.engines and (not args.coverage_current or "controlledburn-rs" not in args.engines):
        parser.error("Keep the original control alongside --coverage-current")
    if "cbr" in args.engines and (not args.cbr or args.boundary!="warm-files" or
                                  any(fields(name)!=["sum"] for name in args.cases)):
        parser.error("Supply --cbr for single-band warm-files sums")
    if set(args.engines).intersection(SAGA):
        if not (args.saga and args.meter and args.boundary=="cold"):
            parser.error("SAGA requires --saga, --meter and a full cold-process comparison")
    if "sabre" in args.engines and (not args.sabre or args.boundary not in ("persistent","resident")):
        parser.error("Sabre requires --sabre and a resident or persistent study")
    if set(args.engines).intersection(DATABASE):
        if (args.cpus != [1] or args.boundary != "database" or
                not all([args.db_build, args.db_socket, args.db_client])):
            parser.error("PostGIS requires 1 CPU, database boundary, --db-build, --db-socket and --db-client")
    if set(args.engines).intersection(RECTANGLES):
        if args.cases != ["boxes"] or args.boundary != "warm-files":
            parser.error("NumPy rectangle methods require warm-files boxes")
        if "numpy-integral" in args.engines and "prefix-map" in args.engines:
            parser.error("Use separate build ledgers for the two cumulative sum designs")
        if "numpy-integral" in args.engines and not args.integral:
            parser.error("Specify --integral for numpy-integral")
    if args.boundary not in ("warm-files","prepared","persistent","cold","default","http","http-tuned",
                             "constrained","resident","database"):
        parser.error("Unknown boundary")
    if args.boundary.startswith("http") != (args.rtt_ms is not None):
        parser.error("Only HTTP studies require explicit --rtt-ms")
    if (args.boundary == "constrained") != (args.memory_mib is not None):
        parser.error("Only constrained studies require explicit --memory-mib")
    if args.memory_mib is not None and (args.memory_mib < 1 or not Path("/proc/self/status").is_file()):
        parser.error("Memory studies require a positive cap and Linux process counters")
    if args.stage in ("primary", "confirmation"):
        if (args.engines != ALL or args.reuse_index or args.boundary != "warm-files" or args.cache_mib != 128
                or set(args.cases) - set(PRIMARY["workloads"]) or set(args.cpus) - {1, 4}):
            parser.error("Primary settings differ from registration")
        if args.stage == "confirmation" and (args.cpus != [4] or set(args.cases) - {"three", "thirty", "retail"}):
            parser.error("Invalid confirmation")
    if not re.fullmatch(r"[a-f0-9]{40}", args.sha):
        parser.error("Supply a full engine commit")
    if (args.work / "holdout.json").read_bytes() != (ROOT / "holdout.json").read_bytes():
        parser.error("Unexpected holdout")
    cpu_ids = sorted(os.sched_getaffinity(0))
    pairs = dict(primary=PRIMARY["repetitions"], confirmation=PRIMARY["extra_pairs"],
                 secondary=REG["secondary"]["repetitions"], diagnostic=0)[args.stage]
    indexes = {}
    if set(args.engines).intersection(("skarve-skv","skarve-carve-skv","skarve-preload-skv")):
        for case in args.cases:
            for n in args.cpus:
                index = Path(config(args, "skarve-skv", case, n, args.boundary)["raster"])
                key = str(index.relative_to(args.skv))
                if key not in indexes:
                    indexes[key] = sha(index) if index.is_file() else None
    cgroup = Path("/sys/fs/cgroup")
    meta = dict(commit=args.sha, library_sha256=sha(args.library), holdout=sha(ROOT / "holdout.json"),
                scripts={p: sha(ROOT / p) for p in ("agreement.py","run.py","worker.py","worker.R","oracle.py","access.py")},
                rtt_ms=args.rtt_ms, memory_mib=args.memory_mib,
                reference={name: sha(args.reference / (name + ".json")) for name in args.cases},
                indexes=indexes, reuse_index=args.reuse_index, python=platform.python_version(),
                limits={p: (cgroup/p).read_text().strip() for p in ("cpu.max", "memory.max") if (cgroup/p).exists()},
                registration=sha(ROOT / "registration.json"), cpu_ids=cpu_ids,
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                platform=platform.platform(), cpu_model=next((x.split(":")[-1].strip()
                for x in Path("/proc/cpuinfo").read_text().splitlines() if x.startswith("model name")), None),
                stage=args.stage, boundary=args.boundary, cases=args.cases, engines=args.engines,
                cpus=args.cpus, pairs=pairs, cache_mib=args.cache_mib)
    if "cogzilla-parts" in args.engines:
        meta["scripts"]["cogzilla_parts.py"] = sha(ROOT/"cogzilla_parts.py")
    if set(APPROX).intersection(args.engines):
        for key in ("sampling.py", "env/sampling.lock", "sparse_trials.py"):
            meta["scripts"][key] = sha(ROOT/key)
    if "exactextractr-dev" in args.engines:
        if not args.r_dev:
            parser.error("Supply --r-dev, the R library containing the development snapshot")
        meta["exactextractr_dev_sha256"] = sha(args.r_dev/"exactextractr/libs/exactextractr.so")
    for flavor, engines in (("dev", EXACT_DEV), ("local", EXACT_LOCAL)):
        if set(engines).intersection(args.engines):
            folder = getattr(args, "exact_" + flavor)
            if not folder:
                parser.error(f"Supply --exact-{flavor}, the parent directory of the exactextract package")
            module, = (folder/"exactextract").glob("_exactextract*.so")
            meta[f"exactextract_{flavor}_sha256"] = sha(module)
    if "skarve-rsi" in args.engines:
        meta["scripts"]["build_index.py"] = sha(ROOT/"build_index.py")
        meta["rsi_indexes"] = {}
        for n in args.cpus:
            for name in {CASES[c]["raster"] for c in args.cases}:
                index = args.rsi/str(n)/(name+".rsi")
                meta["rsi_indexes"][f"{n}/{name}.rsi"] = sha(index) if index.is_file() else None
    if args.boundary.startswith("http"):
        meta["scripts"]["../sota/range_proxy.py"] = sha(PROXY)
    if args.layout:
        from zarr_store import inventory, location
        meta["layout"] = args.layout
        meta["store"] = inventory(location(args.store,args.layout))
        for path in ("zarr_store.py","env/wheels/zarr-http.lock"):
            meta["scripts"][path] = sha(ROOT/path)
    if "geotrellis-fractional" in args.engines:
        register_geotrellis(args, meta)
    if set(args.engines).intersection(PLANAR):
        meta["scripts"]["planar.py"] = sha(ROOT/"planar.py")
    if args.owned_cog or set(args.engines).intersection(("eider",*REPACKED)):
        from retile import register
        register(args, meta)
        if set(args.engines).intersection(("eider","eider-cog")):
            meta["scripts"]["eider_query.py"] = sha(ROOT/"eider_query.py")
    if "geos-grid" in args.engines:
        meta["scripts"]["geos_grid.cpp"] = sha(ROOT/"geos_grid.cpp")
        meta["grid_sha256"] = sha(args.geos_grid)
        meta["libgeos_c_sha256"] = sha(args.bench/"lib/libgeos_c.so")
    if "duck-spatial" in args.engines:
        meta["scripts"]["sparse_trials.py"] = sha(ROOT/"sparse_trials.py")
        direct = args.duck_spatial/"spatial.duckdb_extension"
        if direct.is_file():
            from importlib.util import find_spec
            paths = [Path(find_spec("_duckdb").origin), direct]
        else:
            paths = [*args.duck_spatial.glob("_duckdb*.so"),
                     *args.duck_spatial.glob("duckdb_extension_spatial/extensions/*/spatial.duckdb_extension")]
        if len(paths)!=2:
            parser.error("Use an isolated DuckDB Spatial prefix")
        meta["duck_sha256"] = {p.name:sha(p) for p in paths}
    if set(args.engines).intersection(OPERATORS):
        from operator_builds import register as register_operators
        register_operators(args, meta)
    if set(args.engines).intersection(DATABASE):
        from postgis import register
        register(args, meta, cpu_ids)
    if "sabre" in args.engines:
        meta["sabre_sha256"] = sha(args.sabre)
        for key in ("postgis.py","sabre.py"):
            meta["scripts"][key] = sha(ROOT/key)
    if set(args.engines).intersection(SAGA):
        meta["scripts"]["saga.py"] = sha(ROOT/"saga.py")
        meta["meter_sha256"] = sha(args.meter)
        meta["saga_library_sha256"] = sha(args.saga/"lib/x86_64-linux-gnu/saga/libshapes_grid.so")
        meta["saga_sha256"] = sha(args.saga/"bin/saga_cmd")
    if set(args.engines).intersection(COVERAGE):
        for key in ("sparse_trials.py", "coverage_trials/Cargo.toml", "coverage_trials/Cargo.lock",
                    "coverage_trials/src/lib.rs"):
            meta["scripts"][key] = sha(ROOT/key)
        meta["coverage_sha256"] = sha(args.coverage_trials/"coverage_trials.so")
        if "controlledburn-033" in args.engines:
            for key in ("coverage_current/Cargo.toml","coverage_current/Cargo.lock"):
                meta["scripts"][key]=sha(ROOT/key)
            meta["current_sha256"]=sha(args.coverage_current/"coverage_trials.so")
            if meta["current_sha256"]==meta["coverage_sha256"]:
                parser.error("Using the same library for both Rust versions")
    if "cbr" in args.engines:
        meta["cbr_sha256"]=sha(args.cbr/"cbr/libs/cbr.so")
        meta["scripts"]["burn.R"]=sha(ROOT/"burn.R")
    if set(args.engines).intersection(RECTANGLES):
        meta["scripts"]["rectangles.py"] = sha(ROOT/"rectangles.py")
    if set(args.engines).intersection(PREFIX):
        for key in ("boundary_sum.py","sparse_trials.py","rectangles.py"):
            meta["scripts"][key] = sha(ROOT/key)
    if "prefix-map" in args.engines:
        meta["prefixes"] = {}
        for n in args.cpus:
            for name in args.cases:
                label = f"{n}/{CASES[name]['raster']}"
                if label not in meta["prefixes"]:
                    path = Path(config(args,"prefix-map",name,n,args.boundary)["raster"])
                    meta["prefixes"][label] = dict(sha256=sha(path),meta_sha256=sha(path.with_suffix(".json")))
    if "numpy-integral" in args.engines:
        meta["integrals"] = {}
        for n in args.cpus:
            path = Path(config(args, "numpy-integral", "boxes", n, args.boundary)["raster"])
            meta["integrals"][str(n)] = dict(sha256=sha(path), meta_sha256=sha(path.with_suffix(".json")))
    if any(engine.startswith("terra-latest") for engine in args.engines):
        if not args.r_extra:
            parser.error("Specify the isolated CRAN library")
        meta["terra_current_sha256"] = sha(args.r_extra/"terra/libs/terra.so")
    if "controlledburn" in args.engines:
        if not args.burn:
            parser.error("Specify the isolated controlledburn library")
        meta["controlledburn_sha256"] = sha(args.burn/"controlledburn/libs/controlledburn.so")
        meta["scripts"]["burn.R"] = sha(ROOT/"burn.R")
    if "gridburn" in args.engines:
        if not args.gridburn:
            parser.error("Specify the isolated gridburn library")
        for key in ("gridburn","libgeos"):
            meta[key+"_sha256"] = sha(args.gridburn/key/"libs"/(key+".so"))
        meta["scripts"]["burn.R"] = sha(ROOT/"burn.R")
    with (args.output/"host.json").open("x") as info:
        print(json.dumps(meta, indent=2), file=info)
    with (args.output/"trials.jsonl").open("x") as results:
        for case in args.cases:
            for n in args.cpus:
                if n < 1 or n > len(cpu_ids):
                    parser.error("Unavailable CPU count")
                select_cpus(cpu_ids,n)
                trial(args, case, n, args.boundary, args.engines, pairs, results, args.stage)


if __name__ == "__main__":
    main()
