"""Recompute the cost controls from matched operation clocks and a separate empty-answer contract."""
from collections import defaultdict
from itertools import product
from statistics import median

import design
import factors as f
from agreement import CASES, MANIFEST
from audit import HEX
from contract import HERE
from evidence import must, read_json
from gate_review import authenticate
import inference
from tables import grid, number, span


def validate(meta,row,name,cpu):
    spec=CASES[name]
    raster=MANIFEST["rasters"][spec["raster"]]
    ref=read_json(HERE.parent/"data/definitions/planar.json")[name]["sha256"]
    must((row["case"],row["cpus"])==(name,cpu) and row["assigned"]==row["observed"]==meta["cpu_ids"][:cpu]
         and row["mapped"] and row["open_after"]==0 and row["setup_ns"]>0 and row["open_ns"]>0,
         "Wrong labels, affinity, source ownership or engine")
    must(row["source"]==raster["sha256"] and row["reference"]==ref and row["geometry"]==spec["geojson_sha256"]
         and HEX.fullmatch(row["array"]) and HEX.fullmatch(row["zones"]) and
         row["shape"]==[raster["rows"],raster["cols"]] and row["dtype"]==raster["dtype"]=="float32"
         and row["nodata"]==raster["nodata"] and raster["crs"]=="EPSG:4326",
         "Unverified inputs")
    t=row["transform"]
    must(row["shifted"]==[*t[:3],t[3]+12,*t[4:]] and
         row["raster"][1]+12>row["bounds"][3] and row["raster"][3]+12<90,
         "Outside control still intersects")
    order=((i,k,op,source) for i in range(f.ROUNDS+1) for k,(op,source) in enumerate(f.order(name,cpu,i)))
    by=defaultdict(list)
    for (i,k,op,source),r in zip(order,row["trials"],strict=True):
        must((i,k,op,source)==(r["rep"],r["position"],r["op"],r["source"]),"Changed shuffle")
        by[op,source].append(r)
        if not r["valid"]:
            continue
        must(r["slots"]==spec["count"] and HEX.fullmatch(r["answer_sha256"]) and
             r["ns"]>0 and r["cpu_ns"]>0,"Invalid operation")
        if source=="outside":
            must(r["nonzero"]==0 and not r.get("touching"),"Nonempty shifted result")
        else:
            must(r["mismatches"]==r["null_mismatches"]==0 and 0<=r["max_scaled"]<=1e-5,
                 "Mismatched sums")
        if op=="construct":
            must(r["ns"]>r["setup_ns"]>=r["native_ms"]*1e6>0 and r["retained"]>0 and
                 (source=="outside" or r["touching"]>0),"Unaccounted plan build")
    must(len(by)==9 and all(len(batch)==14 for batch in by.values()),"Wrong exposure count")
    return by


def score():
    meta,raw=authenticate("next-factors")
    cells=[]
    cases=list(product(f.CASES,f.BUDGETS))
    samples={}
    for (name,cpu),block in zip(cases,raw["observations"],strict=True):
        groups=validate(meta,block,name,cpu)
        for key in ("source","geometry","zones","reference","array","transform","bounds"):
            must(samples.setdefault((name,key),block[key])==block[key],"Changed controls across CPU budgets")
        for op,controls in f.STEPS.items():
            for source in controls:
                trial=groups[op,source]
                bad=[r for r in trial if not r["valid"]]
                row=dict(case=name,cpus=cpu,op=op,source=source,eligible=not bad,run=meta["run"],
                         vertices=CASES[name]["vertices"],features=CASES[name]["count"])
                cells.append(row)
                if bad:
                    row.update(excluded=bad[0])
                    continue
                actual=trial[1:]
                row.update(n=len(actual),ms=median(r["ns"] for r in actual)/1e6,
                           cpu_ms=median(r["cpu_ns"] for r in actual)/1e6,
                           answers=len({r["answer_sha256"] for r in trial}))
                if op=="construct":
                    row.update(setup_ms=median(r["setup_ns"] for r in actual)/1e6,
                               native_ms=median(r["native_ms"] for r in actual),
                               native_fraction=median(r["native_ms"]*1e6/r["setup_ns"] for r in actual),
                               apply_close_ms=median(r["ns"]-r["setup_ns"] for r in actual)/1e6,
                               retained_bytes=median(r["retained"] for r in actual),
                               touching=median(r["touching"] for r in actual))
                if op=="reuse":
                    row.update(prepaid_plan_ms=block["setup_ns"]/1e6)
                    if source=="open":
                        row.update(prepaid_open_ms=block["open_ns"]/1e6)
                if source=="tiff":
                    continue
                baseline="array" if source=="outside" else "tiff"
                reference=groups[op,baseline]
                if not all(r["valid"] for r in reference):
                    continue
                paired=list(zip(actual,reference[1:],strict=True))
                shares=[a["ns"]/b["ns"] for a,b in paired]
                row.update(relative_to=baseline,time_share=median(shares),
                           share_pointwise=inference.bounds(shares,.05),
                           saved_ms=median(b["ns"]-a["ns"] for a,b in paired)/1e6)
                if op=="construct":
                    row["native_share"]=median(a["native_ms"]/b["native_ms"] for a,b in paired)
    return cells


def report(rows):
    lines=["# How much work remains without TIFF decoding?",
           "[Follow-up specification](FACTORS.md) · [Operation clocks and shares](export/factors.csv) · "
           "[All observations](public/next-factors) · [Competitive results](TARGETS.md)",
           "Exploratory controls on d4207ab. The same GeoPackage, values, raw NoData, affine and CRS "
           "are used on the TIFF and decoded-array paths. The outside control shifts that grid "
           "twelve degrees north. It retains all the input polygons and must yield only empty sums. "
           "It changes the problem and cannot rank an engine.",
           "Total is median wall time in ms. CPU is process time. Setup includes Python input handling "
           "and the native plan build. Native is the part reported by the plan itself. A construction "
           "row includes applying the new plan once and closing it. In the reuse rows an existing RAM "
           "plan sees a reopened file, already decoded pixels or a held file handle. Opening that handle "
           "and preparing the pixels or plan are outside these conditional measurements.",
           "Each share is the median of 13 within-round time ratios. The indicated bounds are pointwise. "
           "The outside share uses the in-grid array as the baseline. All other shares use the matching "
           "TIFF operation. A small share means a large reduction. The controls include changes in source "
           "handling and memory traffic, so subtraction cannot identify time inside a particular function."]
    for name in f.CASES:
        data=[]
        for r in rows:
            if r["case"]!=name:
                continue
            data.append([r["cpus"],r["op"],r["source"],number(r.get("ms")) if r["eligible"] else "excluded",
                         number(r.get("cpu_ms")),number(r.get("setup_ms")),number(r.get("native_ms")),
                         number(r.get("apply_close_ms")),r.get("relative_to"),number(r.get("time_share")),
                         span(r.get("share_pointwise")),number(r.get("native_share"))])
        lines.extend(["## "+name.capitalize(),
                      grid(["CPUs","Operation","Pixels","Total","CPU","Setup","Native","Apply + close",
                            "Baseline","Share","Limits","Native share"],data,text=(1,2,8,10))])
    return "\n\n".join(lines)+"\n"


if __name__=="__main__":
    print(report(score()))
