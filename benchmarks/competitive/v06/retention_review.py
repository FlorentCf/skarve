"""Audit the separate retained-state diagnostic. Bytes here never rank speed."""
import json
from collections import Counter

import design as d
from contract import HERE
from gate_review import authenticate
from agreement import CASES, MANIFEST
from evidence import must, read_json
import grid_reference

STEPS=("before","prepared","first","fourth","released")
METRICS=("rss","pss","private","peak")


def score():
    meta,raw=authenticate("next-retention")
    refs=HERE.parent/"data/definitions"
    sums=read_json(refs/"planar.json")
    rows=[]
    for panel in ("fixed","arrivals"):
        changing=panel=="arrivals"
        for cpu in d.cpu_order(panel):
            for name in d.CASES_BY_GROUP[panel]:
                base=d.GRIDS[name] if changing else name
                src=CASES[base]
                raster=MANIFEST["rasters"][src["raster"]]["sha256"]
                ref=sums[base]["sha256"]
                layers=[]
                if changing:
                    layers=[grid_reference.FILES[k]["sha256"] for k in grid_reference.FIELDS]
                    raster=layers[0]
                    ref=read_json(refs/"grid.json")["answers"][name]["sha256"]
                must(raw["sources"][name]==dict(count=src["count"],layers=layers,raster=raster,
                                               geometry=src["geojson_sha256"],reference=ref),"Changed inputs")
                for method in d.REUSE:
                    item=raw["results"][len(rows)]
                    must([item[k] for k in ("panel","case","cpus","engine")]==[panel,name,cpu,method],
                         "Missing retained-state slot")
                    row=dict(panel=panel,case=name,cpus=cpu,engine=method,run=meta["run"],eligible=False)
                    rows.append(row)
                    if "check" not in item:
                        row.update(reason={k:item.get(k) for k in ("error","timeout","exit","location","reason")})
                        continue
                    check=item["check"]
                    if not check["valid"] or item["files_open"]:
                        row.update(reason=dict(check=check,open=item["files_open"]))
                        continue
                    must(check["slots"]==4*src["count"] and check["mismatches"]==0 and
                         check["null_mismatches"]==0 and check["max_scaled"]<=1e-5 and
                         item["assigned"]==meta["cpu_ids"][:cpu],"Invalid state probe")
                    detail=item["object"]
                    row.update(eligible=True,kind=detail["kind"],public=detail["public"],
                               answer_sha256=check["answer_sha256"],max_scaled=check["max_scaled"],**item["sizes"])
                    for key,v in detail.items():
                        if key not in ("kind","public"):
                            row["live_"+key]=v
                    if method.startswith("plan"):
                        must(row["retained_bytes"]>0 and row["live_retained_bytes"]>0,"No live plan")
                    if method in ("plan-disk","geohalo-npz"):
                        must(row["side_bytes"]>0 and row["file_bytes"]>0, "Empty cache")
                    for stage in STEPS:
                        for k in METRICS:
                            v=item[stage][k]
                            must(type(v) is int and v>0,"Invalid process size")
                            row[stage+"_"+k]=v
                            if stage!="before":
                                row[stage+"_minus_before_"+k]=v-item["before"][k]
    must(len(raw["results"])==len(rows)==108 and set(raw["sources"])==set(d.SUMS)|set(d.GRIDS),
         "Incomplete retained-state schedule")
    return rows


if __name__=="__main__":
    data=score()
    print(Counter((r["engine"],r["eligible"]) for r in data))
    for key in d.REUSE:
        entries=[r for r in data if r["engine"]==key]
        print(key,next((r["public"] for r in entries if r["eligible"]),None))
        print(Counter(json.dumps(r["reason"])[:160] for r in entries if not r["eligible"]))
