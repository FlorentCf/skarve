"""Fetch pinned public data and construct the held-out geometries. No candidate code runs here."""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
from pathlib import Path
import shutil
import urllib.request

import geopandas as gpd
import h3
import networkx as nx
import numpy as np
from pyproj import Transformer
import rasterio
from rasterio.features import shapes
import rasterio.shutil
import shapely as sh
from shapely.ops import transform
import xarray as xr

HERE = Path(__file__).resolve().parent
SEED = 173877
GEOGRAPHIC = "EPSG:4326"
UTM = "EPSG:32638"
CITY = (43.145, 11.59)


def sha(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_json(path, obj):
    path.write_text(json.dumps(obj, indent=2, sort_keys=True, allow_nan=False) + "\n")


def acquire(root):
    root.mkdir(exist_ok=True, parents=True)
    for filename, spec in json.loads((HERE / "sources.json").read_text()).items():
        path = root / filename
        if not path.exists():
            tmp = path.with_suffix(path.suffix + ".part")
            with urllib.request.urlopen(spec["url"], timeout=180) as src, tmp.open("wb") as dst:
                shutil.copyfileobj(src, dst)
            if sha(tmp) != spec["sha256"]:
                raise ValueError(f"{filename} changed during download")
            tmp.replace(path)
        if path.stat().st_size != spec["bytes"] or sha(path) != spec["sha256"]:
            raise ValueError(f"Unexpected {filename}")


def project(src, dst):
    return Transformer.from_crs(src, dst, always_xy=True).transform


def circles(points, radius):
    to_grid, to_lonlat = project(GEOGRAPHIC, UTM), project(UTM, GEOGRAPHIC)
    return [transform(to_lonlat, sh.Point(to_grid(*xy)).buffer(radius, quad_segs=32)) for xy in points]


def samples(source):
    # Draw proxy shop sites from occupied pixels. These are not observations of stores.
    rng = np.random.default_rng(SEED)
    values = source.read(1, masked=True).filled(0).astype("float64")
    ids = np.flatnonzero(values > 0)
    weights = values.ravel()[ids]
    chosen = rng.choice(ids, 256, replace=False, p=weights / weights.sum())
    coords = [source.xy(*divmod(int(i), source.width)) for i in chosen]

    # Sample without replacement from actual H3 cells. The mask is independent of performance.
    idx = rng.choice(ids, min(len(ids), 80_000), replace=False)
    xx, yy = source.xy(*np.divmod(idx, source.width))
    keys = sorted({h3.latlng_to_cell(y, x, 7) for x, y in zip(xx, yy)})
    selected = sorted(str(k) for k in rng.choice(keys, 2048, replace=False))
    cells = [sh.Polygon([(x, y) for y, x in h3.cell_to_boundary(k)]) for k in selected]
    return coords, cells, selected


def trips(root):
    """Model 12 minutes on the unsplit vertices of a road snapshot, with no live traffic."""
    roads = gpd.read_file(root / "roads.gpkg").to_crs(UTM)
    sites = gpd.read_file(root / "sites.gpkg").to_crs(UTM)
    speed = dict(trunk=70, primary=60, secondary=50, tertiary=40, residential=25, service=15,
                 unclassified=25, track=12)
    graph = nx.Graph()
    for kind, line in zip(roads.highway, roads.geometry):
        if kind not in speed:
            continue
        coords = list(line.coords)
        for a, b in zip(coords, coords[1:]):
            length = np.hypot(a[0] - b[0], a[1] - b[1])
            if not length:
                continue
            seconds = length * 3.6 / speed[kind]
            if not graph.has_edge(a, b) or graph[a][b]["seconds"] > seconds:
                graph.add_edge(a, b, seconds=seconds)
    graph = graph.subgraph(max(nx.connected_components(graph), key=len))
    nodes = np.array(sorted(graph.nodes))
    to_lonlat = project(UTM, GEOGRAPHIC)
    catchments, starts = [], set()
    for point in sorted(sites.geometry, key=lambda p: (p.x, p.y)):
        sq = np.square(nodes - (point.x, point.y)).sum(axis=1)
        nearest = tuple(nodes[np.argmin(sq)])
        if nearest in starts or sq.min() > 2_000**2:
            continue
        starts.add(nearest)
        times = nx.single_source_dijkstra_path_length(graph, nearest, weight="seconds", cutoff=720)
        # Interpolate reachable endpoints of partially traversable edges, in either direction.
        segments = []
        for a, arrival in sorted(times.items()):
            for b in sorted(graph[a]):
                if b in times and b < a and arrival + graph[a][b]["seconds"] <= 720:
                    continue
                portion = min((720 - arrival) / graph[a][b]["seconds"], 1.)
                if portion > 0:
                    endpoint = tuple(x + portion * (y - x) for x, y in zip(a, b))
                    segments.append([a, endpoint])
        if not segments:
            continue
        # Union the corridors as a tree to avoid building an arrangement
        # of every overlapping segment in the city at once.
        corridors = sh.buffer(sh.linestrings(segments), 120, quad_segs=2)
        region = sh.union_all(corridors).simplify(20)
        catchments.append(transform(to_lonlat, region))
        if len(catchments) == 12:
            break
    if len(catchments) != 12:
        raise ValueError("Road snapshot cannot supply twelve catchments")
    return catchments


def districts(root):
    # These are the reporting areas encoded in the WPGP case study, not legal boundary claims.
    with (root / "rwanda_codes.csv").open() as f:
        ids = sorted(int(r["id"]) for r in csv.DictReader(f))
    pieces = {i: [] for i in ids}
    with rasterio.open(root / "rwanda_labels.tif") as r:
        a = r.read(1, masked=True)
        for shape, label in shapes(a.data, mask=(a > 0).filled(False), transform=r.transform):
            pieces[int(label)].append(sh.geometry.shape(shape))
    if len(pieces) != 416 or not all(pieces.values()):
        raise ValueError("Unexpected Rwanda labels")
    return [sh.make_valid(sh.union_all(parts)) for parts in pieces.values()]


def pixel_grid(src, n, inset):
    zones = []
    for row in range(n):
        for col in range(n):
            x0, y0 = src.transform * ((col + inset) * src.width / n, (row + inset) * src.height / n)
            x1, y1 = src.transform * ((col + 1 - inset) * src.width / n, (row + 1 - inset) * src.height / n)
            zones.append(sh.box(x0, y1, x1, y0))
    return zones


def make_stacks(root, derived):
    # Twenty observed noon snapshots on the native 2.5 degree grid, no resampling.
    with xr.open_dataset(root / "temperature.nc", engine="scipy") as ds:
        air = ds.air.isel(time=slice(2, 82, 4))
        if not np.all(air.time.dt.hour.values == 12):
            raise ValueError("Unexpected temperature timestamps")
        with rasterio.open(derived / "temperature.tif", "w", driver="GTiff", width=53, height=25,
                           crs=GEOGRAPHIC, transform=rasterio.transform.from_origin(-161.25, 76.25, 2.5, 2.5),
                           count=20, dtype="float32", compress="deflate", interleave="band") as dst:
            dst.write(air.values.astype("float32"))
    with rasterio.open(root / "landsat.tif") as src:
        p = dict(driver="GTiff", count=4, crs=src.crs, transform=src.transform,
                 dtype="uint16", tiled=True, nodata=65535, compress="deflate",
                 predictor=2, interleave="band")
        with rasterio.open(derived / "fragments.tif", "w", **p, width=src.width, height=src.height,
                           blockxsize=32, blockysize=32, zlevel=9) as dst:
            dst.write(src.read())
        # Synthetic locality stress, clearly separate from the observed age/sex data.
        p.update(count=20, blockxsize=256, blockysize=256)
        with rasterio.open(derived / "stress.tif", "w", **p, width=4096, height=4096) as dst:
            data = src.read()
            y, x = np.arange(4096), np.arange(4096)
            for i in range(20):
                frame = data[i % 4][((y + i * 73) % src.height)[:, None], (x + i * 151) % src.width]
                dst.write(frame, i + 1)
    rasterio.shutil.copy(root / "pop.tif", derived / "pop-cog.tif", driver="COG",
                         compress="DEFLATE", blocksize=256, overviews="NONE", num_threads=1)


def canonical(geometry):
    g = sh.force_2d(geometry)
    if not g.is_valid:
        g = sh.make_valid(g)
    if g.geom_type == "GeometryCollection":
        # Discard zero-area lines left by polygonization at a self-touch.
        g = sh.union_all([part for part in g.geoms if "Polygon" in part.geom_type])
    if g.is_empty or not g.is_valid or g.geom_type not in ("Polygon", "MultiPolygon"):
        raise ValueError(f"Bad zone {g.geom_type}")
    return sh.normalize(g)


def build(work, *, verify=True):
    root, derived, layers = [work / name for name in ("inputs", "derived", "zones")]
    acquire(root)
    for folder in (derived, layers):
        folder.mkdir(exist_ok=True, parents=True)
    make_stacks(root, derived)
    manifest = {"schema": 1, "seed": SEED, "rasters": {}, "workloads": {}}

    def job(key, desc, tif, polygons, mode="batch", stats="sum", names=None):
        tif = Path(tif)
        if tif.name not in manifest["rasters"]:
            with rasterio.open(tif) as ds:
                manifest["rasters"][tif.name] = dict(
                    path=tif.relative_to(work).as_posix(), bytes=tif.stat().st_size, sha256=sha(tif),
                    bands=ds.count, rows=ds.height, cols=ds.width, crs=ds.crs.to_string(), dtype=ds.dtypes[0],
                    blocks=ds.block_shapes[0], compression=ds.profile.get("compress", "none"), nodata=ds.nodata,
                )
        meta = manifest["rasters"][tif.name]
        ids = names or [f"z{i:06d}" for i in range(len(polygons))]
        geoms = [canonical(g) for g in polygons]
        # A GeoPackage polygon layer has one declared geometry type. Give
        # GeoJSON readers the identical type, even for one-part features.
        if any(g.geom_type == "MultiPolygon" for g in geoms):
            geoms = [sh.MultiPolygon([g]) if g.geom_type == "Polygon" else g for g in geoms]
        if len(set(ids)) != len(geoms) or not geoms:
            raise ValueError(key)
        frame = gpd.GeoDataFrame({"zone_id": ids}, geometry=geoms, crs=meta["crs"])
        geo = layers / f"{key}.geojson"
        fc = json.loads(frame.to_json(drop_id=True))
        fc["crs"] = {"type": "name", "properties": {"name": meta["crs"]}}
        write_json(geo, fc)
        # GeoPackage timestamps can vary. Check the features, their order and the CRS instead.
        pkg = layers / f"{key}.gpkg"
        frame.to_file(pkg, layer="zones", driver="GPKG")
        check = gpd.read_file(pkg)
        if (list(check.zone_id) != ids or check.crs != frame.crs
                or not sh.equals_exact(check.geometry.values, frame.geometry.values, 0).all()):
            raise ValueError(f"GeoPackage round trip failed for {key}")
        manifest["workloads"][key] = dict(
            label=desc, raster=tif.name, count=len(geoms), vertices=int(sh.get_num_coordinates(geoms).sum()),
            geojson_sha256=sha(geo), mode=mode, stats=stats,
        )
        print(key, len(geoms), manifest["workloads"][key]["vertices"], flush=True)

    pop = root / "pop.tif"
    with rasterio.open(pop) as src:
        points, cells, ids = samples(src)
    shops = circles(points, 3000)
    near, far = circles([CITY], 3000), circles([CITY], 30000)
    job("three", "Djibouti population within 3 km", pop, near, "single")
    job("thirty", "Djibouti population within 30 km", pop, far, "single")
    job("retail", "256 overlapping proxy store catchments", pop, shops)
    job("drive", "12 modeled road catchments of 12 minutes", pop, trips(root))
    job("hex", "2,048 H3 cells at resolution 7", pop, cells, names=ids)
    job("visit", "25 successive store queries", pop, shops[:25], "sequence")
    job("return", "25 successive visits to one store", pop, near * 25, "sequence")
    job("http", "30 km over HTTP", derived / "pop-cog.tif", far, "single")
    job("direct", "The local file used for HTTP", derived / "pop-cog.tif", far, "single")
    admin = districts(root)
    job("admin", "416 Rwanda reporting areas, population", root / "rwanda_pop.tif", admin)
    job("buildings", "416 Rwanda reporting areas, buildings", root / "buildings.tif", admin)
    coast = gpd.read_file(root / "districts.gpkg").geometry.tolist()
    job("coast", "São Miguel coastal districts, elevation", root / "dem.tif", coast, stats="standard5")
    job("cover", "São Miguel coastal districts, land-cover support and range", root / "azores.tif",
        coast, stats="range")
    job("gpw", "São Miguel coastal districts, population", root / "gpw.tif", coast)
    with rasterio.open(root / "night.tif") as src:
        boxes = pixel_grid(src, 64, .125)
    job("boxes", "4,096 disjoint rectangles, night lights", root / "night.tif", boxes)
    with rasterio.open(root / "landsat.tif") as src:
        patch = sh.Polygon([src.transform * p for p in [(91.2, 403.7), (453.3, 91.25), (879.9, 859.4),
                                                        (800.5, 1060.3), (416.7, 995.7), (273.7, 1150.7)]])
    job("landsat", "Four Landsat bands, original strips", root / "landsat.tif", [patch], "single", "standard5")
    job("fragments", "Same pixels in 32 × 32 compressed blocks", derived / "fragments.tif",
        [patch], "single", "standard5")
    with rasterio.open(root / "rgb.tif") as src:
        islands = sh.MultiPolygon(pixel_grid(src, 16, .30))
    job("islands", "256 disjoint parts in one polygon on sparse RGB", root / "rgb.tif",
        [islands], "single", "standard5")
    weather_zones = [sh.Point(x, y).buffer(6.7, quad_segs=12)
                     for x in (-150, -126, -105, -83, -60) for y in (28, 44, 58)]
    job("weather", "20 daily noon temperature grids", derived / "temperature.tif",
        weather_zones, stats="standard5")
    with rasterio.open(derived / "stress.tif") as src:
        region = sh.Point(src.transform * (2100.5, 2010.25)).buffer(17430, quad_segs=64)
    job("stack", "20-band 4096² synthetic locality stress", derived / "stress.tif", [region], "single")
    # Keep chart comparisons of exact ranks distinct from additive operations.
    job("ranks", "Fractional median on the 30 km catchment", pop, far, "single", "median")
    job("scale16", "First 16 store catchments", pop, shops[:16])
    job("scale64", "First 64 store catchments", pop, shops[:64])
    actual = work / "holdout.json"
    write_json(actual, manifest)
    if verify and actual.read_bytes() != (HERE / "holdout.json").read_bytes():
        raise ValueError("Holdout changed. Inspect the inputs and renderer versions before timing.")
    print("Manifest SHA-256", sha(actual))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work", type=Path, required=True)
    build(p.parse_args().work)
