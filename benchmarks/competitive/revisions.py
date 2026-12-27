"""Place the two decision families side by side, without timing across versions."""
from __future__ import annotations

from evidence import must
from inference import PLAN
from study import CANDIDATE, PRELIMINARY, DATA, key, local, resolve


def baseline():
    def read(study,prefix):
        return local(study, DATA/"measured"/(prefix+"-"+PRELIMINARY[:7]),
                     DATA/"build",candidate=PRELIMINARY)
    first = read("primary","closed")
    second = read("confirm","confirm") if first["confirmation"] else None
    return resolve(first,second,candidate=PRELIMINARY)


def indexed(rows,revision):
    observed = {}
    for r in rows:
        stem = {"primary":"closed","confirmation":"confirm"}[r["stage"]]
        must(r["series"]==stem+"-"+revision[:7] and key(r) not in observed,
             "Wrong revision or duplicate slot")
        observed[key(r)] = r
    must(len(observed)==PLAN["family_size"], "Incomplete decision family")
    return observed


def compare(original,release):
    early = indexed(original,PRELIMINARY)
    final = indexed(release,CANDIDATE)
    must(early.keys()==final.keys(), "Different comparison slots")
    for k in sorted(final):
        old,new = early[k],final[k]
        row = dict(zip(("case","cpus","target","rival"),k,strict=True))
        for word,data in [("preliminary",old),("release",new)]:
            for name in ("series","stage","triggered","n","verdict","conflict"):
                row[word+"_"+name] = data[name]
            for name in ("ratio","simultaneous"):
                row[word+"_"+name] = data[name] if data["n"] else None
        row["decision_changed"] = old["verdict"]!=new["verdict"]
        row["opposite_decision"] = {old["verdict"],new["verdict"]}=={"win","loss"}
        yield row
