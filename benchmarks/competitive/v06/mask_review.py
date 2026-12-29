"""Explain the first discrepant projection on the masked Int16 holdout using integers."""
from collections import Counter
import struct

from contract import HERE, SHAPES, select
import design as d
from evidence import must, read_json


READERS=("exact-raster","terrio","terra-grid","exactextractr")


def values():
    """Quarter-cell coordinates for inner, height 389. Row zero is at the top."""
    denominator=full=0
    sums={k:[0,0] for k in (1,9)}
    for j in range(2,377):
        raster_row=388-j
        height=min(1506,4*j+4)-max(10,4*j)
        for x in range(1,633):
            width=min(2529,4*x+4)-max(5,4*x)
            weight=height*width
            valid=(x+3*raster_row)%17!=0
            full+=weight
            denominator+=weight*valid
            for b,entry in sums.items():
                sample=(3*x+raster_row-531*(b-1))%24001-12000
                entry[0]+=sample*weight*valid
                entry[1]+=sample*weight
    must(full==631*374*16 and denominator==222112*16,"Different mask area")
    for band,(masked,all_pixels) in sums.items():
        rounded,=struct.unpack("!f",struct.pack("!f",all_pixels/16))
        yield dict(band=band,masked=masked/16,unmasked=all_pixels/16,float32=rounded,
                   area=full/16,valid_area=denominator/16)


def score():
    reference={r["band"]:r for r in values()}
    checks=Counter()
    for r in read_json(HERE/"public/next-unseen/probes.json")["trials"]:
        name,shape=r["workload"].rsplit("-",1)
        if name!="smooth" or r["engine"] not in READERS:
            continue
        band=select(9,shape)[0]
        expected=reference[band]
        field="float32" if r["engine"]=="exactextractr" else "unmasked"
        must(r["status"]=="invalid" and r["check"]["first"]==[
            "inner",0,"sum",expected[field],expected["masked"]],"Changed Int16 discrepancy")
        checks[r["engine"],shape,r["cpus"]]+=1
    must(checks=={(k,s,c):14 for k in READERS for s in SHAPES for c in (1,4)},
         "Incomplete mask diagnosis")
    return list(reference.values())


if __name__=="__main__":
    print(score())
