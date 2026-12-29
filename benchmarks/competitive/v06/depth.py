"""Additional untimed controls prompted by code review of the frozen object."""
from pathlib import Path
import math
import sys

import numpy as np
import rasterio
import shapely
import skarve

from contract import CRS, CPUS, digest, stamps, encode
import contact_probe
import gate as g
import partition_probe as pp
from fixtures import collection, coverage, image, truth

FILES = ("depth.py", "contract.py", "gate.py", "fixtures.py", "../contact_probe.py", "../partition_probe.py")


def pad(path, orientation):
    """Same world geometry and raw valid pixels. Only the leading NoData margin changes."""
    import pyogrio
    edge = 2**22 - 6.
    base = edge - 6.
    step = math.ulp(edge)
    shapes = {}
    for j, role in enumerate(contact_probe.VALUES):
        for i in range(25):
            end = edge + i*step
            assert end-edge == i*step
            lo = 4e6+4+j
            if orientation=="north":
                geom = shapely.box(lo, base+4, lo+.5, end)
            else:
                geom = shapely.box(-end, lo, -base-4, lo+.5)
            shapes[f"{role}_{i}"] = geom
    gpkg = path/"zone.gpkg"
    pyogrio.raw.write(gpkg,np.array([a.wkb for a in shapes.values()],dtype=object),
                      [np.array(list(shapes),dtype=object)],["zone_id"],driver="GPKG",layer="zones",
                      crs=CRS,geometry_type="Polygon")
    _,_,geom,cols=pyogrio.raw.read(gpkg)
    assert list(cols[0])==list(shapes) and all(a.equals_exact(shapely.from_wkb(b),0)
                  for a,b in zip(shapes.values(),geom,strict=True))
    out = dict(edge=edge, step=step, ids=list(shapes), geometry=digest(b"".join(geom)), images={})
    for length in (8,16):
        root=path/str(length)
        root.mkdir()
        a=np.full((length,16),contact_probe.NODATA,dtype="int16")
        for j, values in enumerate(contact_probe.VALUES.values()):
            a[[length-5,length-6,length-7],4+j]=values
        if orientation=="north":
            tr=(4e6,1.,0.,base+length,0.,-1.)
        else:
            a=a.T[::-1].copy()
            tr=(-base-length,1.,0.,4e6+16,0.,-1.)
        tif=image(root/"source.tif",a,tr,nodata=contact_probe.NODATA)
        skv=tif.with_suffix(".skv")
        g.compile_tif(tif,skv,predictor="auto")
        rows=g.matrix(root,tif,skv,gpkg,list(contact_probe.FIELDS))
        singles={}
        with skarve.Skarve() as e:
            for raster in [tif,skv]:
                with e.infuse(raster) as src:
                    records=[]
                    for key, poly in shapes.items():
                        row=src.carve(poly.__geo_interface__,metrics=["sum","max"])["bands"][0]
                        records.append(dict(zone_id=key,sum=row.get("fractional_sum"),max=row.get("max")))
                    singles[raster.suffix[1:]]=g.store(records)
        out["images"][str(length)]=dict(tr=tr, shape=a.shape, raw=digest(a.tobytes()), trials=rows, carve=singles)
    return out


def partitions(path):
    with skarve.Skarve() as engine:
        files, meta = pp.rasters(path,engine)
    for edge in (64,256):
        name=f"auto{edge}"
        files[name]=path/(name+".skv")
        meta[name]=g.compile_tif(files["tiles"],files[name],predictor="auto",chunk_edge=edge,summaries=True)
    spec=pp.plan()
    polygons={k:shapely.geometry.shape(row["zone"]) for k,row in spec["cases"].items()}
    keys=collection(polygons)
    out=dict(inputs=meta,cases={})
    for edge in (64,128,256):
        dest=path/f"plan{edge}.skzp"
        with skarve.prepare_zones(keys, files["tiles"], tile_size=(edge,edge), include=g.ID, crs=CRS) as plan:
            plan.save(dest)
            with skarve.load_zones_plan(dest) as disk:
                for name,raster in files.items():
                    for n in CPUS:
                        for label, fields in [("simple",["count","sum","min","max"]),
                                               ("ranks",["count","sum","median","majority"]+
                                                [f"p{i}" for i in pp.PERCENT])]:
                            cfg=dict(threads=n)
                            out["cases"][f"{edge}/{name}/{n}/{label}"]=dict(
                                plan=g.table(plan.zonal_stats,raster,fields,**cfg),
                                disk=g.table(disk.zonal_stats,raster,fields,**cfg),
                                fresh=g.table(skarve.zonal_stats,keys,raster,fields,crs=CRS,include=g.ID,**cfg))
    return out


def projection(path):
    """Rectangle edges transform to straight lines in Mercator. Compare with PROJ."""
    import pyproj
    points = {"left":shapely.box(.15, .12, 1.53, 1.67), "right":shapely.box(.7, 1.2, 1.75, 1.78)}
    zones=collection(points)
    forward=pyproj.Transformer.from_crs(4326,3857,always_xy=True).transform
    moved={key:shapely.transform(poly,forward,interleaved=False) for key,poly in points.items()}
    pixel={key:shapely.transform(poly,lambda x:x/10000.) for key,poly in moved.items()}
    a=np.arange(400,dtype="int16").reshape(20,20)
    tr=(0.,10000.,0.,200000.,0.,-10000.)
    tif=image(path/"project.tif",a,tr)
    skv=tif.with_suffix(".skv")
    g.compile_tif(tif,skv,predictor="auto")
    raster_crs = "EPSG:4326"
    cells=coverage(pixel,20,20,0.,20.)
    fields=["sum","count","mean","max","min"]
    out=dict(oracle=g.store([{k:v for k,v in row.items() if k in ["zone_id",*fields]}
                            for row in truth(cells,a,a>=0)]), trials={},
             reject=g.negative(skarve.prepare_zones,zones,tif,crs=raster_crs,reproject=False))
    opts=dict(crs=raster_crs,reproject=True,include=g.ID)
    location=path/"moved.skzp"
    with skarve.prepare_zones(zones,tif,**opts) as p:
        p.save(location)
        with skarve.load_zones_plan(location) as loaded:
            for label,plan in [("ram",p),("disk",loaded)]:
                out[label]={k:plan.info[k] for k in ("grid","reproject","zones_crs","invalid_policy")}
            for src in (tif,skv):
                for n in CPUS:
                    out["trials"][f"{n}/{src.suffix[1:]}"]=dict(
                        fresh=g.table(skarve.zonal_stats,zones,src,fields,threads=n,**opts),
                        plan=g.table(p.zonal_stats,src,fields,threads=n),
                        disk=g.table(loaded.zonal_stats,src,fields,threads=n))
    return out


def areas(path):
    """Surface area from independent numerical quadrature on the WGS84 ellipsoid."""
    from numpy.polynomial.legendre import leggauss
    nodes,weights=leggauss(24)
    f=1/298.257223563
    eccentricity2=f*(2-f)
    def area(lat):
        phi=np.deg2rad(lat+.5*nodes)
        density=6378137.**2*(1-eccentricity2)*np.cos(phi)/(1-eccentricity2*np.sin(phi)**2)**2
        return float(np.sum(density*weights)*.5*math.radians(1.)**2)
    a=np.repeat(np.arange(1,17,dtype="int16")[:,None],16,1)
    weights=np.broadcast_to(np.array([area(67.5-i) for i in range(16)])[:,None],a.shape)
    crs="EPSG:4326"
    shapes={"all":shapely.box(10.,52.,26.,68.),"part":shapely.box(11.25,54.25,23.5,62.125)}
    zones=collection(shapes)
    cells=coverage(shapes,16,16,10.,68.)
    files=[]
    out={"refs":{}, "observed":{}}
    fields=["count","sum","mean","weights","weighted_sum","weighted_mean"]
    for tag,arr in (("normal",a),("masked",np.where(a%3==0,-9999,17-a).astype("int16"))):
        ref=truth(cells,arr,arr!=-9999,weights)
        out["refs"][tag]=g.store([{k:v for k,v in row.items() if k in ["zone_id",*fields]} for row in ref])
        tif=path/(tag+".tif")
        skv=tif.with_suffix(".skv")
        with rasterio.open(tif,"w",driver="GTiff",width=16,height=16,count=1,dtype="int16",
                           nodata=-9999,crs=crs,transform=rasterio.transform.from_origin(10.,68.,1.,1.)) as dst:
            dst.write(arr,1)
        g.compile_tif(tif,skv,predictor="auto")
        files.extend([tif,skv])
    dest=path/"area.skzp"
    with skarve.prepare_zones(zones,files[0],crs=crs,include=g.ID) as p:
        p.save(dest)
        with skarve.load_zones_plan(dest) as disk:
            for src in files:
                for n in CPUS[::-1]:
                    opts=dict(threads=n,weights="area")
                    out["observed"][f"{src.name}/{n}"]=dict(
                        plan=g.table(p.zonal_stats,src,fields,**opts),disk=g.table(disk.zonal_stats,src,fields,**opts),
                        fresh=g.table(skarve.zonal_stats,zones,src,fields,crs=crs,include=g.ID,**opts))
    return out


if __name__=="__main__":
    g.WORK, dest = map(Path,sys.argv[1:])
    g.TABLES = {}
    out = {}
    for label,fn,args in [("north",pad,("north",)), ("west",pad,("west",)), ("multi",partitions,()),
                          ("projection",projection,()), ("area",areas,())]:
        p=g.WORK/"audit"/label
        p.mkdir(parents=True)
        out[label]=g.observe(fn,p,*args)
    result=dict(**stamps(g.WORK,FILES),tables=g.TABLES,results=out)
    dest.write_text(encode(g.sanitize(result))+"\n")
