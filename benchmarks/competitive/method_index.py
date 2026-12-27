"""Translate exact configuration IDs to the project and recipe the user should look up."""
from __future__ import annotations

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def recipes():
    result = {}

    def add(project, codes, note):
        for code in codes.split():
            if code in result:
                raise ValueError(f"Duplicate method {code}")
            result[code] = {"project":project, "recipe":note}

    s = "Skarve"
    add(s,"skarve","Direct source. Use the named API or native command in the study.")
    add(s,"skarve-skv","Snapshot with summaries. The Belgian and local studies have separate builds.")
    add(s,"skarve-rsi","Build the RSI sidecar with ward, then open_index and measure.")
    add(s,"skarve-carve","Open one raster and call carve once per polygon.")
    add(s,"skarve-carve-skv","Call carve once per polygon on a compiled SKV.")
    add(s,"skarve-preload","Direct records with pandas explicitly imported as a control.")
    add(s,"skarve-preload-skv","SKV records with pandas explicitly imported as a control.")
    add(s,"skarve-memory","Read the TIFF with Rasterio and open a Skarve array on the session clock.")
    add(s,"skarve-xarray","Read Zarr through an xarray client.")
    add(s,"skarve-dask","Read Zarr through xarray with Dask chunks.")
    add(s,"skarve-array","Decoded NumPy pixels with an Arrow geometry table.")
    add(s,"skarve-array-frame","Decoded NumPy pixels with a GeoDataFrame.")
    add(s,"skarve-array-xr","Eager xarray input with an Arrow geometry table.")
    add("stars and sf","stars-exact","In-memory stars aggregation by sf geometry with exact weights.")
    add("raster","raster-exact","In-memory RasterLayer and SpatialPolygons, unnormalized exact weights.")
    add(s,"skarve-cog","Read the losslessly retiled COG. Charge conversion when starting from TIFF.")
    add(s,"skarve-native","Established suite, single-CPU direct source.")
    add(s,"skarve-native-mt","Established suite, direct source with the runner's CPU budget.")
    add(s,"skarve-native-http-default","Established suite, direct HTTP with concurrency one.")
    add(s,"skarve-native-http-tuned","Established suite, tuned direct HTTP with concurrency eight.")
    add(s,"skarve-https-default","Fresh zonal_stats table over S3 HTTPS, up to 16 concurrent requests and a 64 KiB opening range. The adapter caps downloads and requests.")
    add(s,"skarve-https-tuned","Fresh zonal_stats table over S3 HTTPS, up to eight concurrent requests, 32 KiB opening range and small-read pages.")
    add(s,"skarve-skv-mt","Established suite, summarized SKV with the runner's CPU budget.")
    add(s,"skarve-skv-nosum","Established suite, read SKV with summary use disabled.")
    add(s,"skarve-skv-rowgroup","Established suite, 20 bands grouped by row.")
    add(s,"skarve-skv-http","Established suite, tuned SKV over HTTP.")
    add(s,"skarve-skv-rowgroup-http","Established suite, tuned row-group SKV over HTTP.")
    for suffix in ("128","64","256d","128d","128d1","128d20","128r20","64r20"):
        edge = suffix.replace("r","d").split("d")[0]
        width = suffix[len(edge)+1:] or "4"
        predictor = "byte delta" if "d" in suffix or "r" in suffix else "no predictor"
        layout = "row groups" if "r" in suffix else "band layout"
        add(s,"skarve-skv-"+suffix,f"Brussels SKV with {edge}-pixel chunks, {layout}, group {width}, {predictor}.")

    python = "exactextract Python"
    cpp = "exactextract CLI and library"
    gdal = "GDAL raster zonal-stats"
    add("exactextractr","exactextractr-cdf","Cell values and fractions, lower percentiles computed in R.")
    add("terra","terra-latest-grid-cdf","Planar exact coverage, lower percentiles computed in R.")
    add("GEOS GridIntersection","geos-cdf","C++ lower percentiles using GDAL and GEOS grid intersections.")
    for order in ("feature","raster"):
        for lib, project in (("exact",python),("gdal",gdal)):
            for kind in ("threads","processes"):
                add(project, f"{lib}-{order}-{kind}",
                    f"Four persistent {kind}, {order} traversal. Pay for FID ranges, file reads and complete table assembly.")
            for recipe, output in (("pixels","sample and coverage"),("shares","value and frequency")):
                add(project, f"{lib}-{order}-{recipe}",
                    f"{order.capitalize()} traversal, {output} arrays. Lower percentiles computed in NumPy.")
        add(python, "exact-"+order, f"Python, {order}-sequential strategy. Leave strategy unset in the defaults study.")
        add(python, "exactextract-"+order, f"Established suite, {order}-sequential Python strategy.")
        add(python, "exact-"+order+"-local",f"Local source build of 0.3.0 with {order} traversal.")
        add(python, "exact-"+order+"-dev",f"Source build of 0.3.1.dev with {order} traversal.")
        add(python, "exact-"+order+"-cog",f"Converted COG, {order} traversal.")
        add(python, "exact-"+order+"-array",f"NumPyRasterSource and in-memory GDAL zones, {order} traversal.")
        for key,vector in (("fiona","Fiona"),("pyogrio","GeoPandas via pyogrio"),("arrow","GeoPandas via pyogrio with Arrow")):
            add(python,f"rio-{key}-{order}",f"Rasterio and {vector}, no osgeo bindings, {order} traversal.")
        add("xvec", "xvec-"+order,f"Eager xarray with exactextract, {order} traversal.")
        add("rasterix","rasterix-"+order,f"Sparse xarray coverage from exactextract, {order} traversal, NumPy grouped sum.")
        add(python, "xarray-"+order,f"Lazy xarray input to Python, {order} traversal.")
        add(python, "dask-"+order,f"Chunked xarray input to Python, {order} traversal via Dask.")
        add(cpp, "cpp-"+order, f"Native C++ command, {order}-sequential strategy.")
        add(gdal,"gdal-"+order,f"GDAL API or command, {order} strategy. Leave strategy unset in the defaults study.")
        add(gdal,"gdal-"+order+"-rows",f"GDAL Python, {order} strategy, iterate output features instead of Arrow.")
        add(gdal,"gdal-"+order+"-cog",f"Converted COG, {order} strategy.")
        add(gdal,"gdal-zonal-frac-"+order,f"Established suite, fractional pixels and {order} strategy.")
    add(cpp,"cpp-parallel","Native C++ command, raster-parallel strategy with oneTBB.")
    add(cpp,"cpp-parallel-small","Same parallel strategy with one million cells per chunk.")
    add(gdal,"gdal-zonal-default","Established suite with the default binary inclusion rule.")
    add(gdal,"gdal-zonal-frac-mt","Established suite with GDAL threads, raster for batches and feature for single zones.")
    add("exactextractr","exactextractr","R package 0.10.1 using compiled reductions.")
    add("exactextractr","exactextractr-dev","Development version 0.11.0 using compiled reductions.")
    add("terra","terra terra-exact","terra 1.9-50 with the supplied CRS and exact cell area weights.")
    add("terra","terra-latest","terra 1.9-67 on the projected Landsat source.")
    add("terra","terra-latest-grid","terra 1.9-67 with a planar grid on already aligned input coordinates.")
    add("terra","terra-latest-weights-grid","terra 1.9-67, approximate weights on an aligned planar grid.")
    add("Terrio","terrio","Fractional zones, explicitly request all bands.")
    add("Terrio","terrio-lazy","Open a lazy Terrio raster once for 25 separate one-zone queries.")
    add("Terrio","terrio-center","Center inclusion on the discrete inputs.")
    add("Terrio","terrio-reducer","Construct a reusable ZonalReducer for the four aligned grids.")
    add("Terrio","terrio-cli","Stand-alone musl command emitting features with geometry.")
    add("Terrio","terrio-cog","Fractional extraction on the converted COG.")
    add("Cogzilla","cogzilla","Exact intersections requested. The 4,096-pixel limit can reduce resolution. Planar mean from sum and count. Separate area-weighted ranks.")
    add("Cogzilla","cogzilla-parts","Terrain control. Split on native pixel edges, process long pieces serially and recombine in the query clock.")
    add("Cogzilla","cogzilla-blocks","Satellite control. Split on native block or band boundaries to fit 512 blocks. Charge all partitioning, reads and merging.")
    add("Cogzilla","cogzilla-cog","Full-resolution extraction on the converted COG using a private context.")
    add("Sabre","sabre","Local running service with serial loopback requests, one per geometry.")
    add("GeoTrellis","geotrellis","Scala rasterization using the named discrete membership rule.")
    add("GeoTrellis","geotrellis-fractional","Scala FractionalRasterizer with per-cell accumulation.")
    add("SAGA GIS","saga-original","SAGA method 3 on the original radius geometry. Normalize by pixel area.")
    add("SAGA GIS","saga-grid","Method 3 on a scaled grid with signed ring decomposition and recombination.")
    for width in (64,128):
        add("PostGIS Raster",f"postgis-{width}",
            f"Loaded {width}-pixel tiles, interior sums and ST_IntersectionFractions on boundary tiles.")
    add("GEOS GridIntersection","geos-grid","Custom C++ grid intersection recipe with GDAL input.")
    add("DuckDB Spatial","duck-spatial","Local geometric intersection SQL, independent of the Raster extension.")
    add("DuckDB Raster","duck-raster","Spatial and Raster extensions on the all-touched requests.")
    add("Eider","eider","Original TIFF with the DuckDB extension and a spatial join.")
    add("Eider","eider-cog","Same extension with losslessly retiled COGs.")
    add("Boundary integral","prefix-direct","Sum-only boundary integration, form row prefixes during the call.")
    add("Boundary integral","prefix-direct-cog","Read the converted COG and form row prefixes inside each request.")
    add("Boundary integral","prefix-map","Sum-only boundary integration on a mapped row-prefix file.")
    add("Boundary integral","prefix-ram","Build fresh row prefixes in memory and reuse for 25 individual sums.")
    add("Summed-area table","numpy-direct","Axis-aligned rectangles, form the integral image on demand.")
    add("Summed-area table","numpy-integral","Axis-aligned rectangles, read a saved integral image.")

    add("GDAL burn","burn-parquet","Build a pixel intersection table and aggregate in the call.")
    add("GDAL burn","burn-parquet-index","Use a previously stored Parquet intersection table.")
    add("GeoHalo","geohalo","Compute coverage and apply it to the input values inside the clock.")
    add("GeoHalo","geohalo-ram","Reuse the in-memory operator for the same zones and grid.")
    add("GeoHalo","geohalo-npz","Read a serialized NPZ operator for the same zones and grid.")
    add("extractrs","extractrs","Build and apply a coverage cache inside the clock.")
    add("extractrs","extractrs-ram","Reuse the coverage cache in memory.")
    add("zonal for R","zonal-r","Build exactextractr weights on the clock. Apply zone_by_weights to four building layers, jointly or in succession.")
    add("pixtract","pixtract","Python wrapper with controlledburn coverage.")
    add("controlledburn","controlledburn","R sparse fractional coverage and reduction.")
    add("gridburn","gridburn","R sparse grid weighting and reduction.")
    add("cbr","cbr","R bindings using the 0.3.1 Rust core, wk input and the common R sum reducer.")
    add("controlledburn-rs","controlledburn-rs","0.3.2 Rust coverage library with a common Python window and reduction.")
    add("controlledburn-rs","controlledburn-033","0.3.3 Rust coverage library in the same adapter with only the dependency version changed.")
    for name in ("burnscars","exactcover"):
        add(name,name,"Rust coverage library in a common Python extension with identical window inputs.")
    for factor in (4,10):
        add("Rasterio masks",f"sample-center-{factor}",f"Approximate fraction via {factor} × {factor} subpixel centers.")
    add("regionmask","sample-regionmask","Approximate fractions from the regionmask subgrid.")
    add("rio-tiler","sample-rio","10 × 10 subgrid with all-touched inclusion on the finer grid.")
    add("Rasterio masks","rasterio","Windowed masks for the named discrete membership rule.")
    add("Rasterio masks","rasterio-flat","Same mask on a tiled Deflate copy with conversion charged separately.")
    add("Rasterio masks","rasterio-mask","Established suite, binary mask control.")
    add("rasterstats","rasterstats","Use the named binary inclusion rule.")
    add("rasterstats","rasterstats-center","Established suite, conventional center inclusion.")
    add("QGIS QgsZonalStatistics","qgis","QGIS 3.40.6, native center test with a fractional fallback.")
    add("QGIS QgsZonalStatistics","qgis4","QGIS 4.4.1, native center test with a fractional fallback.")
    add("NumPy bincount","numpy-rasterize","Rasterize disjoint center labels and reduce in one call.")
    add("NumPy bincount","numpy-label","Use a retained label image and NumPy bincount.")
    add("xarray-spatial","xrspatial","Sum values under a retained label image.")
    add("flox","flox","Grouped sum on xarray values and a retained label image.")
    add("Dask Array","dask-flox","Threaded flox map-reduce on 512-pixel chunks of values and labels.")
    add("DuckDB","duck-group","GROUP BY on the source values and retained labels.")
    add("WhiteboxTools","whitebox-label","Core command on retained labels. Includes an uncompressed copy of the input.")
    add("GRASS GIS","grass-label","GRASS command with a retained zone raster.")
    add("Rasters.jl","julia","Rasters.jl with the named discrete inclusion rule.")
    add("Apache SedonaDB","sedonadb","Single-node database on the original raster.")
    add("Apache SedonaDB","sedonadb-flat","Single-node database with a lossless tiled Deflate copy.")
    add("Apache Sedona on Spark","sedona-spark","Local Spark with four logical CPUs.")
    add("Beast Raptor","raptor","Java iterator reading the original image.")
    add("Beast Raptor","raptor-flat","Java iterator reading a tiled Deflate copy.")
    return result


def lookup():
    catalog = json.loads((HERE/"data/research/catalog.json").read_bytes())["projects"]
    known = {row["name"] for row in catalog}
    result = recipes()
    unknown = {r["project"] for r in result.values()}-known-{"Skarve"}
    if unknown:
        raise ValueError(f"Unknown landscape entries {sorted(unknown)}")
    return result

def counted(data):
    """One row per experimental setting. The two Belgian clocks share observations."""
    info = lookup()
    process = {}
    compute = {}
    for series in data["series"]:
        for c in series["cells"]:
            n,done,failed = (c[key] for key in ("planned","completed","failed"))
            if not (done + failed == n and 0 <= done <= n):
                raise ValueError(f"Inconsistent slot count {c['engine']}")
            if c["boundary"].startswith("belgium-"):
                suffix = c["boundary"].removeprefix("belgium-")
                signature = tuple(c.get(key) for key in (
                    "eligible","status","reason","planned","completed","failed","compute_ms","client_ms"))
                key = c["case"],c["cpus"],c["engine"]
                if suffix == "process" and key not in process:
                    process[key] = signature
                    continue
                if suffix != "compute" or key in compute:
                    raise ValueError("Unexpected Belgian clocks")
                compute[key] = signature
            fields = ("series","case","engine","cpus","semantics","raster","boundary",
                      "status","reason","planned","completed","failed","eligible","counts")
            row = {k:c.get(k) for k in fields}
            counts = c.get("counts")
            unavailable = None
            if counts is not None:
                if sum(counts.values()) != n or not 0<=counts.get("unavailable",0)<=failed:
                    raise ValueError("Unknown attempt count")
                unavailable = counts.get("unavailable",0)
            reason = c.get("reason") or ""
            row.update(study=series["study"],location=series["location"],source=series["source"],
                       **info[c["engine"]], unavailable=unavailable, incomplete_rate=failed/n,
                       warmup_issue=reason.startswith(("Round 0 ","warm-up failed")) if failed else None)
            yield row
    if process != compute:
        raise ValueError("The two Belgian clocks describe different settings")
