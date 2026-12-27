"""Additional compiled statistics, kept separate from the registered sum comparisons."""
from __future__ import annotations

import argparse
import datetime
import json
import os
from pathlib import Path
import platform
import re
from statistics import median

from agreement import CASES, MANIFEST, REG, ROOT, Check, finite_number

CODES = [1,2,3,5,6,7,8,9,10,11,12,16,18,20,21,23,24,25,26,27,29,41,44]
COLUMNS = {
    "moments": ["mean","variance","stdev"],
    "classes": ["majority","minority","variety"],
    "shares": [f"frac_{code}" for code in CODES],
    "weighted": ["weighted_sum","weighted_mean"],
}
REQUESTS = {
    "moments": ("three","thirty","retail","drive","admin","coast","landsat"),
    "classes": ("cover",),
    "shares": ("cover",),
    "weighted": ("admin","boxes"),
}
ROSTER = ["skarve","skarve-skv","exact-feature","exact-raster","gdal-feature","gdal-raster",
          "exactextractr","terrio"]
RECEIPT = ROOT/"data/definitions/higher.json"


def request(profile, source):
    a = CASES[source]
    raster = "night.tif" if profile == "weighted" else a["raster"]
    name = a["label"]
    if profile == "weighted":
        name = f"Rwanda night lights, building weights, {a['count']:,} " + (
            "reporting areas" if source == "admin" else "rectangles")
    if profile in ("shares","classes"):
        name = "São Miguel coastal districts, Corine land cover"
    bands = MANIFEST["rasters"][raster]["bands"]
    return dict(count=a["count"], raster=raster, profile=profile, source=source,
                width=len(COLUMNS[profile])*bands, bands=bands, mode=a["mode"], label=name)


DESIGN = {f"{p}_{s}":request(p,s) for p,zones in REQUESTS.items() for s in zones}


def verify(meta):
    """Check all reference keys and the shared input, including preparation outside the clocks."""
    receipt = json.loads(RECEIPT.read_bytes())
    if (meta["category"]!="higher" or meta["engines"] != ROSTER or meta["cases"] != list(DESIGN)
            or meta["boundary"]!="warm-files" or meta["stage"]!="secondary" or meta["cpus"] != [1,4]
            or meta["cache_mib"] != 128 or meta.get("reuse_index") or receipt["design"] != DESIGN
            or meta["reference"] != {k:v["sha256"] for k,v in receipt["cases"].items()}
            or set(meta["reference"]) != set(DESIGN)):
        raise ValueError("Additional statistic design, inputs or answers changed")
    preparations = meta["weights"]
    if (len(preparations) != REG["secondary"]["compile_reps"]
            or any(t["file"] != receipt["weight"] or t["cpus"]!=1 or t["rep"]!=i
                   or any(not finite_number(t[k]) or t[k]<=0 for k in ("ms","cpu_ms"))
                   for i,t in enumerate(preparations,1))):
        raise ValueError("Missing or different shared weight preparation")
    return median(t["ms"] for t in preparations)


def configure(args, engine, name, cpus):
    from run import config
    spec = DESIGN[name]
    profile = spec["profile"]
    # Reuse the exact files and geometry readers of the sum study.
    cfg = config(args,engine,spec["source"],cpus,"warm-files")
    if profile == "weighted":
        cfg.update(raster=config(args,engine,"boxes",cpus,"warm-files")["raster"],
                   weight=str(args.higher/"weights.tif"))
    cfg.update(metrics_profile=profile, fields=COLUMNS[profile], bands=spec["bands"])
    return cfg


def main(args):
    from run import check_case, rounds, select_cpus, sha
    from higher_oracle import make_weight
    diagnostic = args.stage == "diagnostic"
    if not diagnostic and (args.cpus != [1,4] or args.cases != list(DESIGN) or args.engines != ROSTER):
        raise ValueError("Use full roster, both budgets and all workloads")
    if (not re.fullmatch(r"[a-f0-9]{40}",args.sha)
            or sha(args.work/"holdout.json") != sha(ROOT/"holdout.json")):
        raise ValueError("Missing full engine SHA or unexpected holdout")
    args.cache_mib, args.memory_mib, args.reuse_index = 128,None,None
    args.logs.mkdir(exist_ok=True,parents=True)
    args.output.mkdir(exist_ok=True,parents=True)
    cpus = sorted(os.sched_getaffinity(0))
    preparation = []
    try:
        # Use the same one-core conversion for all competing settings and both budgets.
        os.sched_setaffinity(0,[cpus[0]])
        for i in range(1, REG["secondary"]["compile_reps"]+1):
            preparation.append(dict(rep=i,cpus=1,**make_weight(args.work,args.higher)))
    finally:
        os.sched_setaffinity(0,cpus)
    indexes = {}
    for spec in DESIGN.values():
        for cpu in args.cpus:
            key = f"{cpu}/{spec['raster']}.skv"
            if key not in indexes:
                indexes[key] = sha(args.skv/key)
    scripts = ["higher.py","higher_api.py","higher_oracle.py","run.py","worker.py","worker.R",
               "agreement.py","access.py","oracle.py","data/definitions/higher.json"]
    pairs = 0 if diagnostic else REG["secondary"]["repetitions"]
    meta = dict(category="higher", commit=args.sha, library_sha256=sha(args.library),
                holdout=sha(ROOT/"holdout.json"), registration=sha(ROOT/"registration.json"),
                scripts={p:sha(ROOT/p) for p in scripts}, weights=preparation, cpu_ids=cpus, indexes=indexes,
                reference={name:sha(args.higher/"ref"/(name+".json")) for name in DESIGN},
                started=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                platform=platform.platform(), python=platform.python_version(),
                cpu_model=next((x.split(":")[-1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                                if x.startswith("model name")), None),
                stage=args.stage, boundary="warm-files", cases=args.cases, engines=args.engines,
                cpus=args.cpus, pairs=pairs, cache_mib=args.cache_mib)
    if not diagnostic:
        verify(meta)
    with (args.output/"host.json").open("x") as stream:
        json.dump(meta,stream,indent=2)
        print(file=stream)
    with (args.output/"trials.jsonl").open("x") as stream:
        for name in args.cases:
            spec = DESIGN[name]
            original = check_case(args,spec["source"])
            gate = Check(args.higher/"ref"/(name+".json"), COLUMNS[spec["profile"]]*spec["bands"])
            if gate.keys != original.keys:
                raise ValueError("New answer key and original zones differ")
            for n in args.cpus:
                select_cpus(cpus,n)
                configs = {k:configure(args,k,name,n) for k in args.engines}
                rounds(args,name,n,"warm-files",configs,pairs,stream,args.stage,gate=gate)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","output","skv","higher","logs","bench","r","bindings","library"):
        p.add_argument("--"+key,type=Path,required=True)
    p.add_argument("--sha",required=True)
    p.add_argument("--cases",nargs="+",choices=list(DESIGN),default=list(DESIGN))
    p.add_argument("--engines",nargs="+",choices=ROSTER,default=ROSTER)
    p.add_argument("--stage",choices=["secondary","diagnostic"],default="secondary")
    p.add_argument("--cpus",nargs="+",type=int,default=[1,4])
    main(p.parse_args())
