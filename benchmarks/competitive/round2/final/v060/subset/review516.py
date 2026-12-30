"""Replay all inherited correctness gates and the independent local controls."""
from hashlib import sha256
import itertools
import json
import re
import sys

from candidate516 import BASE, HERE, OLD, ROOT, SHA, original
import controls060 as ctr
from controls060 import must, rec, read_json
import replay060 as prior
import remote_review
import review060
import local516 as probe

# The existing drivers validate the old 3071aa4 reader, c49fa75 approved release
# and 23155a0 negative control separately. Redirect only the new record directory.
rec.PUBLIC = HERE/"public"
prior.HERE = HERE
rec.contract.BASE = original.RC
must(rec.SHA==SHA and ctr.speed_review.OBJECTS==(BASE,SHA) and prior.previous.SHA==SHA
     and review060.HERE==OLD, "Unexpected archived binding")


def stamp(rows):
    changes = ["overwrite","mode","replace","append","truncate","unlink","directory"]
    ops = ["cold","warm","summary","window","query","budget","transaction"]
    errors = []
    observed = dict(mutations=0, callbacks=0, late_cache=0, visits=0, samples=0, reads=0, errors=errors)
    for edge,row in zip([128,256],rows,strict=True):
        must(row["edge"]==edge, "Unexpected tile")
        for (change,op),result in zip(itertools.product(changes,ops),row["mutations"],strict=True):
            must(result[:2]==[change,op],"Missing mutation")
            if result[2:]!=[True,[True]*3]:
                errors.append(f"{edge} {change} {op}")
            observed["mutations"] += 1
        for keys,item in zip(itertools.product([False,True],repeat=2),row["inside"],strict=True):
            warm,transaction,rejected,calls,closed,recovered = item
            must((warm,transaction)==keys, "Wrong callback sequence")
            observed["callbacks"] += 1
            if (not closed or recovered!=[True]*3 or
                (not rejected and (not warm or calls!=0)) or (rejected and calls is not None)):
                errors.append(f"{edge} late write {keys}")
            observed["late_cache"] += int(not rejected)
        threads = row["concurrent"]
        must(len(threads)==4 and sum(t[1] for t in threads)>0, "Empty concurrent run")
        for worker,(samples,reads,visits) in enumerate(threads):
            expected = 0
            nx,ny = ((n+edge-1)//edge for n in (527,389))
            for i in range(48):
                tile = (i//2 + (worker if i%2 else 0))%(nx*ny)
                x,y = tile%nx*edge,tile//nx*edge
                w,h = min(edge,527-x),min(edge,389-y)
                for b in (19,0,13,6):
                    for j in (0,w-1,(h-1)*w,w*h//2,w*h-1):
                        expected += (x+j%w+3*(y+j//w)+11*b)%29!=0
            must(visits==48 and expected==samples and 0<=reads<=4*visits, "Missing concurrent reads")
            for key,count in zip(["visits","samples","reads"],[visits,samples,reads],strict=True):
                observed[key] += count
    return observed


def numeric(raw,arrays=False):
    """Count every slot, recomputing input-only oracle hashes with --arrays."""
    changes,against,bythread,errors = 0,0,0,[]
    total, calls, worst, mismatches = 0,0,0.,0
    names = {name+suffix for name in probe.IMAGES for suffix in
             [".tif",*[f"-{edge}.skv" for edge in probe.EDGES]]}
    for obj in [BASE,SHA]:
        must(set(raw[obj]["numbers"])==names, "Missing local grids")
    for kind in probe.IMAGES:
        refs = probe.expected(kind) if arrays else None
        for name in sorted(k for k in names if k.startswith(kind)):
            old,new = [raw[obj]["numbers"][name] for obj in [BASE,SHA]]
            must(re.fullmatch("[0-9a-f]{64}",new["digest"]) and
                 (name.endswith("skv") or new["digest"]==old["digest"]), "Different TIFF input")
            plan = itertools.product(probe.areas(),probe.SELECTIONS,(1,4))
            for (case,selection,cpu),a,b in zip(plan,old["checks"],new["checks"],strict=True):
                ids = probe.c.select(probe.N,selection)
                n = len(probe.areas()[case])*len(ids)*6
                key = [case,selection,cpu,n]
                must(a[:4]==b[:4]==key and a[5]==b[5], "Changed area, band, worker or oracle")
                if refs is not None:
                    want = refs[case][:,[v-1 for v in ids],:]
                    must(sha256(want.tobytes()).hexdigest()==b[5],"Local oracle mismatch")
                for row in [a,b]:
                    must(all(re.fullmatch("[a-f0-9]{64}",v) for v in row[4:6]) and row[6]>=0,
                         "Missing output or reference")
                    worst = max(worst,row[6])
                    mismatches += row[7]
                    if row[7] or row[8] or row[6] > 1e-10 + 1e-12*probe.W*probe.H*120:
                        errors.append(f"{name}/{case}/{selection}/{cpu} oracle")
                total += n
                calls += 1
                against += b[4]!=b[5]
                changes += a[4]!=b[4]
                if cpu==1:
                    single = b[4]
                else:
                    bythread += b[4]!=single
    if changes or bythread:
        errors.append("Different output fingerprints by version or thread count")
    return dict(calls_per_version=calls,slots_per_version=total,worst_absolute=worst,
                errors=errors,wrong=mismatches,different_from_oracle=against,
                by_version=changes,by_thread=bythread)


def local(arrays=False):
    meta = rec.validated("local516")
    raw = read_json(rec.PUBLIC/"local516/probes.json")
    must(raw["sha"]==SHA and raw["base"]==BASE and raw["seed"]==rec.contract.SEED and
         raw["binaries"]=={SHA:meta["binaries"]["libraster_engine.so"],BASE:meta["binaries"]["previous.so"]}
         and raw["files"]=={"contract.py":sha256((ROOT/"v06/contract.py").read_bytes()).hexdigest()}
         and raw["drivers"]=={f:sha256((HERE/f).read_bytes()).hexdigest()
                              for f in ["local516.py","stamp.rs","candidate516.py"]},
         "Wrong local control, build or driver")
    report = dict(source=meta["run"],current=stamp(raw[SHA]["stamps"]),previous=stamp(raw[BASE]["stamps"]),
                  numeric=numeric(raw,arrays))
    report["errors"] = [s for k in ("current","previous","numeric") for s in report[k]["errors"]]
    return report


def correctness(arrays=False):
    locked,extra = ctr.checks(arrays)
    costs = prior.http_history(locked["baseline"]["data"])
    api,remote,new = review060.surface(),remote_review.score(),local(arrays)
    errors = ctr.issues(locked,extra) + api["errors"] + remote["errors"] + new["errors"]
    return locked,extra,costs,api,remote,new,errors


if __name__=="__main__":
    arrays = "--arrays" in sys.argv
    if "--partial" in sys.argv:
        ctr.partial(arrays)
        for tag,fn in [("remote-repeat",remote_review.score),("surface060",review060.surface),
                       ("local516",lambda:local(arrays))]:
            if (rec.PUBLIC/tag/"receipt.json").exists():
                result = fn()
                print(tag,result if tag=="local516" else result["errors"])
    else:
        locked,extra,costs,api,remote,new,errors = correctness(arrays)
        print(json.dumps(dict(candidate=SHA,errors=errors,steps=locked["steps"]["checked"],
                    counts=locked["baseline"]["counts"],profiles=len(costs),rasters=api["rasters"],
                    formats=remote["formats"],local=new),indent=2))
        sys.exit(int(bool(errors)))
