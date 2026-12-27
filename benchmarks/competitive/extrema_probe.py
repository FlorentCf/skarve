"""Apply the five-field gate to the seven primary one-band sums, outside timing."""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path

from agreement import CASES, FIELDS, MANIFEST, Check, REG, ROOT, finite_number
from edge_values import observe
from evidence import must, read_json
from run import ALL, check_case, config, sha

NAMES = [name for name in REG["primary"]["workloads"] if CASES[name]["stats"]=="sum"]
METHODS = [s for s in ALL if s!="terra"]+["terra-latest-grid"]
OPS = FIELDS["standard5"]


def analyze(ref,table,notes):
    result = ref.check(table)
    must("slots" in result, "Invalid extended table")
    index = {z:i for i,z in enumerate(table["ids"])}
    changes = []
    difference = Counter()
    for zone,expected in zip(ref.keys,ref.expects,strict=True):
        for j,(op,old) in enumerate(zip(OPS,expected,strict=True)):
            v = table["columns"][j][index[zone]]
            if old==v or (op=="sum" and v is None and expected[1]==0):
                continue
            if (not finite_number(old) or not finite_number(v) or op in ("min","max")
                  or abs(v-old)>1e-5*max(1,abs(old)) or (op=="count" and ((v<=0)!=(old<=0) or v<0))):
                difference[op]+=1
                changes.append([zone,1,op,old,v])
    must(len(changes)==result["mismatches"],"Mismatch counts disagree")
    return dict(check=result,nonfinite=dict(Counter(field+" "+v for _,field,v in notes)),
                differences=dict(difference),examples=changes[:20])


def run(args):
    args.reuse_index,args.cache_mib = None,128
    results=dict(library=sha(args.library),indexes={},operations=OPS,cases={})
    ref_manifest=read_json(ROOT/"data/definitions/planar.json")
    for name in NAMES:
        spec=CASES[name]
        ref=args.reference/f"{name}.json"
        raster=MANIFEST["rasters"][spec["raster"]]
        must(raster["bands"]==1 and sha(ref)==ref_manifest[name]["sha256"],"Changed input")
        check_case(args,name)
        results["indexes"][spec["raster"]]=sha(args.skv/"1"/(spec["raster"]+".skv"))
        check=Check(ref,OPS)
        group=results["cases"][name]={}
        for method in METHODS:
            cfg=config(args,method,name,1,"warm-files")
            cfg["fields"]=OPS
            table,notes=observe(args,cfg)
            group[method]=analyze(check,table,notes)
            print(name,method,group[method]["differences"],flush=True)
    with args.output.open("x") as out:
        json.dump(results,out,indent=2,allow_nan=False)
        out.write("\n")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for key in ("work","reference","skv","output","bench","r","r-extra","tbb","library","bindings"):
        p.add_argument("--"+key,type=Path,required=True)
    run(p.parse_args())
