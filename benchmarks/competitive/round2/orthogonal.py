"""Public multi-block and single-block parity test with changing arrays and files."""
from pathlib import Path
import sys

from runner import measure, sha
import ortho_cases as c
from contract import CRS, digest
from fixtures import image
import numpy as np
import shapely
import skarve

FILES = ("orthogonal.py","ortho_cases.py","../v06/contract.py","../v06/fixtures.py")
OPTS = dict(crs=CRS,include=["zone_id"])


def capture(work,fn):
    try:
        return fn()
    except Exception as exc:
        return dict(error=type(exc).__name__,reason=str(exc).replace(str(work),"{test}")[:220])


def run(work):
    geometry = c.cases()
    features = [c.feature(k,parts) for k,parts in geometry.items()]
    zones = dict(type="FeatureCollection",features=features)
    paths = {}
    out = dict(zones=digest(zones),inputs={},calls={},tables={},invalid={},areas={})
    clip = shapely.box(c.TR[0],c.TR[3]-c.H,c.TR[0]+c.W,c.TR[3])
    for f in features:
        geom = shapely.geometry.shape(f["geometry"])
        if not geom.is_valid:
            # Convert the two neighboring parts to their union for the area check only.
            geom = shapely.union_all(list(geom.geoms))
        out["areas"][f["properties"]["zone_id"]] = shapely.area(geom.intersection(clip))
    for layer in c.LAYERS:
        values = np.array([[c.cell(x,y,layer) for x in range(c.W)] for y in range(c.H)],dtype="<i2")
        block = image(work/(layer+".tif"),values,c.TR,nodata=c.NODATA,tiled=True)
        strip = image(work/(layer+"s.tif"),values,c.TR,nodata=c.NODATA)
        source = paths[layer] = {"tile":block,"strip":strip,"array":values}
        desc = out["inputs"][layer] = dict(raw=digest(values.tobytes()),tile=sha(block),strip=sha(strip))
        with skarve.Skarve() as engine, engine.infuse(block) as raster:
            for n in (64,256):
                key = "skv"+str(n)
                skv = work/(layer+key+".skv")
                receipt = raster.compile(str(skv),chunk_edge=n,predictor="auto",summaries=True)
                engine.verify_skv(str(skv))
                source[key] = skv
                desc[key] = dict(file=sha(skv),chunk=receipt["chunk_edge"],predictor=receipt["predictor"])

    def store(key,fn):
        rows = capture(work,fn)
        fingerprint = digest(rows)
        out["tables"][fingerprint] = rows
        out["calls"][key] = fingerprint

    reference = paths["all"]["tile"]
    for n in (1,4):
        for layer,sources in paths.items():
            for kind,path in sources.items():
                opts = dict(threads=n,output="records")
                if kind=="array":
                    opts.update(transform=c.TR,raster_crs=CRS,nodata=c.NODATA)
                for mode,fields in (("sum",["sum"]),("full",c.FIELDS)):
                    store(f"{layer}/{kind}/{n}/{mode}/fresh",
                          lambda:skarve.zonal_stats(zones,path,fields,**OPTS,**opts))
    out["plans"] = {}
    for tile in c.TILES:
        for build in (1,4):
            label = f"{tile[0]}x{tile[1]}/{build}"
            dest = work/f"{tile[0]}-{build}.skzp"
            def prepare():
                with skarve.prepare_zones(zones,reference,tile_size=tile,threads=build,**OPTS) as plan:
                    plan.save(dest)
                    with skarve.load_zones_plan(dest) as disk:
                        for name,obj in (("memory",plan),("disk",disk)):
                            for layer,sources in paths.items():
                                for kind,path in sources.items():
                                    for n in (1,4):
                                        opts = dict(threads=n,output="records")
                                        if kind=="array":
                                            opts.update(transform=c.TR,raster_crs=CRS,nodata=c.NODATA)
                                        store(f"{layer}/{kind}/{n}/full/{name}/{label}",
                                              lambda:obj.zonal_stats(path,c.FIELDS,**opts))
                        return dict(file=sha(dest),info={k:plan.info[k] for k in
                                    ("tiles","pieces","rows","tile_size","touching","empty","included_columns")})
            out["plans"][label] = capture(work,prepare)
    for k,parts in c.invalid().items():
        bad = dict(type="FeatureCollection",features=[features[0],c.feature(k,parts)])
        def build_bad():
            with skarve.prepare_zones(bad,reference,**OPTS) as obj:
                return dict(accepted=obj.rows)
        out["invalid"][k] = dict(
            fresh=capture(work,lambda:skarve.zonal_stats(bad,reference,["sum"],output="records",**OPTS)),
            prepare=capture(work,build_bad))
    return out


if __name__=="__main__":
    work,dest = map(Path,sys.argv[1:])
    measure(work,dest,FILES,run)
