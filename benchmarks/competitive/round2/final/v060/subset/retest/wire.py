"""Score both revised default and preserved fixed-edge HTTP runs using the corrected probes."""
from hashlib import sha256
from revision import SHA
from review516 import rec,read_json,must
from remote_review import (
    remote, git, FOLDER, sums, validate_initial, timings, cached, good_query, rejected,
    refusals, mutations, transactions, warm, pinned, payload,
)


def score(tag):
    corrected = True
    must(tag in ("remote-repeat","remote-128"),"Wrong HTTP test")
    edge = 256 if tag=="remote-repeat" else 128
    meta = rec.validated(tag)
    raw = read_json(rec.PUBLIC/tag/"probes.json")
    must(raw["library"]==meta["binaries"]["libraster_engine.so"] and raw["sha"]==SHA and
         raw["files"]=={k:sha256(git("show",meta["driver"]+":"+FOLDER+k)).hexdigest() for k in remote.FILES} and
         raw["recipe"]==dict(bands=20,chunk_edge=edge,predictor="byte_delta_v1") and
         raw["rounds"]==5 and raw["latency_ms"]==12, "Unidentified remote study")
    expected = sums(remote.SMALL)
    large = sums(remote.LARGE)
    report = dict(source=meta["run"], edge=edge, latency_ms=raw["latency_ms"], wire_comparison=corrected, errors=[], cold=[], formats={})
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
