"""Numerical per-call counters alongside the two paired Belgian clocks."""
from __future__ import annotations

from collections import defaultdict
import random
import re
from statistics import median

from agreement import ROOT, finite_number
from evidence import must, read_json

TITLE = "Belgian call records"
KEYS = ("order","status","cpu_ms","rss_mib","requests","transferred","max_abs","answer_sha256")
HEADER = ("Case Engine | warm compute ms | warm process ms | order | result | CPU ms | peak RSS MiB "
          "| requests | bytes | max absolute difference | answer SHA-256. Warm-up if present, then 13 rounds. "
          "A single entry repeats.")
STATES = ("checked","invalid","failed","timeout","unsupported")
BLOCK = 10
LIMIT = 3900


def record(row):
    gate = row["gate"]
    status = ("checked" if gate["accepted"] and row["ok"] else "timeout" if row.get("timeout") else
              "unsupported" if row.get("unsupported") else "invalid" if row["ok"] else "failed")
    network = row.get("http_metrics") or {}
    return dict(order=row["order"],status=status,cpu_ms=row.get("cpu_ms"),rss_mib=row.get("peak_rss_mib"),
                requests=network.get("total_requests"),transferred=network.get("body_bytes"),
                max_abs=max((gate.get("max_abs") or {}).values(),default=None),
                answer_sha256=row.get("answer_sha256"))


def valid(r):
    must(type(r["order"]) is int and r["order"]>=0 and r["status"] in STATES,"Bad position or status")
    for k in ("requests","transferred"):
        must(r[k] is None or type(r[k]) is int,"Non-integer request metric")
    for k in ("cpu_ms","rss_mib","requests","transferred","max_abs","compute_ms","process_ms"):
        v = r.get(k)
        must(v is None or (finite_number(v) and v>=0),"Invalid numerical counter")
    digest = r["answer_sha256"]
    must((digest is None and r["status"]!="checked") or (isinstance(digest,str) and
         re.fullmatch("[a-f0-9]{64}",digest)), "Invalid answer digest")


def pack(values):
    if len(set(values))==1:
        values = values[:1]
    return ",".join("-" if v is None else str(v) for v in values)


def line(k, group, init):
    must(all(re.fullmatch(r"[a-zA-Z0-9._-]{1,90}",v) for v in k),"Invalid name")
    calls = sorted([*init,*group],key=lambda r:r["rep"])
    must([r["rep"] for r in calls]==list(range(-len(init),13)) and len(init)<=1,"Incomplete schedule")
    rows = [record(r) for r in calls]
    for r in rows:
        valid(r)
    head = (init or [{}])[0]
    values = [head.get(name+"_wall_ms") for name in ("compute","process")]
    must(all(v is None or finite_number(v) and v>=0 for v in values),"Bad warm-up clock")
    return " | ".join([" ".join(k),*(pack([v]) for v in values),
                       *(pack([r[key] for r in rows]) for key in KEYS)])


def pages(measured, init, source, digest):
    must(type(source) is int and source>0 and re.fullmatch("[a-f0-9]{64}",digest),"Missing Belgian source")
    header = f"Run {source} | Trials SHA-256 {digest}\n"+HEADER
    output = []
    current = header
    for k in sorted(measured):
        row = "\n"+line(k,measured[k],init.get(k,[]))
        if len((current+row).encode()) > LIMIT:
            output.append(current)
            current = header
        current += row
        must(len(current.encode())<=LIMIT,"Oversize numerical record")
    output.append(current)
    must(measured and len(output)<=3*BLOCK,"Additional review pages required")
    return [(f"{TITLE} {i}/{len(output)}",v) for i,v in enumerate(output,1)]


def numbers(s):
    return [None if x=="-" else float(x) for x in s.split()]


def read_group(line, clocks, warmups):
    label,wcompute,wprocess,*cols = line.split(" | ")
    case,engine = label.split()
    count = 13+warmups
    out = [dict(case=case,engine=engine,rep=i) for i in range(-warmups,13)]
    for key,col in zip(KEYS,cols,strict=True):
        tokens = col.split(",")
        if len(tokens)==1:
            tokens *= count
        convert = (str if key in ("status","answer_sha256") else int
                   if key in ("order","requests","transferred") else float)
        for r,v in zip(out,tokens,strict=True):
            r[key] = None if v=="-" else convert(v)
    for name,warm,measured in zip(("compute_ms","process_ms"),(wcompute,wprocess),clocks,strict=True):
        if not warmups:
            must(warm=="-","Unexpected warm-up clock")
        values = (numbers(warm) if warmups else []) + numbers(measured)
        for r,v in zip(out,values,strict=True):
            r[name] = v
    for r in out:
        valid(r)
    return out


def check(rows, c):
    body = [r for r in rows if r["rep"]>=0]
    must(len(body)==13 and len(rows)==13+c["warmups"] and
         sum(r["status"]=="checked" for r in body)==c["completed"] and
         len({r["answer_sha256"] for r in body if r["answer_sha256"]})==c["answer_count"],
         "Belgian status or answer counts differ")
    for key in ("rss_mib","cpu_ms","requests","transferred","max_abs"):
        values = [r[key] for r in body]
        op = max if key in ("rss_mib","max_abs") else median
        summary = op(values) if None not in values else None
        must(c[key]==summary, "Belgian summary differs for "+key)
    for key in ("compute_ms","process_ms"):
        name = "client_ms" if key=="process_ms" else key
        if name in c:
            must(c[name]==median(r[key] for r in body),"Belgian timing discrepancy")
    if c["eligible"]:
        must(all(r["status"]=="checked" and r["compute_ms"] and r["process_ms"] for r in rows),
             "Incomplete measured configuration")


def match(job, report, source):
    from belgium import stable_seed
    must(report["name"].endswith("-compute"),"Use a single copy of each physical call")
    clocks = {}
    groups = defaultdict(list)
    for entry in job["notices"]:
        if entry["title"].startswith("Paired trials · "):
            header,_,*records = entry["message"].splitlines()
            case = header.split(" | ")[1]
            for row in records:
                fields = row.split(" | ")
                k = case,fields[0]
                must(k not in clocks,"Duplicate clock")
                clocks[k] = fields[-2:]
                groups[case].append(fields[0])
    cells = {(c["case"],c["engine"]):c for c in report["cells"]}
    must(len(cells)==len(report["cells"]) and set(cells)==clocks.keys(),"Mixed clocks")
    pgs = [e for e in job["notices"] if e["title"].startswith(TITLE)]
    must(pgs and {e["title"] for e in pgs}=={f"{TITLE} {i}/{len(pgs)}" for i in range(1,len(pgs)+1)},
         "Missing or duplicate Belgian pages")
    digest = report["digests"]["raw_results.jsonl"]
    seen = {}
    for entry in pgs:
        hdr,legend,*records = entry["message"].splitlines()
        must(hdr==f"Run {source} | Trials SHA-256 {digest}" and legend==HEADER and records,"Bad receipt")
        for line in records:
            k = tuple(line.split(" | ")[0].split())
            must(k in clocks,"Missing clock or duplicate result")
            c = cells[k]
            rows = read_group(line,clocks.pop(k),c["warmups"])
            check(rows,c)
            for row in rows:
                seen[k[0],k[1],row["rep"]] = dict(**row,cpus=c["cpus"],source_run=source,
                                                 series=report["name"],review_job=job["id"])
    must(not clocks,"Missing numerical series")
    # Original review tables display configurations in the archived plan order.
    # The report groups configurations by CPU, which can change that order.
    for case,order_from_plan in groups.items():
        for i in range(-cells[case,order_from_plan[0]]["warmups"],13):
            order = list(order_from_plan)
            random.Random(stable_seed(case,i)).shuffle(order)
            for position,k in enumerate(order):
                r = seen[case,k,i]
                must(r["order"]==position,"Different Belgian shuffle")
                yield r


def replay(reports,source,review):
    physical = [s for s in reports if s["name"].endswith("-compute")]
    must(len(physical)==4 and len(review["jobs"])==4 and review["conclusion"]=="success",
         "Incomplete release review")
    for s in physical:
        shard = s["name"].split("-")[-2]
        job, = [j for j in review["jobs"] if j["name"]==f"paired-review ({shard})"]
        yield from match(job,s,source)


def export_rows(data):
    from reproduce import CANDIDATE
    reports = [s for s in data["series"] if s["study"]=="belgium"]
    if reports and data["candidate"]==CANDIDATE:
        ledger = read_json(ROOT/"data/rc/runs.json")
        review = read_json(ROOT/f"data/actions/{ledger['review']}.json")
        must(review["id"]==ledger["review"],"Wrong Belgian release review")
        yield from replay(reports,ledger["belgium"],review)
