"""Score the original five independent panels and their extensions on round two."""
import json
from fractions import Fraction
import re
import sys
import records as rec
from evidence import must
import check_release as spot
import depth_review
import extent_review
import gate_review
import metadata_review


def legacy_counts(locked):
    """Check pass denominators separately from invariance under repetition."""
    affine=locked["affine"]
    must(affine["rows"]==18144 and affine["observed"]==affine["valid"]==168 and
         not any(affine[k] for k in ("failed","wrong","orientation","changed")),"Affine gate changed")
    merges=locked["partitions"]["summary"]
    must(len(merges)==2 and all(r["merged"]==r["compared"]==2880 and
         r["omitted_incomplete"]==r["duplicate_rejected"]==120 and
         not any(r[k] for k in ("wrong","differs","failed","order_changes","incomplete")) for r in merges),
         "Partition gate changed")
    images=locked["challenge"]["passes"]
    must(len(images)==2 and all(not row["exceptions"] and row["codec"]["images"]==32 and
         row["codec"]["samples"]==34987546 and row["codec"]["rows"]==6336 and row["codec"]["windows"]==320
         and row["codec"]["table_differences"]==row["codec"]["window_differences"]==0 for row in images),
         "Codec gate changed")
    strips=locked["prefixes"]
    must(strips["identical_image_bytes"] and not strips["changed"] and
         len(strips["passes"])==2 and all(r["windows"]==216 and r["tables"]==72 for r in strips["passes"]),
         "Strip prefix gate changed")
    diagnostics=locked["probes"]
    must(diagnostics["identical"] and len(diagnostics["passes"])==1,"Changed repeat")
    first,=diagnostics["passes"]
    ranks=first["ranks"]
    must(diagnostics["findings"][0][1:]==[0,0] and ranks["table_rows"]==2352 and ranks["observed_rows"]==392
         and not any(v for k,v in ranks.items() if k.endswith("_wrong"))
         and not any(r["misses_over_4_ulp"] or r["losses"] for r in first["edges"].values())
         and not any(r["missing_above_4_ulp"] or r["loses"] for grid in first["contacts"].values()
                     for r in grid["first"].values()), "Legacy support, CLI or rank control changed")
    http=first["pairs"]
    shards=first["shards"]
    measured=[r for r in shards["trials"] if r["reader"] in ("carve","zonal_stats")]
    must(len(http)==25 and all(r["same_bytes"] and r["same_answer"] for r in http) and
         sum(r["carve"]["gets"]!=r["table"]["gets"] for r in http)==10 and first["duplicates"]==9 and
         shards["verified_operations"]==48 and len(measured)==4 and
         all(r["gets"]==[8,0] and r["requests"]==[10,2] and r["completed"]==2 for r in measured),
         "Remote-control findings changed")
    # This candidate issued fewer GETs on a subset of the old source-reader
    # profiles. Require identical byte counts and no additional overlap.
    prior=json.loads((rec.ARCHIVED/"export/gates.json").read_bytes())["locked"]["probes"]["passes"][0]
    reduced=[]
    for a,b in zip(prior["pairs"],http,strict=True):
        must((a["case"],a["policy"])==(b["case"],b["policy"]),"Changed HTTP profile")
        for op in ("carve","table"):
            old,new=a[op],b[op]
            must(new["gets"]<=old["gets"] and
                 all(old[k]==new[k] for k in ("body","duplicate","heads")),"Unexpected request costs")
            if new["gets"]<old["gets"]:
                reduced.append((a["case"],a["policy"],op,old["gets"],new["gets"]))
            if b["policy"].startswith("gap"):
                must(not new["duplicate"],"Payload overlap with explicit gap")
    must(len(reduced)==7 and all(e[2]=="carve" for e in reduced),"Changed GET reductions")
    must(all(r["vector"]["differences"]==0 and r["vector"]["ordered"]==3 and
             r["vector"]["invalid_rejections"]==3 for r in images),"Changed feature controls")
    return reduced



def standalone():
    meta,raw = rec.archived("next-smoke")
    must(raw.keys()>={"results","exit"} and raw["exit"] in (0,1)
         and set(raw["results"])=={"4000002","4194294"},"Missing spot check")
    checks = []
    for src,data in raw["results"].items():
        result = spot.inspect_trial(int(src),data)
        labels = [f"{role}-{stretch}-{k}" for role in ("mask","rank") for stretch in (2,10)
                  for k in (0,4,5,6,7,8,9,22,23)]
        swapped = labels[:]
        swapped[0],swapped[-1] = swapped[-1],swapped[0]
        tables = {(suffix,k):v for suffix,q in data["trials"].items() for k,v in q.items()}
        tables.update({("renamed",k):v for k,v in zip(("RAM","disk"),data["renamed"],strict=True)})
        missing=wrong=0
        for (storage,mode),rows in tables.items():
            for i,(tag,r) in enumerate(zip(labels,rows,strict=True)):
                role,_,step = tag.split("-")
                k = int(step)
                mass = Fraction(k,2**32) if k>4 else 0
                rank = role=="rank"
                total = mass*8192+(Fraction(8199,2) if rank else 0)
                support = mass+int(rank)
                value = 8192 if support else None
                want = dict(sum=total)
                if storage!="renamed":
                    want.update(count=support,min=7 if rank else value,max=value,
                                median=7 if rank and not mass else value,
                                mean=float(total/support) if support else None)
                wrong+=any(key not in r or r[key]!=v for key,v in want.items())
                missing+=r.get("key")!=(swapped if storage=="renamed" else labels)[i]
        must(len(tables)==8 and all(re.fullmatch(r"[a-f0-9]{64}",s) for s in data["files"]),
             "Incomplete small repro")
        checks.append(dict(**result,wrong=wrong,missing=missing,files=data["files"],rows=len(labels)*len(tables)))
    return dict(source=meta["run"],exit=raw["exit"],results=checks)


def replay(arrays=False):
    locked = rec.legacy(arrays)
    legacy_counts(locked)
    return dict(locked=locked,original=gate_review.score(),depth=depth_review.score(),
                extent=extent_review.score(),metadata=metadata_review.score(),standalone=standalone())


def problems(data):
    issues = []
    def require(ok,label):
        if not ok:
            issues.append(label)
    first = data["original"]
    for key in ("ties","layers","contacts","stacks","identity"):
        require(not first[key]["issues"],key)
    require(not first["stacks"]["layout_errors"] and not first["stacks"]["refusal"],"layout or refusal")
    require(not first["layers"]["fresh_differences"],"changing layers")
    check = first["identity"]
    require(not check["file_matches_renamed"] and not check["file_matches_reordered"],"unbound keys")
    require(check["has_budget_parameter"] and "budget" in check["max_bytes"].get("reason",""),"max_bytes")
    require(not data["metadata"]["issues"],"metadata")
    for group,names in (("extent",("east","south",*extent_review.KINDS)),
                        ("depth",("area","projection","multi","north","west"))):
        item = data[group]
        must(item.keys()==set(names)|{"source"},"Missing panel")
        for key in names:
            require(not item[key]["issues"],f"{group}/{key}")
    require(not data["depth"]["multi"]["fresh_differences"],"multichunk parity")
    require("error" in data["depth"]["projection"]["reject"],"CRS refusal")
    small = data["standalone"]
    require(small["exit"]==0 and all(not any(row[k] for k in (
        "missing","wrong","numerical","same_file","missing_ids")) for row in small["results"]),"check_release")
    return issues


if __name__=="__main__":
    if "--legacy" in sys.argv:
        data = rec.legacy("--arrays" in sys.argv)
        legacy_counts(data)
        print("Five locked diagnostic panels passed")
    else:
        data = replay("--arrays" in sys.argv)
        print(json.dumps(dict(issues=problems(data),data=data),indent=2,allow_nan=False))
