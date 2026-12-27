"""Restore the original GDAL auxiliary statistics before the two COG session series."""
from __future__ import annotations

import argparse
from hashlib import sha256
from pathlib import Path
import xml.etree.ElementTree as ET

from agreement import MANIFEST, ROOT
from evidence import must
from retile import check_copy
from run import sha
from sessions import COG_SHA, POP

SIDE=ROOT/"data/definitions/pop_statistics.xml"
PAM="d574c21c8558cc3132520a4d4e5f9080df0d66f40e94ecebc573857bac8d6087"
TILES="7148b55424d0912cea1b2d1ff3fb4de34fb928a40b73c48c039a247573a3c178"


def restore(work):
    src=work/MANIFEST["rasters"][POP]["path"]
    aux=Path(str(src)+".aux.xml")
    must(sha(SIDE)==PAM and sha(src)==MANIFEST["rasters"][POP]["sha256"],"Changed source or metadata")
    if aux.exists():
        must(sha(aux)==PAM,"Unexpected existing statistics")
    else:
        with aux.open("xb") as stream:
            stream.write(SIDE.read_bytes())
    return src


def payload(path):
    import rasterio
    with rasterio.open(path) as src:
        offset=int(src.get_tag_item("BLOCK_OFFSET_0_0","TIFF",bidx=1))
        tags=src.tags(1)
    with path.open("rb") as stream:
        stream.seek(offset)
        must(sha256(stream.read()).hexdigest()==TILES,"Different encoded tile payload")
    return offset,tags


def verify(work,cog):
    original=work/MANIFEST["rasters"][POP]["path"]
    clean=work/MANIFEST["rasters"]["pop-cog.tif"]["path"]
    must(sha(Path(str(original)+".aux.xml"))==PAM and sha(cog)==COG_SHA
         and sha(clean)==MANIFEST["rasters"]["pop-cog.tif"]["sha256"],"Wrong COG identity")
    a,b=payload(clean),payload(cog)
    expected={t.attrib["key"]:t.text for t in ET.parse(SIDE).iter("MDI")}
    must(b[0]-a[0]==440 and not a[1] and b[1]==expected,"Unexpected GDAL band statistics")
    check_copy(original,clean)
    check_copy(original,cog)
    return dict(sidecar=PAM,encoded=TILES,owned=COG_SHA,clean=sha(clean))


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("work",type=Path)
    p.add_argument("--verify",type=Path)
    args=p.parse_args()
    if args.verify:
        print(verify(args.work,args.verify))
    else:
        restore(args.work)
