"""Verify the printed interval citations against specific, independently rebuilt CSV records."""
from __future__ import annotations

import argparse
import csv
from decimal import Decimal
import json
from pathlib import Path
import re

from agreement import ROOT
from evidence import must

ORIGINAL=("COMPETITIVE_RESULTS.md","HORIZON.md","SPECIALISTS.md","CLAIMS.md",
          "PIXEL_RULES.md","EXECUTIVE_SUMMARY.md","BACKLOG.md","ARCHITECTURE.md")
NUMBER=r"-?[0-9]+(?:\.[0-9]+)?"
PRINTED=re.compile(rf"(?:(?<![0-9.,\-])({NUMBER})×? )?\[({NUMBER}), ({NUMBER})\](?!\()")
FIELDS={"pointwise":"ratio","simultaneous":"ratio","saving_pointwise":"paired_saving_ms",
        "process_pointwise":"process_ratio","query_pointwise":"query_ratio"}
CONTEXT=("series","run","case","cpus","target","rival","engine","other","clock","boundary","delay",
         "state","policy","call","calls","pattern","count","raster","comparison","denominator_count",
         "zones_from","zones_to","cpus_from","cpus_to","selection")


def quotes(root,documents):
    for name in documents:
        for i,line in enumerate((root/name).read_text().splitlines(),1):
            for m in PRINTED.finditer(line):
                yield (name,i,m.group()),[s for s in m.groups() if s is not None]


def reference(row,field):
    value=FIELDS[field]
    if field=="pointwise" and "throughput_ratio" in row:
        value="throughput_ratio"
    points=json.loads(row[field],parse_float=Decimal,parse_int=Decimal)
    must(isinstance(points,list) and len(points)==2,"Invalid interval")
    mid=Decimal(row[value])
    must(all(x.is_finite() for x in (mid,*points)) and points[0]<=mid<=points[1],
         "Invalid interval or estimate outside bounds")
    return [mid,*points]


def rounded(printed,values):
    # Allow either convention when the recorded value lies exactly halfway.
    for s,exact in zip(printed,values[-len(printed):],strict=True):
        shown=Decimal(s)
        step=Decimal(1).scaleb(shown.as_tuple().exponent)
        if abs(exact-shown)>step/2:
            return False
    return True


def identify(row):
    return " ".join(f"{k}={row[k]}" for k in CONTEXT if row.get(k))


def verify(root=ROOT,*,replacement=False):
    section=root/("data/recheck" if replacement else "data")
    documents=("RECHECK.md",) if replacement else ORIGINAL
    saved={}
    count=0
    with (section/"intervals.csv").open(newline="") as stream:
        index=csv.DictReader(stream)
        for ref,(citation,numbers) in zip(index,quotes(root,documents),strict=True):
            count+=1
            doc,line,quote=citation
            must((doc,str(line),quote)==(ref["document"],ref["line"],ref["printed"]),
                 f"Changed or missing interval citation in {doc} at line {line}")
            table=ref["table"]
            must(re.fullmatch(r"[a-z_]+\.csv",table),"Unexpected evidence filename")
            if table not in saved:
                with (section/"export"/table).open(newline="") as records:
                    saved[table]=list(csv.DictReader(records))
            i=int(ref["record"])
            must(1<=i<=len(saved[table]),"Unknown evidence record")
            row=saved[table][i-1]
            must(identify(row)==ref["comparison"] and rounded(numbers,reference(row,ref["field"])),
                 f"Incorrect interval in {doc} at line {line}, {table} record {i}")
    must(count>0,"No printed estimates")
    return count


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--replacement",action="store_true")
    print(verify(replacement=p.parse_args().replacement),"intervals verified")
