"""Independent small counterexamples and a definition audit of the Belgian synthetic cases.

Run with the competitor Python environment and the files created by sota/correctness.py.
Direct GDAL calls inspect the algorithm output before any CSV or adapter conversion.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
from fractions import Fraction
import json
import math
from pathlib import Path
import tempfile


def rank_points(values, masses, q):
    """Lower inverse CDF and the linear interpolation on distinct values used in exactextract 0.3.

    For ordered unique values with masses m_i, the adjacent knot spacing
    is (n-1-i) m_i + (i+1) m_{i+1}. Compute knots as rational numbers.
    """
    if not values:
        return None, None
    by_value = defaultdict(Fraction)
    for value, mass in zip(values, masses, strict=True):
        if not math.isfinite(value) or not math.isfinite(mass) or mass <= 0:
            raise ValueError("Expected finite values and positive masses")
        by_value[value] += Fraction(mass)
    x = sorted(by_value)
    m = [by_value[v] for v in x]
    n = len(x)
    at = Fraction(q)*sum(m)
    if not 0 <= q <= 1:
        raise ValueError("Invalid probability")
    cumul = Fraction()
    for i, weight in enumerate(m):
        cumul += weight
        if cumul >= at:
            lower = x[i]
            break
    pos = at*(n-1)
    left = Fraction()
    for i in range(n-1):
        gap = (n-1-i)*m[i] + (i+1)*m[i+1]
        if pos <= left+gap:
            t = (pos-left)/gap
            return float(lower), float(Fraction(x[i])*(1-t) + Fraction(x[i+1])*t)
        left += gap
    return float(lower), float(x[-1])


def number(x):
    if x is None:
        return None
    if not math.isfinite(x):
        return str(x)
    return float(x)


def gdal_raw(gdal, tif, zones, strategy):
    fields = ["sum","count","mean","min","max"]
    with gdal.Run("raster", "zonal-stats", input=str(tif), zones=str(zones), stat=fields,
                  pixels="fractional", output="", output_format="MEM", strategy=strategy,
                  include_field=["zone_id"]) as alg:
        ds = alg.Output()
        layer = ds.GetLayer(0)
        result = {feat["zone_id"]: {k:number(feat[k]) for k in fields} for feat in layer}
        del layer, ds
    return result


def nodata_cases(folder):
    import numpy as np
    import rasterio
    from osgeo import gdal

    gdal.UseExceptions()
    zones = folder/"zones.geojson"
    geom = {"type":"Polygon", "coordinates":[[[0,0],[2,0],[2,2],[0,2],[0,0]]]}
    zones.write_text(json.dumps({"type":"FeatureCollection", "features":[dict(
        type="Feature", properties=dict(zone_id="z"), geometry=geom)]}))
    cases = {}
    for key, sentinel, special, make_mask in (
            ("undeclared_nan", -9999, [np.nan,-9999], False),
            ("finite_sentinel", -9999, [-9999,-9999], False),
            ("nan_sentinel", np.nan, [np.nan,np.nan], False),
            ("explicit_mask", None, [np.nan,-9999], True),
            ("all_finite", None, [0.,0.], False)):
        path = folder / f"{key}.tif"
        with rasterio.open(path,"w",driver="GTiff",dtype="float32",width=2,height=2,count=1,
                           crs="EPSG:4326",transform=rasterio.transform.from_origin(0,2,1,1),
                           nodata=sentinel) as dst:
            dst.write(np.array([[2.,6.],special], dtype="float32"),1)
            if make_mask:
                dst.write_mask(np.array([[255,255],[0,0]],dtype="uint8"))
        count = 4 if key == "all_finite" else 2
        expected = dict(sum=8.,count=count,mean=8/count,min=0. if count == 4 else 2.,max=6.)
        methods = {method:gdal_raw(gdal,path,zones,method)["z"] for method in ("feature","raster")}
        cases[key] = dict(expected=expected, **methods)
        print(key,methods["feature"],methods["raster"] == methods["feature"])
    return cases


def rank_examples(oracle):
    import exactextract
    import numpy as np
    import rasterio
    import shapely as sh
    features = json.loads((oracle/"oracle_zones.geojson").read_text())["features"]
    shapes = {f["properties"]["zone_id"]:sh.geometry.shape(f["geometry"]) for f in features}
    expected = {}
    with rasterio.open(oracle/"oracle.tif") as src:
        y, x = np.indices(src.shape)
        a = src.transform
        cells = sh.box(a.c+x*a.a,a.f+(y+1)*a.e,a.c+(x+1)*a.a,a.f+y*a.e)
        for key, geom in shapes.items():
            overlap = sh.area(sh.intersection(cells,geom))/abs(a.a*a.e)
            results = []
            for band in src.read():
                selected = (overlap > 0) & (band != src.nodata) & np.isfinite(band)
                vals = band[selected].astype(float).tolist()
                weights = overlap[selected].tolist()
                results.append({k:rank_points(vals,weights,q) for k,q in
                                [("median",.5),("quantile_25",.25),("quantile_50",.5),("quantile_75",.75)]})
            expected[key] = results
    result = {}
    for mode in ("feature-sequential","raster-sequential"):
        ops = ["median","quantile(q=0.25)","quantile(q=0.5)","quantile(q=0.75)"]
        # Use the same input pixels, with the grid CRS from the GeoPackage.
        rows = exactextract.exact_extract(str(oracle/"oracle.tif"), str(oracle/"oracle_zones.gpkg"),
                                          ops, strategy=mode, include_cols=["zone_id"])
        comparisons = []
        for f in rows:
            props = f["properties"]
            key = props["zone_id"]
            for i, ref in enumerate(expected[key],1):
                for label,(lower,linear) in ref.items():
                    observed = number(props[f"band_{i}_{label}"])
                    error = (0 if observed == linear else abs(observed-linear)/max(1.,abs(linear))
                             if isinstance(observed,float) and linear is not None else None)
                    comparisons.append(dict(zone=key,band=i,field=label,observed=observed,
                                            inverted=lower,interpolated=linear,linear_scaled=error))
        if (len(comparisons) != len(shapes)*8 or {x["zone"] for x in comparisons} != set(expected)):
            raise ValueError("Incomplete rank comparison")
        result[mode] = dict(slots=len(comparisons),
                            mismatch_inverted=sum(r["inverted"] != r["observed"] for r in comparisons),
                            mismatch_inverted_1e5=sum(
                                r["observed"] != r["inverted"] and
                                (not isinstance(r["observed"],float) or r["inverted"] is None or
                                 abs(r["observed"]-r["inverted"]) > 1e-5*max(1.,abs(r["inverted"])))
                                for r in comparisons),
                            mismatch_linear=sum(r["linear_scaled"] is None or r["linear_scaled"] > 1e-5
                                                for r in comparisons),
                            max_linear_scaled=max(r["linear_scaled"] or 0 for r in comparisons))
        print(mode,result[mode])
        result[mode]["slots_checked"] = comparisons
    return result


if __name__ == "__main__":
    import exactextract
    import rasterio
    from osgeo import gdal
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out",type=Path,required=True)
    parser.add_argument("--oracle",type=Path,required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        report = dict(gdal=gdal.__version__,exactextract=exactextract.__version__,rasterio=rasterio.__version__,
                      missing=nodata_cases(Path(tmp)),ranks=rank_examples(args.oracle))
    args.out.write_text(json.dumps(report,indent=2,allow_nan=False)+"\n")
