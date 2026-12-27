"""Sensitivity of the frozen polygons to hypothetical small-coverage cutoffs."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
import rasterio
import shapely as sh

from agreement import CASES, FIELDS, MANIFEST, REG, ROOT
from evidence import must, read_json
from oracle import aggregate, coverage
from run import sha

PRIMARY = REG["primary"]["workloads"]
REQUESTS = [*PRIMARY, *(k for k,c in CASES.items() if k not in PRIMARY and c["stats"] in ("range","standard5"))]
CUTS = (1e-12,1e-10,1e-8,1e-6,1e-5)


def empty():
    return dict(observations=0, rows=0, emptied=0, changed_min=0, changed_max=0,
                incompatible=0, max_abs_sum=0, max_scaled_sum=0, max_scaled_count=0,
                max_scaled_mean=0, largest_extremum_change=None,changes=[])


def inspect(report, zone, band, v, w, expected, fields):
    """Count assignments separately for each zone and band. Use masks before applying cutoffs."""
    got = aggregate(v,w,False)
    must(got==expected,"Different answer on the complete grid")
    valid = ~np.ma.getmaskarray(v)
    v = np.ma.getdata(v)[valid]
    w = w[valid]
    report["band_rows"] += 1
    if not len(w):
        report["empty"] += 1
        return
    report["assignments"] += len(w)
    smallest = float(w.min())
    report["least_coverage"] = min(smallest,report["least_coverage"])
    for cut in CUTS:
        if smallest>cut:
            continue
        row = report["omit_at_most"][str(cut)]
        keep = w>cut
        row["observations"] += int(np.count_nonzero(~keep))
        row["rows"] += 1
        alt = aggregate(v[keep],w[keep],False)
        if not alt["count"]:
            row["emptied"] += 1
        fail = False
        for field in ("min","max"):
            if alt[field]==got[field]:
                continue
            row["changed_"+field] += 1
            row["changes"].append([zone,band,field,got[field],alt[field]])
            fail |= field in fields
            if alt[field] is not None:
                delta = abs(alt[field]-got[field])
                worst = row["largest_extremum_change"]
                if not worst or delta>worst["absolute"]:
                    row["largest_extremum_change"] = dict(zone=zone,band=band,field=field,absolute=delta,
                                                         before=got[field],after=alt[field])
        for field in ("sum","mean","count"):
            if alt[field] is None:
                fail |= field in fields
                continue
            delta = abs(alt[field]-got[field])
            scaled = delta/max(1,abs(got[field]))
            row["max_scaled_"+field] = max(row["max_scaled_"+field],scaled)
            if field=="sum":
                row["max_abs_sum"] = max(row["max_abs_sum"],delta)
            if field in fields and (scaled>1e-5 or (field=="count" and not alt[field])):
                fail=True
        row["incompatible"] += int(fail)


def blank(name):
    fields = FIELDS[CASES[name]["stats"]]
    return dict(primary=name in PRIMARY,fields=fields,band_rows=0,empty=0,assignments=0,
                least_coverage=1.0,omit_at_most={str(c):empty() for c in CUTS})


def calculate(work,reference,name):
    report = blank(name)
    spec = CASES[name]
    meta = MANIFEST["rasters"][spec["raster"]]
    vectors = work/"zones"/f"{name}.geojson"
    path = reference/f"{name}.json"
    must(sha(vectors)==spec["geojson_sha256"] and sha(work/meta["path"])==meta["sha256"]
         and sha(path)==read_json(ROOT/"data/definitions/planar.json")[name]["sha256"],"Inputs changed")
    table = read_json(path)
    with rasterio.open(work/meta["path"]) as ds:
        a = ds.transform
        for item in read_json(vectors)["features"]:
            zone = item["properties"]["zone_id"]
            poly = sh.geometry.shape(item["geometry"])
            pixel = sh.transform(poly,lambda xy:(xy-(a.c,a.f))/(a.a,a.e))
            window,weights = coverage(pixel,ds.width,ds.height)
            expected = table.pop(zone)
            if window is None:
                for i,ref in enumerate(expected,1):
                    inspect(report,zone,i,np.array([]),np.array([]),ref,report["fields"])
                continue
            samples = ds.read(window=window,masked=True)
            selected = weights>0
            for i,(values,ref) in enumerate(zip(samples,expected,strict=True),1):
                inspect(report,zone,i,values[selected],weights[selected],ref,report["fields"])
    must(not table and report["band_rows"]==spec["count"]*meta["bands"],"Missing zones or bands")
    return report


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("work","reference","output"):
        p.add_argument("--"+name,type=Path,required=True)
    args=p.parse_args()
    reports={}
    for name in REQUESTS:
        r = reports[name] = calculate(args.work,args.reference,name)
        print(name,r["assignments"],r["least_coverage"],
              [(x["observations"],x["incompatible"]) for x in r["omit_at_most"].values()],flush=True)
    with args.output.open("x") as out:
        json.dump(reports,out,indent=2,allow_nan=False)
        out.write("\n")
