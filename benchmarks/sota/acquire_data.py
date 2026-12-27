#!/usr/bin/env python3
"""Automated, deterministic acquisition & preparation of real public datasets
and polygon workloads for the Skarve SOTA zonal statistics benchmark.

All data come from official public open-data endpoints (ESA WorldCover CC BY 4.0,
Copernicus DEM GLO-30 open license, WorldPop CC BY 4.0, geoBoundaries gbOpen).
No private data, credentials, or synthetic substitutes for real rasters are used.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import math
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request

import numpy as np
from pyproj import CRS, Transformer
import rasterio
from shapely.geometry import MultiPolygon, Polygon, box, mapping, shape
from shapely.ops import transform as shapely_transform
from shapely.validation import make_valid

SEED = 20261221

WORLDCOVER_URL = (
    "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/"
    "ESA_WorldCover_10m_2021_v200_N51E003_Map.tif"
)
COPERNICUS_TILES = [
    "Copernicus_DSM_COG_10_N50_00_E003_00_DEM",
    "Copernicus_DSM_COG_10_N50_00_E004_00_DEM",
    "Copernicus_DSM_COG_10_N50_00_E005_00_DEM",
    "Copernicus_DSM_COG_10_N51_00_E004_00_DEM",
]
COPERNICUS_BASE = "https://copernicus-dem-30m.s3.amazonaws.com"
WORLDPOP_POP_DIR = "https://data.worldpop.org/GIS/Population/Global_2000_2020/2020/BEL/"
WORLDPOP_AGESEX_DIR = "https://data.worldpop.org/GIS/AgeSex_structures/Global_2000_2020/2020/BEL/"
GEOBOUNDARIES_URLS = {
    "bel_adm4": "https://www.geoboundaries.org/api/current/gbOpen/BEL/ADM4/",
    "bel_adm3": "https://www.geoboundaries.org/api/current/gbOpen/BEL/ADM3/",
    "nld_adm2": "https://www.geoboundaries.org/api/current/gbOpen/NLD/ADM2/",
}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def fetch_url(url: str, dest: Path | None = None, *, retries: int = 5, timeout: int = 90) -> bytes | Path:
    headers = {"User-Agent": "skarve-sota-benchmark/1.0 (+https://github.com/FlorentCf/skarve)"}
    last_err: Exception | None = None
    for attempt in range(1, retries + 1):
        try:
            req = urllib.request.Request(url, headers=headers)
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                if dest is None:
                    return resp.read()
                dest.parent.mkdir(parents=True, exist_ok=True)
                tmp = dest.with_suffix(dest.suffix + ".part")
                with tmp.open("wb") as out:
                    shutil.copyfileobj(resp, out, length=1 << 20)
                tmp.replace(dest)
                return dest
        except Exception as exc:
            last_err = exc
            wait = min(30, 2 ** attempt)
            print(f"[acquire] retry {attempt}/{retries} for {url}: {exc} (sleeping {wait}s)", file=sys.stderr, flush=True)
            time.sleep(wait)
    raise RuntimeError(f"Failed to download {url} after {retries} attempts: {last_err}")


def run_cmd(cmd: list[str], *, check: bool = True) -> subprocess.CompletedProcess:
    print(f"[acquire] $ {' '.join(cmd)}", flush=True)
    return subprocess.run(cmd, check=check, capture_output=True, text=True)


def inspect_raster(path: Path) -> dict:
    with rasterio.open(path) as ds:
        return {
            "path": str(path),
            "bytes": path.stat().st_size,
            "sha256": sha256_file(path),
            "crs": ds.crs.to_string() if ds.crs else None,
            "width": ds.width,
            "height": ds.height,
            "pixels": ds.width * ds.height,
            "bands": ds.count,
            "dtype": ds.dtypes[0],
            "nodata": ds.nodata,
            "compression": str(ds.compression) if ds.compression else None,
            "interleave": ds.profile.get("interleave"),
            "tiled": bool(ds.is_tiled),
            "block_shapes": [list(b) for b in ds.block_shapes[:4]],
            "bounds": list(ds.bounds),
            "resolution": [abs(ds.transform.a), abs(ds.transform.e)],
        }


def clean_polygon(geom, min_area: float):
    if geom is None or geom.is_empty:
        return None
    if not geom.is_valid:
        geom = make_valid(geom)
    if geom.is_empty:
        return None
    polys = []
    if geom.geom_type == "Polygon":
        if geom.area >= min_area:
            polys.append(geom)
    elif geom.geom_type == "MultiPolygon":
        for p in geom.geoms:
            if p.area >= min_area:
                polys.append(p)
    elif geom.geom_type == "GeometryCollection":
        for g in geom.geoms:
            if g.geom_type == "Polygon" and g.area >= min_area:
                polys.append(g)
            elif g.geom_type == "MultiPolygon":
                for p in g.geoms:
                    if p.area >= min_area:
                        polys.append(p)
    if not polys:
        return None
    out = polys[0] if len(polys) == 1 else MultiPolygon(polys)
    if not out.is_valid:
        out = out.buffer(0)
        if out.is_empty or out.area < min_area:
            return None
    return out


def count_vertices(geom) -> int:
    if geom.geom_type == "Polygon":
        total = len(geom.exterior.coords)
        for ring in geom.interiors:
            total += len(ring.coords)
        return total
    if geom.geom_type == "MultiPolygon":
        return sum(count_vertices(p) for p in geom.geoms)
    return 0


def write_zones(features: list[dict], crs_str: str, base_path: Path, raster_meta: dict) -> dict:
    """Persist identical zone geometries as GeoJSON and GeoPackage (for OGR/GDAL/R)."""
    base_path.parent.mkdir(parents=True, exist_ok=True)
    geojson_path = base_path.with_suffix(".geojson")
    gpkg_path = base_path.with_suffix(".gpkg")

    fc = {
        "type": "FeatureCollection",
        "name": base_path.stem,
        "features": [
            {
                "type": "Feature",
                "properties": {"zone_id": f["zone_id"], "label": f.get("label", f["zone_id"])},
                "geometry": mapping(f["geom"]),
            }
            for f in features
        ],
    }
    geojson_path.write_text(json.dumps(fc, separators=(",", ":")))

    # Build GeoPackage with exact CRS via ogr2ogr (supports GDAL 3.12 and R terra cleanly)
    if gpkg_path.exists():
        gpkg_path.unlink()
    run_cmd([
        "ogr2ogr",
        "-f", "GPKG",
        "-a_srs", crs_str,
        "-nln", "zones",
        str(gpkg_path),
        str(geojson_path),
    ])

    px_area = raster_meta["resolution"][0] * raster_meta["resolution"][1]
    areas = [f["geom"].area for f in features]
    perims = [f["geom"].length for f in features]
    verts = [count_vertices(f["geom"]) for f in features]
    est_cells = [a / px_area for a in areas]
    return {
        "name": base_path.stem,
        "geojson": str(geojson_path),
        "gpkg": str(gpkg_path),
        "crs": crs_str,
        "count": len(features),
        "zone_ids": [f["zone_id"] for f in features],
        "total_vertices": int(sum(verts)),
        "median_vertices": float(np.median(verts)) if verts else 0.0,
        "max_vertices": int(max(verts)) if verts else 0,
        "median_area": float(np.median(areas)) if areas else 0.0,
        "total_area": float(sum(areas)),
        "median_perimeter": float(np.median(perims)) if perims else 0.0,
        "estimated_cells_median": float(np.median(est_cells)) if est_cells else 0.0,
        "estimated_cells_total": float(sum(est_cells)),
        "per_zone": [
            {
                "zone_id": f["zone_id"],
                "label": f.get("label", f["zone_id"]),
                "area": float(f["geom"].area),
                "perimeter": float(f["geom"].length),
                "vertices": count_vertices(f["geom"]),
                "estimated_cells": float(f["geom"].area / px_area),
                "bounds": [float(x) for x in f["geom"].bounds],
            }
            for f in features[:50]
        ],
    }


def make_circle_utm(cx: float, cy: float, radius_m: float, n_pts: int = 128) -> Polygon:
    pts = [
        (cx + radius_m * math.cos(2.0 * math.pi * i / n_pts),
         cy + radius_m * math.sin(2.0 * math.pi * i / n_pts))
        for i in range(n_pts)
    ]
    pts.append(pts[0])
    return Polygon(pts)


def make_hex_grid(xmin: float, ymin: float, xmax: float, ymax: float, target_count: int) -> list[Polygon]:
    width = xmax - xmin
    height = ymax - ymin
    area = width * height
    # Regular hexagon area = (3*sqrt(3)/2) * r^2
    hex_area = area / max(target_count * 1.15, 1.0)
    r = math.sqrt(hex_area / (1.5 * math.sqrt(3.0)))
    dx = 1.5 * r
    dy = math.sqrt(3.0) * r
    polys: list[Polygon] = []
    col = 0
    x = xmin + r
    while x < xmax - r and len(polys) < target_count:
        y_off = (dy / 2.0) if (col % 2 == 1) else 0.0
        y = ymin + r + y_off
        while y < ymax - r and len(polys) < target_count:
            pts = [
                (x + r * math.cos(math.pi / 3.0 * k),
                 y + r * math.sin(math.pi / 3.0 * k))
                for k in range(6)
            ]
            pts.append(pts[0])
            polys.append(Polygon(pts))
            y += dy
        x += dx
        col += 1
    return polys


def make_jagged_corridor(cx: float, cy: float, radius: float, n_pts: int = 6000) -> Polygon:
    """Deterministic high-vertex star/coastal-like polygon with ~6,000 boundary vertices."""
    pts = []
    for i in range(n_pts):
        ang = 2.0 * math.pi * i / n_pts
        r = radius * (
            0.78
            + 0.14 * math.sin(17.0 * ang)
            + 0.05 * math.cos(53.0 * ang)
            + 0.025 * math.sin(149.0 * ang)
        )
        pts.append((cx + r * math.cos(ang), cy + r * math.sin(ang)))
    pts.append(pts[0])
    p = Polygon(pts)
    return clean_polygon(p, min_area=0.0)


def acquire_worldcover(raw_dir: Path, raster_dir: Path) -> dict:
    dest = raster_dir / "worldcover_10m_cog.tif"
    if not dest.exists():
        fetch_url(WORLDCOVER_URL, dest)
    meta = inspect_raster(dest)
    meta.update({
        "id": "worldcover_10m_cog",
        "title": "ESA WorldCover 10m 2021 v200 (N51E003)",
        "source_url": WORLDCOVER_URL,
        "license": "CC BY 4.0 (ESA WorldCover consortium)",
        "version": "v200 / 2021",
        "download_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "preprocessing": "Untouched official AWS S3 Cloud Optimized GeoTIFF",
    })
    return meta


def acquire_copernicus_dem(raw_dir: Path, raster_dir: Path) -> dict:
    tile_paths = []
    tile_urls = []
    for tile in COPERNICUS_TILES:
        url = f"{COPERNICUS_BASE}/{tile}/{tile}.tif"
        tile_urls.append(url)
        dst = raw_dir / f"{tile}.tif"
        if not dst.exists():
            fetch_url(url, dst)
        tile_paths.append(dst)

    vrt = raw_dir / "copernicus_bel.vrt"
    run_cmd(["gdalbuildvrt", str(vrt)] + [str(p) for p in tile_paths])
    out_cog = raster_dir / "copernicus_dem_30m_utm.tif"
    if out_cog.exists():
        out_cog.unlink()
    run_cmd([
        "gdalwarp",
        "-t_srs", "EPSG:32631",
        "-tr", "30", "30",
        "-r", "bilinear",
        "-dstnodata", "-9999",
        "-of", "COG",
        "-co", "COMPRESS=DEFLATE",
        "-co", "PREDICTOR=3",
        "-co", "BLOCKSIZE=256",
        "-co", "OVERVIEWS=NONE",
        str(vrt),
        str(out_cog),
    ])
    meta = inspect_raster(out_cog)
    meta.update({
        "id": "copernicus_dem_30m_utm",
        "title": "Copernicus DEM GLO-30 four-tile mosaic (Belgium, EPSG:32631 30m)",
        "source_url": tile_urls[1],
        "source_urls": tile_urls,
        "live_s3_tile_url": tile_urls[1],
        "license": "Copernicus DEM Free & Open License (ESA / Airbus)",
        "version": "GLO-30 Public COG",
        "download_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "preprocessing": "Mosaic 4 official 1x1 deg tiles -> EPSG:32631 30m Float32 DEFLATE COG",
    })
    return meta


def list_http_tifs(dir_url: str) -> list[str]:
    html = fetch_url(dir_url).decode("utf-8", errors="replace")
    names = sorted(set(re.findall(r'href="([^"]+\.tif)"', html, flags=re.IGNORECASE)))
    return [n for n in names if not n.startswith("http")]


def acquire_worldpop(raw_dir: Path, raster_dir: Path) -> tuple[dict, dict]:
    # 1. Single-band Belgium 2020 100m population counts
    pop_tifs = list_http_tifs(WORLDPOP_POP_DIR)
    chosen_pop = None
    for cand in ["bel_ppp_2020_UNadj.tif", "bel_ppp_2020.tif"]:
        if cand in pop_tifs:
            chosen_pop = cand
            break
    if chosen_pop is None and pop_tifs:
        chosen_pop = pop_tifs[0]
    if chosen_pop is None:
        raise RuntimeError(f"No .tif found in {WORLDPOP_POP_DIR}")

    pop_url = WORLDPOP_POP_DIR + chosen_pop
    raw_pop = raw_dir / chosen_pop
    if not raw_pop.exists():
        fetch_url(pop_url, raw_pop)

    out_pop = raster_dir / "worldpop_bel_100m.tif"
    if out_pop.exists():
        out_pop.unlink()
    run_cmd([
        "gdalwarp",
        "-t_srs", "EPSG:32631",
        "-tr", "100", "100",
        "-r", "bilinear",
        "-dstnodata", "-9999",
        "-of", "COG",
        "-co", "COMPRESS=DEFLATE",
        "-co", "PREDICTOR=3",
        "-co", "BLOCKSIZE=256",
        "-co", "OVERVIEWS=NONE",
        str(raw_pop),
        str(out_pop),
    ])
    pop_meta = inspect_raster(out_pop)
    pop_meta.update({
        "id": "worldpop_bel_100m",
        "title": "WorldPop 2020 Belgium 100m Population Counts (EPSG:32631)",
        "source_url": pop_url,
        "license": "CC BY 4.0 (WorldPop, University of Southampton)",
        "version": "Global_2000_2020 / 2020",
        "download_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "preprocessing": f"Downloaded {chosen_pop} -> EPSG:32631 100m Float32 DEFLATE COG",
    })

    # 2. 20-band real age/sex demographic stack from WorldPop Belgium 2020
    agesex_tifs = list_http_tifs(WORLDPOP_AGESEX_DIR)
    f_tifs = sorted([t for t in agesex_tifs if re.match(r"bel_f_\d+_2020\.tif$", t)])
    m_tifs = sorted([t for t in agesex_tifs if re.match(r"bel_m_\d+_2020\.tif$", t)])
    if len(f_tifs) < 10 or len(m_tifs) < 10:
        raise RuntimeError(f"Expected >=10 f and m WorldPop age/sex bands in {WORLDPOP_AGESEX_DIR}, got {len(f_tifs)}f/{len(m_tifs)}m")
    # Preserve the first 10 filenames in lexical order per sex, not an exhaustive age distribution.
    selected = f_tifs[:10] + m_tifs[:10]
    with rasterio.open(out_pop) as ref:
        xmin, ymin, xmax, ymax = ref.bounds
        w, h = ref.width, ref.height

    warped_bands = []
    source_urls = []
    for fname in selected:
        url = WORLDPOP_AGESEX_DIR + fname
        source_urls.append(url)
        raw_b = raw_dir / "agesex" / fname
        if not raw_b.exists():
            fetch_url(url, raw_b)
        warped_b = raw_dir / "agesex_utm" / fname
        warped_b.parent.mkdir(parents=True, exist_ok=True)
        if not warped_b.exists():
            run_cmd([
                "gdalwarp",
                "-t_srs", "EPSG:32631",
                "-te", str(xmin), str(ymin), str(xmax), str(ymax),
                "-ts", str(w), str(h),
                "-r", "bilinear",
                "-dstnodata", "-9999",
                "-co", "TILED=YES",
                "-co", "COMPRESS=DEFLATE",
                str(raw_b),
                str(warped_b),
            ])
        warped_bands.append(warped_b)

    vrt20 = raw_dir / "worldpop_bel_20band.vrt"
    run_cmd(["gdalbuildvrt", "-separate", str(vrt20)] + [str(p) for p in warped_bands])
    out_20 = raster_dir / "worldpop_bel_20band.tif"
    if out_20.exists():
        out_20.unlink()
    # Build tiled band-interleaved DEFLATE COG (optimal standard COG layout for multi-band rasters)
    res = run_cmd([
        "gdal_translate",
        "-of", "COG",
        "-co", "COMPRESS=DEFLATE",
        "-co", "PREDICTOR=3",
        "-co", "BLOCKSIZE=256",
        "-co", "OVERVIEWS=NONE",
        "-co", "INTERLEAVE=BAND",
        str(vrt20),
        str(out_20),
    ], check=False)
    if res.returncode != 0:
        # Fallback if GDAL COG build rejects INTERLEAVE=BAND
        run_cmd([
            "gdal_translate",
            "-of", "GTiff",
            "-co", "TILED=YES",
            "-co", "BLOCKXSIZE=256",
            "-co", "BLOCKYSIZE=256",
            "-co", "INTERLEAVE=BAND",
            "-co", "COMPRESS=DEFLATE",
            "-co", "PREDICTOR=3",
            str(vrt20),
            str(out_20),
        ])

    meta20 = inspect_raster(out_20)
    meta20.update({
        "id": "worldpop_bel_20band",
        "title": "WorldPop 2020 Belgium 20-Band Age/Sex Demographics (EPSG:32631 100m)",
        "source_url": WORLDPOP_AGESEX_DIR,
        "source_urls": source_urls,
        "band_names": [Path(f).stem for f in selected],
        "license": "CC BY 4.0 (WorldPop, University of Southampton)",
        "version": "Global_2000_2020 / 2020",
        "download_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "preprocessing": "20 official Belgium age/sex Float32 rasters stacked into EPSG:32631 20-band DEFLATE tiled COG",
    })
    return pop_meta, meta20


def acquire_geoboundaries(raw_dir: Path) -> dict[str, dict]:
    out = {}
    for key, api_url in GEOBOUNDARIES_URLS.items():
        meta_bytes = fetch_url(api_url)
        info = json.loads(meta_bytes.decode("utf-8"))
        if isinstance(info, list):
            info = info[0]
        gj_url = info.get("gjDownloadURL") or info.get("simplifiedGeometryGeoJSON")
        if not gj_url:
            raise RuntimeError(f"geoBoundaries API returned no gjDownloadURL for {key}: {info}")
        dest = raw_dir / f"{key}.geojson"
        if not dest.exists():
            fetch_url(gj_url, dest)
        out[key] = {
            "api_url": api_url,
            "download_url": gj_url,
            "license": info.get("boundaryLicense", "geoBoundaries Open License"),
            "year": info.get("boundaryYearRepresented"),
            "path": str(dest),
            "sha256": sha256_file(dest),
            "bytes": dest.stat().st_size,
        }
    return out


def load_admin_polygons(gj_paths: list[Path], target_crs: str, clip_bounds: list[float], min_area: float) -> list[dict]:
    transformer = Transformer.from_crs("EPSG:4326", target_crs, always_xy=True)
    # Inset clip box slightly from exact raster boundary to avoid zero-width edge slivers
    xmin, ymin, xmax, ymax = clip_bounds
    dx = (xmax - xmin) * 0.002
    dy = (ymax - ymin) * 0.002
    clip_box = box(xmin + dx, ymin + dy, xmax - dx, ymax - dy)

    feats = []
    seen = 0
    for p in gj_paths:
        data = json.loads(p.read_text())
        prefix = p.stem
        for i, feat in enumerate(data.get("features", [])):
            g = shape(feat["geometry"])
            if CRS.from_user_input(target_crs) != CRS.from_epsg(4326):
                g = shapely_transform(transformer.transform, g)
            g = clean_polygon(g, min_area=min_area)
            if g is None or not g.intersects(clip_box):
                continue
            clipped = clean_polygon(g.intersection(clip_box), min_area=min_area)
            if clipped is None:
                continue
            props = feat.get("properties") or {}
            name = str(props.get("shapeName") or props.get("shapeID") or f"{prefix}_{i}")
            feats.append({
                "zone_id": f"{prefix}_{seen:04d}",
                "label": name,
                "geom": clipped,
            })
            seen += 1
    return feats


def build_workloads(rasters: dict[str, dict], boundaries: dict[str, dict], zones_dir: Path) -> dict[str, dict]:
    rng = random.Random(SEED)
    workloads: dict[str, dict] = {}
    t_4326_to_utm = Transformer.from_crs("EPSG:4326", "EPSG:32631", always_xy=True)
    t_utm_to_4326 = Transformer.from_crs("EPSG:32631", "EPSG:4326", always_xy=True)

    bel_adm4 = Path(boundaries["bel_adm4"]["path"])
    nld_adm2 = Path(boundaries["nld_adm2"]["path"])

    # --- 1. WorldCover 10m COG (EPSG:4326, 36,000 x 36,000, [3E..6E, 51N..54N]) ---
    wc = rasters["worldcover_10m_cog"]
    wc_dir = zones_dir / "worldcover_10m_cog"
    # Center (4.50E, 51.50N) cleanly fits circles up to 48 km radius inside N51E003
    cx_u, cy_u = t_4326_to_utm.transform(4.50, 51.50)

    def circle_4326(lon: float, lat: float, radius_m: float, n_pts: int = 128) -> Polygon:
        ux, uy = t_4326_to_utm.transform(lon, lat)
        return clean_polygon(shapely_transform(t_utm_to_4326.transform, make_circle_utm(ux, uy, radius_m, n_pts)), 1e-10)

    # Scaling circles: 1 km, 3 km, 10 km, 25 km, 48 km (~31k px -> ~72M px!)
    for r_km in [1, 3, 10, 25, 48]:
        g = circle_4326(4.50, 51.50, r_km * 1000.0)
        workloads[f"wc_scale_{r_km:02d}km"] = write_zones(
            [{"zone_id": f"wc_r{r_km:02d}km", "label": f"Circle {r_km} km", "geom": g}],
            wc["crs"], wc_dir / f"scale_{r_km:02d}km", wc,
        )

    # Repeated 25 interactive catchments across N51E003
    rep25 = []
    for i in range(25):
        lon = rng.uniform(3.45, 5.55)
        lat = rng.uniform(51.15, 51.85)
        r_m = rng.uniform(3000.0, 14000.0)
        rep25.append({"zone_id": f"wc_rep_{i:02d}", "label": f"Catchment {i}", "geom": circle_4326(lon, lat, r_m, 96)})
    workloads["wc_repeated_25"] = write_zones(rep25, wc["crs"], wc_dir / "repeated_25", wc)

    # Real municipalities overlapping N51E003 (Belgium + Netherlands)
    wc_admin = load_admin_polygons([bel_adm4, nld_adm2], wc["crs"], wc["bounds"], min_area=1e-5)
    workloads["wc_batch_admin"] = write_zones(wc_admin, wc["crs"], wc_dir / "batch_admin", wc)

    # Highest-vertex real coastal/enclave municipality + jagged 6000-vertex adversarial polygon
    wc_complex_real = max(wc_admin, key=lambda f: count_vertices(f["geom"]))
    workloads["wc_single_complex_real"] = write_zones([wc_complex_real], wc["crs"], wc_dir / "single_complex_real", wc)

    jagged_utm = make_jagged_corridor(cx_u, cy_u, 15000.0, n_pts=6000)
    jagged_4326 = clean_polygon(shapely_transform(t_utm_to_4326.transform, jagged_utm), 1e-10)
    workloads["wc_adv_high_vertex"] = write_zones(
        [{"zone_id": "wc_jagged_6k", "label": "High-vertex 6000-pt coastal stress", "geom": jagged_4326}],
        wc["crs"], wc_dir / "adv_high_vertex", wc,
    )

    # 1,000 regular hex cells inside [3.5E..5.5E, 51.15N..51.85N]
    hex_wc = [
        {"zone_id": f"wc_hex_{i:04d}", "label": f"Hex {i}", "geom": p}
        for i, p in enumerate(make_hex_grid(3.50, 51.15, 5.50, 51.85, 1000))
    ]
    workloads["wc_batch_hex_1000"] = write_zones(hex_wc, wc["crs"], wc_dir / "batch_hex_1000", wc)

    # Live AWS S3 WorldCover remote zone (10 km circle near Antwerp)
    workloads["wc_remote_s3"] = write_zones(
        [{"zone_id": "wc_s3_antwerp_10km", "label": "Antwerp 10km (live S3)", "geom": circle_4326(4.42, 51.22, 10000.0)}],
        wc["crs"], wc_dir / "remote_s3", wc,
    )

    # --- 2. Copernicus DEM 30m UTM (EPSG:32631) ---
    dem = rasters["copernicus_dem_30m_utm"]
    dem_dir = zones_dir / "copernicus_dem_30m_utm"
    dem_admin = load_admin_polygons([bel_adm4], dem["crs"], dem["bounds"], min_area=1e4)
    workloads["dem_batch_admin"] = write_zones(dem_admin, dem["crs"], dem_dir / "batch_admin", dem)

    bx, by = t_4326_to_utm.transform(4.35, 50.85)  # Brussels
    for tag, r_km in [("small_2km", 2), ("medium_12km", 12), ("large_35km", 35)]:
        g = make_circle_utm(bx, by, r_km * 1000.0)
        workloads[f"dem_single_{tag}"] = write_zones(
            [{"zone_id": f"dem_{tag}", "label": f"Brussels {r_km}km", "geom": g}],
            dem["crs"], dem_dir / f"single_{tag}", dem,
        )

    # Repeated 25 catchments on DEM
    dem_b = dem["bounds"]
    dem_rep25 = []
    for i in range(25):
        x = rng.uniform(dem_b[0] + 25000, dem_b[2] - 25000)
        y = rng.uniform(dem_b[1] + 25000, dem_b[3] - 25000)
        r_m = rng.uniform(3000.0, 18000.0)
        dem_rep25.append({"zone_id": f"dem_rep_{i:02d}", "label": f"DEM catchment {i}", "geom": make_circle_utm(x, y, r_m, 96)})
    workloads["dem_repeated_25"] = write_zones(dem_rep25, dem["crs"], dem_dir / "repeated_25", dem)

    # Adversarial quantile polygon: ~150k-350k pixels (10 km radius @ 30m = ~349k cells, safely < 1M cap)
    workloads["dem_adv_quantile"] = write_zones(
        [{"zone_id": "dem_quantile_10km", "label": "Ardennes 10km (~349k cells)", "geom": make_circle_utm(*t_4326_to_utm.transform(5.10, 50.35), 10000.0)}],
        dem["crs"], dem_dir / "adv_quantile", dem,
    )

    # Adversarial 100 tiny sub-pixel boxes (18m x 18m = 0.36 pixel on 30m DEM!)
    tiny_dem = []
    for i in range(100):
        tx = rng.uniform(dem_b[0] + 20000, dem_b[2] - 20000)
        ty = rng.uniform(dem_b[1] + 20000, dem_b[3] - 20000)
        tiny_dem.append({"zone_id": f"dem_tiny_{i:03d}", "label": f"Subpixel {i}", "geom": box(tx, ty, tx + 18.0, ty + 18.0)})
    workloads["dem_adv_tiny_100"] = write_zones(tiny_dem, dem["crs"], dem_dir / "adv_tiny_100", dem)

    # Adversarial high-vertex 6000-pt polygon on DEM
    workloads["dem_adv_high_vertex"] = write_zones(
        [{"zone_id": "dem_jagged_6k", "label": "High-vertex 6000-pt DEM", "geom": make_jagged_corridor(bx, by, 15000.0, 6000)}],
        dem["crs"], dem_dir / "adv_high_vertex", dem,
    )

    # Live AWS S3 DEM tile N50_00_E004_00 (EPSG:4326, [4E..5E, 50N..51N])
    s3_dem_meta = {"resolution": [1.0 / 2400.0, 1.0 / 3600.0]}
    workloads["dem_remote_s3"] = write_zones(
        [{"zone_id": "dem_s3_namur_12km", "label": "Namur/Brussels 12km (live S3)", "geom": circle_4326(4.55, 50.55, 12000.0)}],
        "EPSG:4326", dem_dir / "remote_s3", s3_dem_meta,
    )

    # --- 3. WorldPop 100m (1-band) & WorldPop 20-band Demographics (EPSG:32631) ---
    wp1 = rasters["worldpop_bel_100m"]
    wp20 = rasters["worldpop_bel_20band"]
    wp_dir = zones_dir / "worldpop_bel"
    wp_admin = load_admin_polygons([bel_adm4], wp1["crs"], wp1["bounds"], min_area=1e4)
    workloads["wp_batch_admin"] = write_zones(wp_admin, wp1["crs"], wp_dir / "batch_admin", wp1)

    for tag, r_km in [("small_3km", 3), ("medium_15km", 15), ("horizon_30km", 30), ("large_45km", 45)]:
        g = make_circle_utm(bx, by, r_km * 1000.0)
        workloads[f"wp_single_{tag}"] = write_zones(
            [{"zone_id": f"wp_{tag}", "label": f"Brussels {r_km}km", "geom": g}],
            wp1["crs"], wp_dir / f"single_{tag}", wp1,
        )

    wp_b = wp1["bounds"]
    wp_rep25 = []
    for i in range(25):
        x = rng.uniform(wp_b[0] + 35000, wp_b[2] - 35000)
        y = rng.uniform(wp_b[1] + 35000, wp_b[3] - 35000)
        r_m = rng.uniform(4000.0, 22000.0)
        wp_rep25.append({"zone_id": f"wp_rep_{i:02d}", "label": f"WP catchment {i}", "geom": make_circle_utm(x, y, r_m, 96)})
    workloads["wp_repeated_25"] = write_zones(wp_rep25, wp1["crs"], wp_dir / "repeated_25", wp1)

    # 1,000 regular hex cells across Belgium for 20-band demographic batch
    hex_wp = [
        {"zone_id": f"wp_hex_{i:04d}", "label": f"WP Hex {i}", "geom": p}
        for i, p in enumerate(make_hex_grid(wp_b[0] + 20000, wp_b[1] + 20000, wp_b[2] - 20000, wp_b[3] - 20000, 1000))
    ]
    workloads["wp_batch_hex_1000"] = write_zones(hex_wp, wp20["crs"], wp_dir / "batch_hex_1000", wp20)

    # 100 tiny sub-pixel polygons (60m x 60m = 0.36 px on 100m WorldPop)
    tiny_wp = []
    for i in range(100):
        tx = rng.uniform(wp_b[0] + 30000, wp_b[2] - 30000)
        ty = rng.uniform(wp_b[1] + 30000, wp_b[3] - 30000)
        tiny_wp.append({"zone_id": f"wp_tiny_{i:03d}", "label": f"WP Subpixel {i}", "geom": box(tx, ty, tx + 60.0, ty + 60.0)})
    workloads["wp_adv_tiny_100"] = write_zones(tiny_wp, wp1["crs"], wp_dir / "adv_tiny_100", wp1)

    return workloads


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()

    work = args.work.resolve()
    out = args.out.resolve()
    raw_dir = work / "raw"
    raster_dir = work / "rasters"
    zones_dir = work / "zones"
    for d in [raw_dir, raster_dir, zones_dir, out]:
        d.mkdir(parents=True, exist_ok=True)

    started = time.perf_counter()
    print("[acquire] Fetching ESA WorldCover 10m 2021 COG...", flush=True)
    wc = acquire_worldcover(raw_dir, raster_dir)
    print("[acquire] Fetching Copernicus DEM GLO-30 tiles & warping to EPSG:32631...", flush=True)
    dem = acquire_copernicus_dem(raw_dir, raster_dir)
    print("[acquire] Fetching WorldPop Belgium 100m population & 20-band demographics...", flush=True)
    wp1, wp20 = acquire_worldpop(raw_dir, raster_dir)
    print("[acquire] Fetching geoBoundaries administrative polygons...", flush=True)
    boundaries = acquire_geoboundaries(raw_dir)

    rasters = {
        "worldcover_10m_cog": wc,
        "copernicus_dem_30m_utm": dem,
        "worldpop_bel_100m": wp1,
        "worldpop_bel_20band": wp20,
    }
    print("[acquire] Generating deterministic polygon workloads...", flush=True)
    workloads = build_workloads(rasters, boundaries, zones_dir)

    # Free raw intermediates to conserve runner disk space
    shutil.rmtree(raw_dir, ignore_errors=True)

    manifest = {
        "schema": "skarve_sota_datasets_v1",
        "seed": SEED,
        "generated_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "elapsed_s": round(time.perf_counter() - started, 2),
        "rasters": rasters,
        "boundaries": boundaries,
        "workloads": workloads,
    }
    (out / "dataset_manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"[acquire] Done in {manifest['elapsed_s']}s. Rasters: {list(rasters.keys())}", flush=True)
    for k, r in rasters.items():
        print(f"  - {k}: {r['width']}x{r['height']}x{r['bands']} ({r['dtype']}, {r['bytes']/1e6:.1f} MB, {r['crs']})", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
