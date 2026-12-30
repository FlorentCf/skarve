"""Two extra executions of the original 36 unseen comparisons. Descriptive only."""
from collections import Counter, defaultdict
from statistics import median

from candidate516 import HERE
from provenance516 import REPLICATION, folder_for
from review516 import must,read_json
from repeats516 import LAUNCHES,PAIRS,worker
from select516 import key


def costs(tag,estimates):
    """Use medians of equally weighted launch medians for resource counts."""
    raw = read_json(folder_for(tag)/"probes.json")
    groups = defaultdict(lambda:defaultdict(list))
    for row in raw["trials"]:
        if row["rep"]:
            groups[row["idx"],row["engine"]][row["launch"]].append(row)
    result = []
    for i,rec in enumerate(estimates):
        must(key(rec)==key(raw["entries"][i]),"Wrong panel order")
        record = dict(worker=tag,run=rec["run"],**raw["entries"][i],change_pct=rec["change_pct"],
                      result=rec["result"])
        for side,method in [("current",rec["method"]),("reference",rec["reference"])]:
            launches = groups.pop((i,method))
            must(set(launches)==set(range(LAUNCHES)) and all(len(v)==PAIRS for v in launches.values()),
                 "Missing resource counts")
            for metric in ("ms","cpu_ms","logical_read","physical_read","rss_mib"):
                value = median(median(r[metric] for r in one) for one in launches.values())
                must(value>=0 and (metric=="physical_read" or value>0),"Unexpected process count")
                record[side+"_"+metric] = value
            must(record[side+"_ms"]==rec[side+"_ms"],"Incorrect time median")
        result.append(record)
    must(not groups,"Unreported process counts")
    return result


def score(signals):
    selection = read_json(HERE/"signals-unseen.json")
    main = [r for r in signals if r["panel"]=="unseen"]
    must(len(selection)==len(main)==36 and len(signals)==101,"Wrong held-out family")
    rows,launches,work = [],[],costs("fresh-unseen",main)
    def loss(measurements):
        return {key(t) for t in measurements if t["result"]=="loss"}
    first = loss(main)
    outcomes = []
    for tag in REPLICATION:
        tests,blocks,_ = worker(tag,selection,len(signals))
        must(list(map(key,tests))==list(map(key,main)),"Changed held-out family")
        rows.extend(tests)
        launches.extend(blocks)
        work.extend(costs(tag,tests))
        outcomes.append(loss(tests))
    both = outcomes[0]&outcomes[1]
    must(len(launches)==1512 and len(rows)==72 and len(work)==108,"Missing confirmation panel")
    return dict(launches=len(launches),pairs=len(launches)*PAIRS,main=len(first),
                repeated_on_both=len(both&first),repeated_on_one=len((outcomes[0]^outcomes[1])&first),
                only_main=len(first-outcomes[0]-outcomes[1]),
                other_both=len(both-first),result=dict(Counter(r["result"] for r in rows))),rows,launches,work
