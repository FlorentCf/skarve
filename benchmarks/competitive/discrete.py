"""Class C and label-map studies. No comparison to fractional Skarve is defined here."""
from __future__ import annotations

import argparse
from collections import defaultdict
import datetime
import json
import os
from pathlib import Path
import platform
import subprocess

from agreement import CASES, REG, ROOT
from evidence import cog_builds, contrast, must, read_json, rows, summarize, validate
from inference import crossover
from retile import PIXEL_SETTINGS
from run import config, register_geotrellis, rounds, runtime, sha

COMMANDS = ["grass-label","whitebox-label"]
LABELS = ["numpy-label","xrspatial","flox","dask-flox","duck-group",*COMMANDS]
DIRECT = ["rasterio","rasterstats","gdal-feature","gdal-raster","sedonadb","julia","geotrellis"]
JVM = {"sedona-spark":("sedona","SedonaBatch"), "raptor":("raptor","RaptorBatch")}
FLAT = ("sedonadb-flat","rasterio-flat","raptor-flat")
ROSTERS = dict(center=[*DIRECT,"terrio-center","numpy-rasterize",*LABELS,*JVM,*FLAT],
               touch=[*DIRECT,"duck-raster","sedona-spark"],hybrid=["qgis","qgis4"])
SEMANTICS = dict(center="Pixel center",touch="All touched",hybrid="QGIS center / fractional fallback")


def register_jvm(meta, base, names):
    meta["java"] = subprocess.check_output(["java","--version"],text=True).splitlines()[0]
    meta["scripts"]["env/Batch.java"] = sha(ROOT/"env/Batch.java")
    meta["jvm_classes"] = {}
    for engine in sorted(names):
        project, main = JVM[engine]
        artifact = base/project
        for key in ("pom.xml","jars.json",main+".java"):
            path = "env/"+project+"/"+key
            meta["scripts"][path] = sha(ROOT/path)
        paths = (artifact/"classpath").read_text().strip().split(os.pathsep)
        actual = {p.name:sha(p) for p in map(Path,paths)}
        must(len(actual)==len(paths) and actual==read_json(ROOT/"env"/project/"jars.json"),
             f"Different {engine} classpath")
        compiled = {p.name:sha(p) for p in (artifact/"classes").glob("*.class")}
        must(main+".class" in compiled and "Batch.class" in compiled,"Missing adapter")
        meta["jvm_classes"][engine] = compiled


def launch(args,cfg):
    command, env = runtime(args,cfg)
    engine = cfg["engine"]
    if engine in JVM:
        project, main = JVM[engine]
        prefix = args.jvm/project
        jars = (prefix/"classpath").read_text().strip()
        env["SPARK_LOCAL_IP"] = "127.0.0.1"
        opens = ["--add-opens=java.base/"+p+"=ALL-UNNAMED"
                 for p in ("sun.nio.ch","java.nio","java.lang","java.util")]
        command = ["java",f"-XX:ActiveProcessorCount={cfg['cpus']}","-Xmx2g","-Xms64m",
                   "-Djava.awt.headless=true",f"-Djava.io.tmpdir={args.logs}",*opens,
                   "-cp",f"{prefix}/classes:{jars}",main,cfg["rule"],cfg["raster"],cfg["zones"],str(cfg["cpus"])]
    elif engine in ("qgis","qgis4"):
        home = args.logs/engine
        home.mkdir(mode=0o700,parents=True,exist_ok=True)
        env.update(QT_QPA_PLATFORM="offscreen",XDG_RUNTIME_DIR=str(home),HOME=str(home))
        command[0] = "/usr/bin/python3"
        if engine=="qgis4":
            prefix = args.qgis
            command[0] = str(prefix/"bin/python3")
            env.update(CONDA_PREFIX=str(prefix), PATH=f"{prefix}/bin:{env['PATH']}",
                       LD_LIBRARY_PATH=str(prefix/"lib"), QGIS_PREFIX_PATH=str(prefix),
                       QT_PLUGIN_PATH=f"{prefix}/lib/qt6/plugins:{prefix}/plugins",
                       PYTHONPATH=f"{prefix}/share/qgis/python:{prefix}/share/qgis/python/plugins",
                       GDAL_DATA=str(prefix/"share/gdal"), PROJ_DATA=str(prefix/"share/proj"))
    elif engine=="sedonadb" and args.geoarrow:
        env["PYTHONPATH"] = str(args.geoarrow)
    elif engine=="julia":
        command = [str(args.julia), "--startup-file=no", "--threads="+str(cfg["cpus"])+",0",
                   "--project="+str(args.julia_project), str(ROOT/"rasters.jl"),
                   cfg["rule"], cfg["raster"], cfg["zones"]]
        if "JULIA_DEPOT_PATH" in os.environ:
            env["JULIA_DEPOT_PATH"] = os.environ["JULIA_DEPOT_PATH"]
    return command,env


def checked_costs(meta,folder):
    selected = set(meta["engines"]) & set(LABELS)
    if not selected:
        return {}
    host = read_json(folder/"host.json")
    for key in ("cpu_ids","holdout","cpus"):
        must(meta[key]==host[key],f"Label builds have different {key}")
    must(meta["scripts"]["labels.py"]==host["program"],"Label generation changed")
    records = list(rows(folder/"builds.jsonl"))
    result = {}
    for case in meta["cases"]:
        group = sorted([r for r in records if r["case"]==case],key=lambda r:r["rep"])
        must([r["rep"] for r in group]==list(range(1,REG["secondary"]["compile_reps"]+1))
             and all(r["status"]=="ok" and r["cpus"]==meta["cpus"][0] for r in group),"Missing label builds")
        last = group[-1]
        for key in ("sha256","meta_sha256"):
            must(last[key]==meta["labels"][case][key],"Labels differ from the timed build")
        result[case] = dict(bytes=last["bytes"],original=last["original"],costs=[r["ms"] for r in group])
    return result


def analyze_discrete(folder,meta=None,build=None):
    if meta is None:
        meta = read_json(folder/"host.json")
    validate(meta)
    must(meta["category"]=="discrete" and meta["stage"]=="secondary","Wrong category")
    rule = meta["rule"]
    must(meta["boundary"]=="discrete-"+rule and set(meta["engines"])<=set(ROSTERS[rule]),
         "Incompatible operations")
    must(set(meta["cases"])<=set(REG["secondary"]["cases"]["label_map"]),"Unknown discrete case")
    indexed = checked_costs(meta,build) if build else {}
    copies = (cog_builds(build,meta,repacked=FLAT,settings=PIXEL_SETTINGS)
              if build and "cog_files" in meta else {})
    records = defaultdict(list)
    for row in rows(folder/"trials.jsonl"):
        key = row["workload"],row["cpus"],row["engine"]
        must(all(k in meta[field] for k,field in zip(key,("cases","cpus","engines"))),"Unscheduled record")
        records[key].append(row)
    report = dict(name=folder.name,commit=None,rule=rule,cells=[],cases=[],pairs=[],costs=[],confirmation=[])
    for name in meta["cases"]:
        for cpu in meta["cpus"]:
            group = {}
            for engine in meta["engines"]:
                key = name,cpu,engine
                item,times = summarize(folder.name,meta,*key,records[key])
                item.update(semantics=SEMANTICS[rule],index=engine in LABELS or engine in FLAT,stage="discrete")
                report["cells"].append(item)
                group[engine] = (item,times)
            direct = [k for k in group if not group[k][0]["index"] and group[k][1]]
            if not direct:
                continue
            anchor = "rasterio" if "rasterio" in group else direct[0]
            fastest = min(direct,key=lambda k:group[k][0]["ms"])
            for engine in group:
                if engine!=anchor:
                    report["pairs"].append(contrast(group[anchor],group[engine],"discrete"))
                b = (copies[engine][cpu,CASES[name]["raster"]] if engine in copies else
                     indexed.get(name) if engine in LABELS else None)
                if b and group[engine][1]:
                    scope = ("lossless tiled TIFF, metadata tags omitted" if engine in copies else
                             "one label map, original bytes refer to source polygons")
                    standard = engine.removesuffix("-flat") if engine in copies else "numpy-rasterize"
                    for baseline in dict.fromkeys([standard,fastest]):
                        if baseline not in direct:
                            continue
                        report["costs"].append(dict(series=folder.name,stage="discrete",case=name,cpus=cpu,
                            target=engine,alternative=baseline,boundary=meta["boundary"],bytes=b["bytes"],
                            original=b["original"],cost_scope=scope,
                            **crossover(b["costs"],group[engine][1],group[baseline][1])))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("work","output","logs","reference"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve(),required=True)
    for key in ("bench","geoarrow","labels","build","qgis","grass","whitebox","meter",
                "julia","julia-project","geotrellis","jvm","flat"):
        parser.add_argument("--"+key,type=lambda p:Path(p).resolve())
    parser.add_argument("--cpus",type=int,default=4)
    parser.add_argument("--rule",choices=ROSTERS,required=True)
    cases = REG["secondary"]["cases"]["label_map"]
    parser.add_argument("--cases",nargs="+",choices=cases,default=cases)
    parser.add_argument("--engines",nargs="+")
    parser.add_argument("--diagnostic",action="store_true")
    args = parser.parse_args()
    args.reference = args.reference/args.rule
    args.engines = args.engines or [k for k in ROSTERS[args.rule] if k not in ("julia","geotrellis",*JVM,*FLAT)]
    extra = {k.removesuffix("-flat") for k in args.engines} & set(JVM)
    if extra and not args.jvm:
        parser.error("Provide --jvm for Sedona or Raptor")
    flat = set(args.engines)&set(FLAT)
    if flat and (not args.flat or not args.build or set(args.engines)&set(LABELS)):
        parser.error("Supply --flat and its separate --build, without label maps")
    if "geotrellis" in args.engines and not args.geotrellis:
        parser.error("Provide --geotrellis for the JVM worker")
    if "julia" in args.engines and not (args.julia and args.julia_project):
        parser.error("Provide --julia and --julia-project for the Julia worker")
    if set(args.engines)-set(ROSTERS[args.rule]):
        parser.error("Different definition")
    if "qgis4" in args.engines and not args.qgis:
        parser.error("Supply --qgis with a QGIS 4 prefix, or select --engines qgis for Debian only")
    for engine in set(args.engines).intersection(COMMANDS):
        prefix = engine.split("-")[0]
        if not (args.meter and getattr(args,prefix)):
            parser.error(f"Supply --meter and --{prefix} for {engine}")
    if len(set(args.engines))!=len(args.engines) or len(set(args.cases))!=len(args.cases):
        parser.error("Duplicate case or engine")
    indexed = set(args.engines)&set(LABELS)
    if indexed and not (args.labels and args.build):
        parser.error("Supply verified label maps and their construction records")
    if not args.bench and any(k.startswith("gdal-") for k in args.engines):
        parser.error("Pass --bench with a GDAL Python prefix")
    ids = sorted(os.sched_getaffinity(0))
    n = args.cpus
    if not 1<=n<=len(ids):
        parser.error("Invalid CPU count")
    for directory in (args.output,args.logs):
        directory.mkdir(parents=True,exist_ok=True)
    args.r = args.skv = args.library = args.work
    args.bench = args.bench or args.work
    args.cache_mib = 128
    args.memory_mib = None
    args.launcher = launch
    stage = "diagnostic" if args.diagnostic else "secondary"
    boundary = "discrete-"+args.rule
    pairs = 0 if args.diagnostic else REG["secondary"]["repetitions"]
    scripts = ["worker.py","run.py","agreement.py","discrete_api.py","discrete.py","discrete_reference.py","labels.py"]
    meta = dict(category="discrete",cpus=[n],cpu_ids=ids,rule=args.rule,engines=args.engines,cases=args.cases,
                stage=stage,boundary=boundary,pairs=pairs,cache_mib=args.cache_mib,platform=platform.platform(),
                reference={c:sha(args.reference/f"{c}.json") for c in args.cases},python=platform.python_version(),
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                cpu_model=next((x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                                if x.startswith("model name")),None),
                scripts={p:sha(ROOT/p) for p in scripts},registration=sha(ROOT/"registration.json"),
                holdout=sha(ROOT/"holdout.json"))
    if "julia" in args.engines:
        meta["scripts"]["rasters.jl"] = sha(ROOT/"rasters.jl")
        for key in ("Project.toml","Manifest.toml"):
            meta["scripts"]["env/julia/"+key] = sha(args.julia_project/key)
    if "geotrellis" in args.engines:
        register_geotrellis(args,meta)
    if extra:
        register_jvm(meta,args.jvm,extra)
    if flat:
        meta["scripts"]["retile.py"] = sha(ROOT/"retile.py")
        meta["cog_files"] = {f"{n}/{grid}":sha(args.flat/str(n)/grid)
                             for grid in {CASES[c]["raster"] for c in args.cases}}
        cog_builds(args.build,meta,repacked=FLAT,settings=PIXEL_SETTINGS)
    if indexed.intersection(COMMANDS):
        meta["scripts"]["label_commands.py"] = sha(ROOT/"label_commands.py")
        meta["scripts"]["cli_meter.c"] = sha(ROOT/"cli_meter.c")
        meta["meter_sha256"] = sha(args.meter)
    if "grass-label" in indexed:
        meta["grass_sha256"] = sha(args.grass/"lib/grass86/bin/r.univar")
    if "whitebox-label" in indexed:
        meta["whitebox_sha256"] = sha(args.whitebox)
    if indexed:
        meta["labels"] = {}
        for case in args.cases:
            path = args.labels/f"{case}-{REG['secondary']['compile_reps']}.tif"
            meta["labels"][case] = dict(sha256=sha(path),meta_sha256=sha(path.with_suffix(".json")))
        checked_costs(meta,args.build)
    with (args.output/"host.json").open("x") as f:
        print(json.dumps(meta,indent=2),file=f)
    os.sched_setaffinity(0,ids[:n])
    with (args.output/"trials.jsonl").open("x") as f:
        for case in args.cases:
            jobs = {}
            for key in args.engines:
                cfg = config(args,key,case,n,boundary)
                cfg["rule"] = args.rule
                if key in FLAT:
                    cfg["engine"] = key.removesuffix("-flat")
                    cfg["raster"] = str(args.flat/str(n)/CASES[case]["raster"])
                if key in LABELS:
                    cfg["labels"] = str(args.labels/f"{case}-{REG['secondary']['compile_reps']}.tif")
                if key in COMMANDS:
                    prefix = key.split("-")[0]
                    cfg["meter"] = str(args.meter)
                    cfg[prefix] = str(getattr(args,prefix))
                jobs[key] = cfg
            rounds(args,case,n,boundary,jobs,pairs,f,stage)


if __name__=="__main__":
    main()
