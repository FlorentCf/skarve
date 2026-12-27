"""Run coarse-grid checks under explicit, noninterchangeable area rules."""
from __future__ import annotations

import argparse
from importlib.metadata import version
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
PROFILES = {"skarve":"plane", "skarve-spherical":"lonlat_sphere",
            "geohalo":"plane","geohalo-physical":"whole_cells",
            "xagg-for_loop":"ease_north","xagg-dot_product":"ease_north","xagg-numba":"ease_north",
            "xesmf":"great_circles"}


def as_table(names,values):
    if values.shape!=(15,20) or len(names)!=len(set(names)) or len(names)!=15:
        raise ValueError("Unexpected table shape or duplicate IDs")
    return dict(zip(names,values.tolist(),strict=True))


def climate(folder):
    """Use a separate, locked interpreter with ESMF. The inputs have no masks."""
    import geopandas as gpd
    import numpy as np
    import shapely
    import xagg
    import xarray as xr
    import xesmf

    vectors = json.loads((folder/"geo.json").read_bytes())
    arrays = np.load(folder/"sample.npz",allow_pickle=False)
    names = list(vectors)
    frame = gpd.GeoDataFrame(dict(zone_id=names),geometry=[shapely.geometry.shape(g) for g in vectors.values()],
                              crs="EPSG:4326")
    data = xr.Dataset({"temp":(("band","lat","lon"), arrays["values"])},
                      coords=dict(lat=arrays["lats"],lon=arrays["lons"],band=np.arange(20)))
    result = {}
    for impl in ("for_loop","dot_product","numba"):
        x = data.copy(deep=True)
        weights = xagg.pixel_overlaps(x,frame.copy(),impl="for_loop" if impl=="numba" else impl,silent=True)
        out = xagg.aggregate(x,weights,impl=impl,silent=True).to_dataset()
        if list(out.zone_id.values)!=names or list(out.band.values)!=list(range(20)):
            raise ValueError("Reordered xagg outputs")
        result["xagg-"+impl] = as_table(names,out.temp.transpose("poly_idx","band").values)
    bounded = data.assign_coords(lat_b=arrays["lat_b"],lon_b=arrays["lon_b"])
    reader = xesmf.SpatialAverager(bounded,list(frame.geometry),geom_dim_name="region")
    out = reader(data.temp)
    if list(out.band.values)!=list(range(20)):
        raise ValueError("Reordered xESMF output")
    result["xesmf"] = as_table(names,out.transpose("region","band").values)
    info = {k:version(k) for k in ("xagg","xesmf","esmpy","xarray","shapely","numpy","geopandas")}
    (folder/"result.json").write_text(json.dumps(dict(output=result,versions=info),allow_nan=False))


def local(values,transform,polygons,scratch,climate_env):
    import geohalo
    import geopandas as gpd
    import numpy as np
    import skarve
    names = list(polygons)
    geo = {k:poly.__geo_interface__ for k,poly in polygons.items()}
    lat_b = transform.f + transform.e*np.arange(values.shape[1]+1)
    lon_b = transform.c + transform.a*np.arange(values.shape[2]+1)
    lat_b = lat_b[::-1]
    lats = (lat_b[1:]+lat_b[:-1])/2
    lons = (lon_b[1:]+lon_b[:-1])/2
    stack = np.ascontiguousarray(values[:,::-1,:])
    # Pass a lossless array, including the same centers and corner coordinates.
    np.savez(scratch/"sample.npz",values=stack,lats=lats,lons=lons,lat_b=lat_b,lon_b=lon_b)
    (scratch/"geo.json").write_text(json.dumps(geo,allow_nan=False))
    env = {k:v for k,v in os.environ.items() if k in ("LANG","HOME","TMPDIR","PATH")}
    env.update(PROJ_NETWORK="OFF",OPENBLAS_NUM_THREADS="1",MKL_NUM_THREADS="1",NUMBA_NUM_THREADS="1",
               OMP_NUM_THREADS="1",NUMEXPR_NUM_THREADS="1")
    subprocess.run([climate_env/"bin/python","-B",Path(__file__).resolve(),"--climate",scratch],
                   cwd=scratch,env=env,check=True)
    records = json.loads((scratch/"result.json").read_bytes())
    output = records["output"]
    records["versions"]["geohalo"] = version("geohalo")
    shapes = gpd.GeoSeries(list(polygons.values()),index=names,crs="EPSG:4326")
    for physical in (False,True):
        stencil = geohalo.Stencil.compute(lats,lons,shapes,spherical_correction=physical)
        if stencil.keys.tolist()!=names:
            raise ValueError("Different GeoHalo row order")
        w = stencil.occupancy_matrix
        averages = (w @ stack.reshape(len(stack),-1).T)/w.sum(axis=1).A1[:,None]
        output["geohalo-physical" if physical else "geohalo"] = as_table(names,averages)
    plane = output["skarve"] = {}
    sphere = output["skarve-spherical"] = {}
    with skarve.Skarve() as engine:
        with engine.infuse_array(values,transform,"EPSG:4326") as layer:
            for k,geometry in geo.items():
                answer = layer.carve(geometry,metrics=["mean"])
                plane[k] = [band["coverage_weighted_mean"] for band in answer["bands"]]
        # Extensive values are required for spherical mass. Cell area is
        # proportional to cosine at the center on this uniform angular grid.
        # Apply the same coefficient to both numerator and valid support.
        area = np.broadcast_to(np.cos(np.deg2rad(lats[::-1,None])),values.shape[1:]).copy()

        def mass(arr):
            with engine.infuse_array(arr,transform,"EPSG:4326") as layer:
                return {k:engine.measure_spherical(g,source=layer.id)["mass"] for k,g in geo.items()}

        support = mass(area)
        totals = [mass(area*observations) for observations in values]
        for k in names:
            sphere[k] = [v[k]/support[k] for v in totals]
    return records


def collect(args):
    os.environ["SKARVE_LIBRARY"] = str(args.library.resolve())
    sys.path[:0] = [str(args.bindings.resolve()),str(args.operators.resolve())]
    from run import sha
    from weather_models import diagnostic,load,reference

    values,a,polygons = load(args.work)
    refs = reference(values,a,polygons)
    with tempfile.TemporaryDirectory() as work:
        result = local(values,a,polygons,Path(work),args.climate_env.resolve())
    if set(result["output"])!=set(PROFILES):
        raise ValueError("Missing or unexpected output")
    result.update(**refs,library=sha(args.library),lock=sha(ROOT/"env/weather-linux-64.lock"),
                  profiles=PROFILES,errors={})
    for method,table in result["output"].items():
        summary = result["errors"][method] = diagnostic(table,refs["models"])
        print(method,PROFILES[method],summary[PROFILES[method]],flush=True)
    content = json.dumps(result,allow_nan=False,indent=2)+"\n"
    with args.output.open("x") as stream:
        stream.write(content)


if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="--climate":
        climate(Path(sys.argv[2]))
    else:
        p = argparse.ArgumentParser(description=__doc__)
        for key in ("work","output","operators","climate-env","library","bindings"):
            p.add_argument("--"+key,type=Path,required=True)
        collect(p.parse_args())
