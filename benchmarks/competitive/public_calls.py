"""Preserve numeric trial counters from public jobs, including warm-ups and rejected calls.

Each human-readable line is one complete configuration. A single value is
constant over all 14 attempts. A comma-separated sequence includes warm-up
first and the subsequent 13 rounds in order. A dash means unobserved.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import hashlib
import json
import math
from pathlib import Path
import re
from statistics import median

from agreement import REG, finite_number
from evidence import expected_order, must, rows

TITLE = "Round counters"
HEADER = ("Case CPUs Method | order | status | elapsed ns | CPU ns | RSS KiB | logical B | disk B | "
          "max scaled error (warm-up then 13 rounds, single value repeats)")
COUNT = REG["secondary"]["repetitions"]+1
RANGE = range(COUNT)
METRICS = ("order","status","elapsed_ns","cpu_ns","rss_kib","logical_read","physical_read","max_scaled")
STATES = ("ok","invalid","failed","unavailable","unsupported","timeout","over-budget")
BLOCK = 10
LIMIT = 3900
MAX_PAGES = 50


def number(v, multiplier=1):
    if v is None:
        return None
    must(finite_number(v) and v>=0,"Nonfinite or negative trial counter")
    return round(v*multiplier)


def counters(raw):
    status=raw["status"]
    test=raw.get("check",{})
    must(status in STATES,"Unexpected status")
    if status=="ok":
        must(raw["ok"] and test.get("valid") and raw.get("time_ms",0)>0,"Invalid success")
    return dict(order=raw["order"],status=status,elapsed_ns=number(raw.get("time_ms"),1_000_000),
                cpu_ns=number(raw.get("cpu_ms"),1_000_000),rss_kib=number(raw.get("rss_mib"),1024),
                logical_read=number(raw.get("logical_read")),physical_read=number(raw.get("physical_read")),
                max_scaled=test.get("max_scaled"))


def line(key,items):
    """Emit only validated identifiers, status codes and numeric metrics."""
    case,cpu,engine=key
    must(cpu in (1,4) and all(re.fullmatch("[a-zA-Z0-9._-]{1,60}",k) for k in (case,engine)),
         "Invalid public setting name")
    must(set(items)==set(RANGE),"Missing warm-up or round")
    parts=[f"{case} {cpu} {engine}"]
    for column in METRICS:
        values=[items[i][column] for i in RANGE]
        if column=="status":
            must(all(v in STATES for v in values),"Unexpected status")
        else:
            must(all(v is None or finite_number(v) and v>=0 for v in values),"Invalid telemetry")
        if len(set(values))==1:
            values=values[:1]
        parts.append(",".join(str(v) if v is not None else "-" for v in values))
    return " | ".join(parts)


def parse(text):
    caption,*cols=text.split(" | ")
    case,cpu,engine=caption.split()
    key=case,int(cpu),engine
    items=[{} for _ in RANGE]
    for name,col in zip(METRICS,cols,strict=True):
        values=col.split(",")
        if len(values)==1:
            values*=COUNT
        cast=str if name=="status" else float if name=="max_scaled" else int
        for item,raw in zip(items,values,strict=True):
            item[name]=None if raw=="-" else cast(raw)
    for rep,item in enumerate(items):
        must(item["status"] in STATES and type(item["order"]) is int and item["order"]>=0
             and all(v is None or finite_number(v) and v>=0 for k,v in item.items() if k!="status"),
             "Invalid numeric attempt")
        if item["status"]=="ok":
            must(item["elapsed_ns"] and item["max_scaled"] is not None and item["max_scaled"]<=1e-5,
                 "Missing public result or invalid success")
        yield dict(case=key[0],cpus=key[1],engine=key[2],rep=rep,**item)


def pages(meta,attempts,digest,source):
    must(meta["stage"]=="secondary" and meta["pairs"]+1==COUNT and
         re.fullmatch("[0-9a-f]{64}",digest) and type(source) is int and source>0,
         "Expected a complete secondary round schedule")
    groups=defaultdict(dict)
    for r in attempts:
        key=r["workload"],r["cpus"],r["engine"]
        rep=r["rep"]
        must(rep in RANGE and rep not in groups[key] and r["boundary"]==meta["boundary"] and
             r["stage"]==meta["stage"] and r["planned"]==meta["pairs"],"Unexpected attempt")
        groups[key][rep]=counters(r)
    header=f"Run {source} | Trials SHA-256 {digest}\n"+HEADER
    output=[]
    current=header
    for case in meta["cases"]:
        for budget in meta["cpus"]:
            orders=[expected_order(meta,case,budget,i) for i in RANGE]
            for engine in meta["engines"]:
                key=case,budget,engine
                group=groups.pop(key,{})
                text=line(key,group)
                must(all(orders[i].index(engine)==group[i]["order"] for i in RANGE),"Mismatched call order")
                if len((current+"\n"+text).encode())>LIMIT:
                    output.append(current)
                    current=header
                current+="\n"+text
    output.append(current)
    must(not groups and 1<=len(output)<=MAX_PAGES and all(len(p.encode())<=LIMIT for p in output),
         "Unexpected groups or too many pages")
    return [dict(title=f"{TITLE} {i+1}/{len(output)}",message=msg) for i,msg in enumerate(output)]


def read(notes,source,digest):
    """Read exactly one complete, digest-linked set of pages, in any API return order."""
    tables={n["title"]:n["message"] for n in notes}
    size=len(tables)
    must(0<size==len(notes) and size<=MAX_PAGES,"Unexpected public page count")
    result={}
    for i in range(1,size+1):
        block=tables.get(f"{TITLE} {i}/{size}","").splitlines()
        must(len(block)>=3 and block[:2]==[f"Run {source} | Trials SHA-256 {digest}",HEADER],
             "Truncated, incompatible or missing public page")
        for text in block[2:]:
            for row in parse(text):
                k=row["case"],row["cpus"],row["engine"],row["rep"]
                must(k not in result,"Duplicate public call")
                result[k]=row
    return result


def check_rows(results,report):
    """Validate identities and orientation against the independent full review."""
    expected=set()
    for c in report["cells"]:
        key=c["case"],c["cpus"],c["engine"]
        keys=[(*key,rep) for rep in RANGE]
        expected.update(keys)
        must(all(k in results for k in keys),"Missing public round")
        calls=[results[k] for k in keys]
        passed=[r for r in calls[1:] if r["status"]=="ok"]
        # A complete well-formed alternate-area result can be counted for
        # descriptive use even if it misses the planar numeric gate.
        upper=len(passed)
        if c.get("semantics")=="Ellipsoidal cell fraction":
            upper+=sum(r["status"]=="invalid" for r in calls[1:])
        must(len(passed)<=c["completed"]<=upper,"Different trial completion count")
        if not c["eligible"]:
            continue
        must(calls[0]["status"]=="ok" and len(passed)==c["planned"]==len(RANGE)-1,"Incomplete eligible series")
        for name,value,atol in (
                ("ms",median(r["elapsed_ns"] for r in passed)*1e-6,5.1e-7),
                ("rss_mib",max(r["rss_kib"] for r in passed)/1024,0.51/1024),
                ("cpu_ms",median(r["cpu_ns"] for r in passed)*1e-6,5.1e-7),
                ("max_scaled",max(r["max_scaled"] for r in passed),0.)):
            must(math.isclose(c[name],value,rel_tol=5.1e-8,abs_tol=atol),f"Different {name} for {key}")
    must(expected==set(results),"Unplanned public calls")


def publish(folder,expected,source,offset):
    from runner_review import notice
    p=folder/"paired"
    meta=json.loads((p/"host.json").read_bytes())
    must(meta["commit"]==expected==(folder/"engine.txt").read_text().strip() and
         re.fullmatch("[a-f0-9]{40}",expected) and offset in range(0,MAX_PAGES,BLOCK),
         "Wrong engine or page range")
    trials=p/"trials.jsonl"
    digest=hashlib.sha256(trials.read_bytes()).hexdigest()
    tables=pages(meta,rows(trials),digest,source)
    for n in tables[offset:offset+BLOCK]:
        notice(n["title"],n["message"])


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("folder",type=Path)
    p.add_argument("--expected-engine",required=True)
    p.add_argument("--source",type=int,required=True)
    p.add_argument("--offset",type=int,required=True)
    a=p.parse_args()
    publish(a.folder,a.expected_engine,a.source,a.offset)
