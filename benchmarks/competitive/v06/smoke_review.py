"""Cross-check the small reproducer against the exact areas and every reported row."""
from fractions import Fraction
import re

import check_release as spot
from gate_review import authenticate
from evidence import must
from smoke import FILES


def review():
    meta,raw=authenticate("next-smoke")
    must(raw.keys()>={"results","exit"} and raw["exit"]==1 and raw["files"].keys()==set(FILES)
         and set(raw["results"])=={"4000002","4194294"},"Missing spot check")
    summary=[]
    for source,data in raw["results"].items():
        origin=int(source)
        first=spot.inspect_trial(origin,data)
        sha,renamed=data["files"]
        must(sha==renamed and re.fullmatch(r"[a-f0-9]{64}",sha),"Different named bytes")
        labels=[f"{label}-{extent}-{k}" for label in ("mask","rank") for extent in (2,10)
                for k in (0,4,5,6,7,8,9,22,23)]
        swapped=labels[:]
        swapped[0],swapped[-1]=swapped[-1],swapped[0]
        tables={(storage,k):v for storage,q in data["trials"].items() for k,v in q.items()}
        tables.update({("renamed",k):v for k,v in zip(("RAM","disk"),data["renamed"],strict=True)})
        missing=wrong=0
        for (storage,mode),rows in tables.items():
            for i,(tag,r) in enumerate(zip(labels,rows,strict=True)):
                role,reach,step=tag.split("-")
                k=int(step)
                skip=origin==4194294 and reach=="10" and 5<=k<=8
                wrong+=skip
                mass=Fraction(k,2**32) if k>4 and not skip else 0
                rank=role=="rank"
                expected=mass*8192+(Fraction(8199,2) if rank else 0)
                must(r["sum"]==expected,"Different integral")
                if storage!="renamed":
                    support=mass+int(rank)
                    value=8192 if support else None
                    must(r["count"]==support and r["min"]==(7 if rank else value) and
                         r["max"]==value and r["median"]==(7 if rank and not mass else value)
                         and r["mean"]==(float(expected/support) if support else None),"Different reduction")
                if mode=="disk":
                    must("key" not in r,"Changed file identity")
                    missing+=1
                else:
                    must(r["key"]==(swapped if storage=="renamed" else labels)[i],"RAM feature ID changed")
        must(len(tables)==8 and missing==108 and wrong==first["numerical"] and
             set(first["missing_ids"])=={".skv/disk",".tif/disk","swapped/disk"} and first["same_file"],
             "Unexpected reproducer verdict")
        summary.append(dict(**first,missing=missing,sha256=sha,rows=len(labels)*len(tables)))
    return dict(run=meta["run"],exit=raw["exit"],results=summary)


if __name__=="__main__":
    print(review())
