"""Read the human-readable paired review of the established suite as its own study."""
from __future__ import annotations

from collections import defaultdict
import re
from statistics import median
import sys

from agreement import ROOT, finite_number
from evidence import contrast, must, percentile, read_json
from inference import bounds, crossover

sys.path.insert(0,str(ROOT.parent/"sota"))
from dispatch import ENGINE_META
from run_sota import stable_seed


def value(s):
    if s=="-":
        return None
    x = float(s)
    must(finite_number(x) and x >= 0,"Bad numeric field")
    return x


def header(text, expected, shard):
    lines = text.splitlines()
    must(lines[0].startswith(f"Engine {expected} • shard {shard} • "),"Source SHA or shard mismatch")
    must("orders verified" in lines[1],"No order audit")
    digests = {a.split()[0]:a.split()[-1] for a in lines if " SHA-256 " in a}
    must(len(digests)==5 and all(re.fullmatch(r"[a-f0-9]{64}",v) for v in digests.values()),"Missing file digest")
    cpu_ids = lines[0].split(" • CPUs ")[1]
    cpus = len(cpu_ids.strip("[]").split(","))
    start = next(i+1 for i,t in enumerate(lines) if t.startswith("Index | "))
    indexes = {}
    for line in lines[start:]:
        name,ms,verify,size,source,rss,verified = line.split(" | ")
        must(name not in indexes and verified=="True","Reused or unverified index")
        indexes[name] = dict(ms=value(ms),verify_ms=value(verify),bytes=int(size),original=int(source),rss_mib=value(rss))
    must(len(indexes)==5,"Missing SKV build")
    return lines[0],cpus,indexes,digests


def semantics(engine, profile):
    if ENGINE_META[engine]["accuracy_class"].startswith("class2"):
        return "Binary inclusion"
    if engine=="terra-exact":
        return "Ellipsoidal cell fraction"
    if profile=="quantile" and engine.startswith("exactextract-"):
        return "Interpolated weighted median"
    return "Planar fractional"


def case_info(first):
    (marker,name,ds,zones,bands,profile,mode,cache,transport,delay,warmups,title) = first.split(" | ")
    must(marker=="Workload" and int(zones)>0 and int(bands)>0, "Invalid workload header")
    must(transport in ("local","metered_http","live_s3_https") and cache in ("warm","cold"),"Unknown transport")
    return dict(case=name,raster=ds,zones=int(zones),bands=int(bands),profile=profile,mode=mode,cache=cache,
                transport=transport,rtt_ms=value(delay) if transport=="metered_http" else None,
                warmups=int(warmups),label=title)


def summarize(line, case, series, budget, clock):
    name,cpu,verified,reason,rss,used,requests,transferred,max_abs,answers,compute,process = line.split(" | ")
    n = 13
    meta = ENGINE_META[name]
    cpu,verified,answers = map(int,(cpu,verified,answers))
    must(cpu==(budget if name.endswith("-mt") else 1) and 0<=verified<=n,"Mismatched CPU or gates")
    inner,client = ([value(v) for v in column.split()] for column in (compute,process))
    must(len(inner)==len(client)==n,"Timing columns are truncated")
    target = inner if clock=="compute" else client
    measured = [v for v in target if v is not None and v>0]
    rule = semantics(name,case["profile"])
    compatible = rule=="Planar fractional"
    ok = reason=="ok"
    if ok:
        must(verified==n and 0<answers<=n and all(v is not None and v>0 for v in inner+client),
             "Successful row has incomplete measurements")
    if not compatible and ok:
        reason = "different definition, "+rule
    status = "ok" if ok and compatible else "different definition" if reason.startswith("different definition") \
             else "timeout" if "timed out" in reason.lower() else "excluded"
    cell = dict(**case,series=series,cpus=cpu,engine=name,stage="belgium",boundary="belgium-"+clock,planned=n,
                index=meta["preprocessed"],semantics=rule,status=status,reason=None if status=="ok" else reason,
                completed=verified,failed=n-verified,eligible=status=="ok",rss_mib=value(rss),
                cpu_ms=value(used),requests=value(requests),transferred=value(transferred),
                max_abs=value(max_abs),answer_count=answers)
    if verified==n and len(measured)==n and all(v is not None and v>0 for v in inner+client):
        cell.update(ms=median(target),compute_ms=median(inner),client_ms=median(client),
                    p95_ms=percentile(target,.95),throughput=case["zones"]*1000/median(target),
                    median_interval=bounds(target))
    return cell,dict(enumerate(target,1)) if cell["eligible"] else {}


def build_key(case, engine):
    key = case["raster"]
    if key=="worldpop_bel_20band":
        return key+("_rowgroup" if "rowgroup" in engine else "_band")
    return key


def analyze_block(block, name, shard, budget, indexes, clock):
    header_line, columns, *entries = block.splitlines()
    case = case_info(header_line)
    must(stable_seed(case["case"],-5)%4==shard and columns.startswith("Engine | CPUs "),"Invalid assignment")
    group = defaultdict(dict)
    for line in entries:
        cell,times = summarize(line,case,name,budget,clock)
        batch = group[cell["cpus"]]
        must(cell["engine"] not in batch,"Duplicate engine")
        batch[cell["engine"]] = (cell,times)
    cells,pairs,costs = [],[],[]
    for cpu,engines in group.items():
        cells.extend(c for c,_ in engines.values())
        rivals = [k for k in engines if not k.startswith("skarve-")]
        directs = [k for k in engines if k.startswith("skarve-native")]
        for target in engines:
            if not target.startswith("skarve-"):
                continue
            c,t = engines[target]
            for rival in rivals+(directs if c["index"] else []):
                pairs.append(contrast(engines[target],engines[rival],"belgium"))
            if not c["index"] or not t:
                continue
            b = indexes[build_key(case,target)]
            eligible = [r for r in rivals if engines[r][1]]
            if eligible:
                fastest = min(eligible,key=lambda k:engines[k][0]["ms"])
                others = [*directs,fastest]
            else:
                others = directs
            for other in others:
                if engines[other][1]:
                    costs.append(dict(series=name,case=case["case"],cpus=cpu,stage="belgium",target=target,
                                      boundary=c["boundary"],alternative=other,bytes=b["bytes"],original=b["original"],
                                      cost_scope="one runner build, excludes verify and upload",
                                      **crossover([b["ms"]], t, engines[other][1])))
    return case,cells,pairs,costs


def analyze_job(job, source, expected, clock):
    m = re.fullmatch(r"paired-review \((\d)\)", job["name"])
    must(m and job["conclusion"]=="success","Incomplete artifact review")
    shard = int(m[1])
    notices = job["notices"]
    info, = [e["message"] for e in notices if e["title"]=="Belgian inputs and build costs"]
    machine,budget,indexes,digests = header(info,expected,shard)
    name = f"be-{source}-{shard}-{clock}"
    raw = [e for e in notices if e["title"].startswith("Paired trials · ")]
    must(info.splitlines()[1].endswith(f"Run {source}, {len(raw)} workloads."), "Run or workload count differs")
    report = dict(name=name,commit=expected,source=f"https://github.com/FlorentCf/skarve/actions/runs/{source}",
                  machine=machine,indexes=indexes,digests=digests,cells=[],cases=[],pairs=[],costs=[],confirmation=[])
    for entry in raw:
        case,cells,pairs,costs = analyze_block(entry["message"],name,shard,budget,indexes,clock)
        must(entry["title"] == f"Paired trials · {case['case']} · {len(cells)} configurations",
             "Missing or duplicate configurations")
        report["cases"].append(case)
        report["cells"].extend(cells)
        report["pairs"].extend(pairs)
        report["costs"].extend(costs)
    return report


def load(path, source, commit):
    data = read_json(path)
    must(data["conclusion"]=="success" and len(data["jobs"])==4, "Expected four verified shards")
    reports = []
    for clock in ("compute","process"):
        group = [analyze_job(job,source,commit,clock) for job in data["jobs"]]
        names = [c["case"] for report in group for c in report["cases"]]
        # An OS eviction case is scheduled only if the runner supports it.
        must(len(names)==len(set(names)) and len(names) in (43,44),"Missing or duplicate workloads")
        must(len(names)==44 or "catAB_dem_single_large_cold_os" not in names,"Missing non-optional workload")
        reports.extend(group)
    return reports

def direct_checks(reports):
    """Distinguish a fixed baseline from choosing the lowest observed unprepared latency."""
    from inference import HIGH
    for series in reports:
        if series["study"]!="belgium":
            continue
        grouped=defaultdict(list)
        for c in series["cells"]:
            grouped[c["case"],c["cpus"],c["boundary"]].append(c)
        lookup={(p["case"],p["cpus"],p["target"],p["rival"]):p for p in series["pairs"]}
        for (case,cpu,clock), cells in grouped.items():
            direct=[c for c in cells if c["engine"].startswith("skarve-native") and c["eligible"]]
            peers=[c for c in cells if not c["engine"].startswith("skarve") and c["eligible"]]
            best=min(peers,key=lambda c:c["ms"],default=None)
            excluded=[c["engine"] for c in cells if not c["engine"].startswith("skarve") and not c["eligible"]]
            baseline=[c for c in direct if not c["engine"].endswith("-tuned")]
            must(len(baseline)<=1,"Ambiguous direct baseline")
            for policy,options in (("baseline",baseline),("lowest-observed",direct)):
                choice=min(options,key=lambda c:c["ms"],default=None)
                name=choice["engine"] if choice else None
                pairs=[lookup[case,cpu,name,c["engine"]] for c in peers] if choice else []
                must(all(p["n"]==13 and p.get("pointwise") and p["boundary"]==clock for p in pairs),
                     "Missing same-clock observation")
                lower=min((p["pointwise"][0] for p in pairs),default=None)
                yield dict(series=series["name"],case=case,cpus=cpu,boundary=clock,policy=policy,
                           target=name,target_ms=choice["ms"] if choice else None,
                           rivals=[c["engine"] for c in peers],excluded=excluded,
                           rival=best["engine"] if best else None,rival_ms=best["ms"] if best else None,
                           lower_median=choice["ms"]<best["ms"] if pairs else None,
                           smallest_pointwise_lower=lower,all_beyond_margin=lower>HIGH if pairs else None)
