"""Recount request sequences and verify the answers without network or engine access."""
from collections import defaultdict
from hashlib import sha256
import json
import random
from statistics import median

from candidate060 import HERE, SHA
from controls060 import rec, must, read_json
import remote060 as remote
from provenance060 import git, FOLDER
from loopback060 import LIMIT


def sums(rect):
    """Integer oracle in quarters of a value unit, using rows from the top of the COG."""
    left,low,right,high = rect
    result = []
    for band in range(20):
        acc = 0
        for line in range(512-high,512-low):
            first = (512*band+line)*512
            for index in range(first+left, first+right):
                if index%29:
                    acc += 1+(31*index*index+48271*index)%65521
        result.append(acc/4)
    return result


def probe(r):
    return r[0]=="HEAD" or r[1]==r[2]==0


def payload(r):
    return r[0]=="GET" and r[2]>0


def rejected(item):
    return bool(item.get("error")) and item.get("safe") is True and "answer" not in item


def cached(item):
    return not item["req"] and item.get("answer") is True


def pinned(reqs, signed):
    return all(r[4]==1 and r[6]==("B" if signed else "-") for r in reqs)


def good_query(row, signed, immutable, need_data=True):
    reqs = row.get("req", [])
    verification = [r for r in reqs if probe(r)]
    return (row.get("answer") is True and (not need_data or any(map(payload,reqs))) and
            pinned(reqs,signed) and all(r[3] in (200,206) and r[5]==1 for r in reqs) and
            (not verification if immutable else len(verification)==1 and
             verification[0][0]==("GET" if signed else "HEAD") and verification[0]==reqs[-1]))


def validate_initial(data, kind, expected, large, check, corrected):
    first = data["initial"]
    check(first["sums"]==expected and first["big"]==large,"local sample oracle")
    check(first["open"] and all(r[6]=="A" and r[7] for r in first["open"]) and
          first["original"].get("answer") is True,"initial signed open and answer")
    for mode in ("raw","small"):
        item = first[mode]
        check(item["magic"]=="SKHD" and item["version"]==1 and
              item["declared"]==item["inflated"]<=LIMIT and 44<item["length"]<=LIMIT and
              item["strong"] is corrected and
              all(item[k] for k in ("safe","format","total_bytes","canonical","complete")),
              "header identity, format or credential redaction "+mode)
        ranges = item["ranges"]
        end = 0
        for start,count in ranges:
            must(end<=start<start+count<=data["bytes"], "Overlapping or invalid range")
            end = start+count
        must(0<len(ranges)<=512 and item["data"]==sum(n for _,n in ranges)
             and item["limit"]==item["data"]+128*len(ranges), "Cache charge")
    if kind=="skv":
        check(first["small"]["data"]<first["raw"]["data"],"SKV directory toggle")
    check(first["same_file"] and rejected(first["small_budget"]),"export and budget")
    return dict(file_bytes=data["bytes"], header_bytes=first["raw"]["length"],
                metadata_bytes=first["raw"]["data"],ranges=len(first["raw"]["ranges"]),
                bootstrap_bytes=first["small"]["data"], cache_charge=first["raw"]["limit"])


def timings(data, kind, check):
    raw = iter(data["cold"])
    results = defaultdict(list)
    for signed in (False,True):
        for rep in range(1,remote.ROUNDS+1):
            order = ["plain","cache","immutable"]
            random.Random(f"neon/{kind}/{signed}/{rep}").shuffle(order)
            for mode in order:
                row = next(raw)
                must((row["rep"],row["signed"],row["mode"])==(rep,signed,mode),"Wrong cold order")
                start,query,repeat = [row.get(k,{}) for k in ("start","query","repeat")]
                tag = f"cold {mode} {signed} {rep}"
                check((start.get("answer") and bool(start["req"])) if mode=="plain" else cached(start),
                      tag+" open")
                check(good_query(query,signed,mode=="immutable"), tag+" query")
                # First open verifies after the call. A warm ordinary read verifies before and after.
                trace = repeat.get("req",[])
                check(repeat.get("answer") is True and pinned(trace,signed) and
                      len(trace)==(0 if mode=="immutable" else 2) and
                      all(probe(r) and r[0]==("GET" if signed else "HEAD") and
                          r[3:6]==([206,1,1] if signed else [200,1,1]) for r in trace),
                      tag+" repeated query")
                if "us" not in query:
                    continue
                request = query["req"]
                fields = dict(open_requests=len(start["req"]), query_requests=len(request),
                              payload_gets=sum(map(payload,request)),verification=sum(map(probe,request)),
                              repeat_requests=len(repeat["req"]),open_ms=start["us"]/1000,
                              query_ms=query["us"]/1000,total_ms=(start["us"]+query["us"])/1000)
                results[signed,mode].append(fields)
    must(next(raw,None) is None,"Extra cold trial")
    summary = []
    for (signed,mode), rows in results.items():
        summary.append(dict(kind=kind, signed=signed, mode=mode, n=len(rows),
                            **{k:median(r[k] for r in rows) for k in rows[0]}))
    return summary


def refusals(data, kind, check):
    bad = data["reject"]
    required = set("""short_file corrupt_file oversize_file empty short tail magic version checksum
       compressed trailing oversize small_cache not_bytes both no_path conflicting bad_encoding
       moved fragment userinfo bad_etag bad_size missing_etag whole_cache whole_immutable local_cache
       local_immutable weak_option weak_option_cache string_bool local_export""".split())
    if kind=="geotiff":
        required.add("wrong_format")
    must(set(bad)==required,"Incomplete refusal coverage")
    for key,response in bad.items():
        check(rejected(response) and not response["req"],"invalid option or header "+key)
    weak = data["validators"]
    must(set(weak)=={"weak","absent"},"Missing validator controls")
    for key,r in weak.items():
        for test in ("strict","open","table"):
            check(rejected(r[test]) and r[test]["req"] and all(req[5]==(3 if key=="weak" else 0)
                  for req in r[test]["req"]), key+" validator "+test)
        check(r["default"].get("answer") is True, key+" one-shot default")
    if weak["weak"].get("snapshot",{}).get("answer"):
        check(rejected(weak["weak"]["cached"]) and not weak["weak"]["cached"]["req"],
              "weak cached header opt-in")
    return len(bad)


def quarantine(row):
    return (set(row)=={"same","outside","exported","begin"} and
            all(rejected(v) and not v["req"] for v in row.values()))


def mutations(data, check):
    tests = data["mutations"]
    must(len(tests)==14 and {(r["signed"],r["immutable"],r["phase"]) for r in tests}==
         {(s,i,p) for s in (False,True) for i in (False,True)
          for p in ("mid","stale","ignored","no-payload") if p!="no-payload" or not i},
         "Missing mutation case")
    failures = 0
    for row in tests:
        phase,signed = row["phase"], row["signed"]
        tag = f"mutation {phase} signed={signed} immutable={row['immutable']}"
        query = row.get("query",{})
        req = query.get("req",[])
        check(cached(row["start"]) and rejected(query) and req and pinned(req,signed),
              tag+" conditional failure")
        check(quarantine(row.get("sticky",{})), tag+" quarantine")
        if phase=="ignored":
            check(any(r[3]==206 and r[5]==2 and payload(r) for r in req),tag+" ignored condition")
        else:
            rejected_at_origin = any(r[3]==412 and r[5]==2 for r in req)
            check(rejected_at_origin,tag+" HTTP 412")
            failures += int(rejected_at_origin)
        if phase=="mid":
            check(len(req)>1 and payload(req[0]) and req[0][3:6]==[206,1,1]
                  and any(payload(r) and r[3]==412 for r in req[1:]),tag+" changed during payloads")
        elif phase=="no-payload":
            check(len(req)==1 and probe(req[0]),tag+" verification only")
    return failures


def transactions(data, check):
    group = data["transactions"]
    must(len(group)==4 and {(r["signed"],r["mutate"]) for r in group}==
         {(s,m) for s in (True,False) for m in (True,False)}, "Incomplete explicit transactions")
    for row in group:
        signed, mutate = row["signed"],row["mutate"]
        tag = f"explicit signed={signed} changed={mutate}"
        check(cached(row["start"]) and not row["begin"]["req"] and
              row["begin"].get("answer")==dict(done=False, bound=False, schema=None) and
              good_query(row["query"],signed,True), tag+" begin or provisional answer")
        end = row["end"]
        req = end["req"]
        check(len(req)==1 and pinned(req,signed) and probe(req[0]) and
              req[0][0]==("GET" if signed else "HEAD"),tag+" physical recheck")
        if mutate:
            check(rejected(end) and req and req[0][3]==412 and quarantine(row["sticky"]),tag+" refusal")
        else:
            check(end.get("answer")==dict(done=True,bound=True,schema="skarve_http_query_verification_v1"),
                  tag+" final proof")


def warm(data, check):
    changes = data["warm_changes"]
    must(len(changes)==4 and {(r["signed"],r["immutable"]) for r in changes}==
         {(s,i) for s in (False,True) for i in (False,True)}, "Missing warmed-reader checks")
    for row in changes:
        signed,imm = row["signed"],row["immutable"]
        label = f"warm change signed={signed} immutable={imm}"
        check(cached(row["start"]) and good_query(row["first"],signed,imm), label+" first")
        if imm:
            check(cached(row["reuse"]), label+" trusted repeat")
        else:
            check(rejected(row["next"]) and not row["next"]["req"],label+" invalidated")
        failure = row["next"] if imm else row["reuse"]
        check(rejected(failure) and pinned(failure["req"],signed) and
              any(r[3:6]==[412,1,2] and (payload(r) if imm else probe(r)) for r in failure["req"]),
              label+" first physical operation")
        check(quarantine(row["sticky"]),label+" quarantine")


def score(tag="remote-repeat"):
    corrected = tag=="remote-repeat"
    must(corrected or tag=="remote060", "Wrong remote run")
    meta = rec.validated(tag)
    raw = read_json(rec.PUBLIC/tag/"probes.json")
    must(raw["library"]==meta["binaries"]["libraster_engine.so"] and raw["sha"]==SHA and
         raw["files"]=={k:sha256(git("show",meta["driver"]+":"+FOLDER+k)).hexdigest() for k in remote.FILES} and
         raw["recipe"]==dict(bands=20,chunk_edge=128,predictor="byte_delta_v1") and
         raw["rounds"]==5 and raw["latency_ms"]==12, "Unidentified remote study")
    expected = sums(remote.SMALL)
    large = sums(remote.LARGE)
    report = dict(source=meta["run"], latency_ms=raw["latency_ms"], wire_comparison=corrected, errors=[], cold=[], formats={})
    for kind in ("geotiff","skv"):
        data = raw[kind]

        def check(ok,text):
            if not ok:
                report["errors"].append(kind+" "+text)

        initial = validate_initial(data,kind,expected,large,check,corrected)
        report["cold"].extend(timings(data,kind,check))
        must(set(data["alternate"])=={"file","base64","pinned","short","exact"}, "Missing transport")
        for key,row in data["alternate"].items():
            check(cached(row["start"]) and good_query(row.get("query",{}),True,key=="pinned"),
                  "alternative "+key)
        for key in ["plain","signed"]:
            for mode in ["default","explicit_false","immutable","opt_out"]:
                item = data["table"][key+"-"+mode]
                check((rejected(item) and not item["req"]) if mode=="opt_out" else
                      good_query(item,key=="signed",mode=="immutable"),"zonal_stats "+key+" "+mode)
        count = refusals(data,kind,check)
        failures = mutations(data,check)
        transactions(data,check)
        if corrected:
            warm(data,check)
        node = data["node"]
        check(node["safe"] and node["exit"]==0 and node["same"] and node["sums"]==node["table"]==expected
              and node["corrupt"] and node["mixed"] and node["weak"] and node["req"] and
              pinned(node["req"],True) and all(payload(r) for r in node["req"]), "Node Python transfer")
        check(not data["leftover"],"unattributed HTTP")
        report["formats"][kind] = dict(**initial, rejected_cases=count, mutation_cases=len(data["mutations"]),
            explicit=len(data["transactions"]), mutation_412=failures, node=node.get("runtime"))
    return report


if __name__=="__main__":
    import sys
    print(json.dumps(score(*sys.argv[1:]),indent=2))
