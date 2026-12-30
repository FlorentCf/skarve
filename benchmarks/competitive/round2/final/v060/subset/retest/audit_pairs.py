"""Independent arithmetic cross-check from public trials. No scoring modules required."""
from collections import defaultdict
import csv
from fractions import Fraction
import json
from math import comb
from pathlib import Path
from statistics import median
import sys


HERE = Path(__file__).resolve().parent
EARLIER_LOSSES = HERE.parent
PRIOR_SELECTION = 101
BASE = "c49fa75d281e2b8d934fb5c1d5bd436eee02842f"
BUILD = "8a91b079d5c5652b2430c2292e8ede65ce8dfb0c"
SLOW, FAST = Fraction(20,21), Fraction(21,20)


def identity(r):
    return r["case"],r["shape"],int(r["cpus"]),r.get("reference","rc-direct")


def ratios(pairs):
    return [Fraction(str(b))/Fraction(str(a)) for a,b in pairs]


def estimate(samples, count):
    ordered = sorted(samples)
    n = len(ordered)
    k = 0
    mass = 0
    for i in range(n//2):
        mass += comb(n,i)
        if mass*40*count > 2**n:
            break
        k += 1
    assert k and ordered[0]>0
    low,high = ordered[k-1],ordered[-k]
    decision = ("win" if low>FAST else "loss" if high<SLOW else
                "equivalent" if low>=SLOW and high<=FAST else "inconclusive")
    return median(ordered),low,high,decision


def verify_interval(row,samples,count):
    mid,lo,hi,d = estimate(samples,count)
    assert row["result"]==d
    assert [float(row[k]) for k in ("ratio","lower","upper","change_pct")]==list(
        map(float,[mid,lo,hi,(1/mid-1)*100]))
    if "point_result" in row:
        _,a,b,c = estimate(samples,1)
        assert [float(row["point_lower"]),float(row["point_upper"]),row["point_result"]]==[float(a),float(b),c]
    return mid,lo,hi,d


def clocks(trials):
    times = defaultdict(dict)
    for r in trials:
        assert r["mapped"]==(BASE if r["engine"].startswith("rc-") else BUILD)
        assert r["ok"] and r["check"]["valid"] and r["check"]["mismatches"]==0
        if r["rep"]:
            key = r["workload"],r["cpus"],r.get("idx"),r.get("launch",0),r["rep"]
            assert r["engine"] not in times[key]
            times[key][r["engine"]] = r["ms"]
    return times


def read(folder,name):
    with (folder/(name+".csv")).open(newline="") as f:
        return list(csv.DictReader(f))


def raw(name):
    return json.loads((HERE/"public"/name/"probes.json").read_text())


def admin(folder):
    trials = raw("final-admin")["trials"]
    rows = read(folder,"pairs")
    record = json.loads((folder/"summary.json").read_text())["admin"]["results"]
    assert len(trials)==372 and len(rows)==186 and len(record)==3
    for method,entry in record.items():
        table = {(r["revision"],r["rep"]):r["ms"] for r in trials if r["method"]==method}
        assert len(table)==124
        data = [(table[BUILD,i],table[BASE,i]) for i in range(1,62)]
        for row in rows:
            if row["method"]==method:
                i = int(row["rep"])
                assert table[BUILD,i]==float(row["candidate_ms"]) and table[BASE,i]==float(row["previous_ms"])
        assert [median(v) for v in zip(*data)] == [entry["candidate_ms"],entry["previous_ms"]]
        mid,lo,hi,d = estimate(ratios(data),3)
        assert [float(mid),float(lo),float(hi),d]==[entry[k] for k in ("ratio","lower","upper","verdict")]
        assert entry["excludes_over_5"]==(lo>SLOW)


def initial(folder):
    rows = read(folder,"layouts")+read(folder,"direct")
    required = {identity(t) for t in read(HERE.parent,"signals")}
    assert len(required)==PRIOR_SELECTION and len(rows)==len(set(map(identity,rows)))==432
    for panel in ("known","unseen","belgium"):
        data = clocks(raw("layout-"+panel)["trials"])
        assert len(data)==24*61
        for row in rows:
            if row["panel"]!=panel:
                continue
            name,bands,cpu,reference = identity(row)
            target = "direct" if reference=="rc-direct" else "default"
            rounds = [data[name+"-"+bands,cpu,None,0,i] for i in range(1,62)]
            assert all(len(rr)==8 for rr in rounds)
            observations = ratios((rr[target],rr[reference]) for rr in rounds)
            mid,_,_,_ = verify_interval(row,observations,72 if target=="direct" else 360)
            assert float(row["default_ms"])==median(rr[target] for rr in rounds)
            assert float(row["reference_ms"])==median(rr[reference] for rr in rounds)
            if mid<SLOW or reference.startswith("rc-"):
                required.add(identity(row))
    return required


def diagnostic(folder):
    rows = read(folder,"stability")
    jobs = json.loads((folder/"stability-runs.json").read_text())
    assert len(rows)==len(jobs)*216
    for job in jobs:
        times = clocks(json.loads((HERE/job["folder"]/"probes.json").read_text())["trials"])
        current = [r for r in rows if int(r["run"])==job["source"]]
        assert len(current)==len(set(map(identity,current)))==144
        for r in current:
            name,shape,cpu,ref = identity(r)
            target = "direct" if ref=="rc-direct" else "default"
            pairs = [times[name+"-"+shape,cpu,None,0,i] for i in range(1,62)]
            samples = ratios((t[target],t[ref]) for t in pairs)
            verify_interval(r,samples,72 if target=="direct" else 360)
    print(f"Checked {len(jobs)} supplemental studies with 144 comparisons each.")


def recheck(folder):
    expected = initial(folder)
    main = read(folder,"signals")
    assert set(map(identity,main))==expected and len(main)==len(expected)
    all_rows = main+read(folder,"supplemental")+read(folder,"direct-repeats")+read(folder,"grid-repeats")
    def index(r):
        return identity(r)+(int(r["run"]),)
    tests = {index(r):r for r in all_rows}
    starts = {index(r)+(int(r["launch"]),):r for f in
              ("launches","extra-launches","direct-launches","grid-launches") for r in read(folder,f)}
    assert len(tests)==len(all_rows)==len(main)+108 and len(starts)==21*len(tests)
    workers = defaultdict(list)
    main_losses,a,b = set(),set(),set()
    paired = 0
    for job in json.loads((folder/"runs.json").read_text()):
        tag = job["study"]
        if not tag.startswith("fresh-"):
            continue
        data = raw(tag)
        records = clocks(data["trials"])
        assert len(records)==len(data["entries"])*21*9
        for i,rec in enumerate(data["entries"]):
            setting = identity(rec)
            key = setting+(job["source"],)
            row = tests.pop(key)
            samples = []
            times = defaultdict(list)
            tar,ref = rec["method"],rec["reference"]
            for n in range(21):
                launch = starts.pop(key+(n,))
                rd = [records[setting[0]+"-"+setting[1],setting[2],i,n,j] for j in range(1,10)]
                sample = median(ratios((r[tar],r[ref]) for r in rd))
                assert float(sample)==float(launch["ratio"])
                samples.append(sample)
                for side,field in [(tar,"current_ms"),(ref,"reference_ms")]:
                    times[side].append(median(r[side] for r in rd))
                    assert times[side][-1]==float(launch[field])
                paired += 9
            assert median(times[tar])==float(row["current_ms"])
            assert median(times[ref])==float(row["reference_ms"])
            supplemental = tag.startswith(("fresh-direct-","fresh-grid-"))
            m = 24 if supplemental else 4 if tag.startswith("fresh-stores-") else len(main)
            _,_,_,decision = verify_interval(row,samples,m)
            if decision=="loss":
                if supplemental:
                    (a if tag.endswith("-a") else b).add(setting)
                elif m==len(main):
                    main_losses.add(setting)
            workers[setting].append(samples)
    assert not tests and not starts and paired==(len(main)+108)*189
    prior = {identity(t) for t in read(EARLIER_LOSSES,"ledger") if t["regression"]=="True"}
    assert len(prior)==8 and set(map(identity,read(folder,"margins")))==prior
    cleared = 0
    for file,count in [("stores",4),("margins",8)]:
        for record in read(folder,file):
            k = identity(record)
            sets = workers[k]
            assert len(sets)==3
            _,low,_,_ = verify_interval(record,sum(sets,[]),count)
            passed = min(low,*map(median,sets))>SLOW
            assert passed==(record["cleared"]=="True")
            if count==8 or k[1:3]==("last",1):
                cleared += int(passed)
    full = read(folder,"ledger")
    assert len(full)==len(set(map(identity,full)))==432
    losses = main_losses | (a & b)
    regressions = {k for k in losses if k[-1].startswith("rc-")}
    assert losses=={identity(r) for r in full if r["confirmed_by"]}
    assert regressions=={identity(r) for r in full if r["regression"]=="True"}
    print(f"Checked 183 admin and 432 × 61 initial comparisons. Recomputed {paired:,} fresh pairs.")
    print(f"Cleared {cleared}/9 targets. Confirmed {len(losses)} losses including {len(regressions)} version regressions.")


if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Run with Python assertions enabled")
    folder = Path(sys.argv[1]) if len(sys.argv)>1 else HERE
    admin(folder)
    recheck(folder)
    diagnostic(folder)
