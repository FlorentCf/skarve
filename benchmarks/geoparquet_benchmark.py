#!/usr/bin/env python3
"""Reproducible GeoParquet 2.0 & Joint Vector-Raster Benchmark Suite for Skarve.

Compares:
  A. Skarve GeoJSON ingestion (cleave_columns)
  B. Skarve WKB-in-JSON ingestion (cleave_columns)
  C. Skarve Arrow WKB workflow (PyArrow read -> cleave_arrow)
  D. GeoPandas + Skarve workflow (gpd.read_parquet -> cleave_arrow -> to_parquet)
  E. Direct Skarve GeoParquet 1.1 (with covering.bbox)
  F. Direct Skarve GeoParquet 2.0 (shared_scan, streaming, hybrid_spatial, auto)
  G. Spatially sorted vs deliberately shuffled GeoParquet 2.0
  H. exactextract 0.3.0 (Class 1 exact fractional coverage)

Run:
    PYTHONPATH=bindings/python python3 benchmarks/geoparquet_benchmark.py --out benchmarks/geoparquet_results.json
"""
from __future__ import annotations

import argparse
import functools
import http.server
import json
import os
from pathlib import Path
import resource
import socketserver
import subprocess
import sys
import tempfile
import threading
import time

import geopandas as gpd
import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import rasterio
from rasterio.transform import from_origin
from shapely.geometry import MultiPolygon, Polygon, box

import skarve


def _morton(ix: int, iy: int) -> int:
    def spread(v: int) -> int:
        v &= 0xFFFF
        v = (v | (v << 8)) & 0x00FF00FF
        v = (v | (v << 4)) & 0x0F0F0F0F
        v = (v | (v << 2)) & 0x33333333
        v = (v | (v << 1)) & 0x55555555
        return v
    return spread(ix) | (spread(iy) << 1)


def make_tiled_geotiff(path: Path, size: int = 2048, tile: int = 256, crs: str = "EPSG:3857") -> Path:
    rng = np.random.default_rng(12345)
    data = rng.uniform(0.0, 500.0, size=(1, size, size)).astype(np.float32)
    profile = {
        "driver": "GTiff",
        "height": size,
        "width": size,
        "count": 1,
        "dtype": "float32",
        "crs": crs,
        "transform": from_origin(0.0, float(size), 1.0, 1.0),
        "tiled": True,
        "blockxsize": tile,
        "blockysize": tile,
        "compress": "deflate",
    }
    with rasterio.open(path, "w", **profile) as dst:
        dst.write(data)
    return path


def make_building_footprints(
    n: int,
    raster_size: int,
    *,
    sorted_spatial: bool = True,
    outside_fraction: float = 0.0,
    seed: int = 7,
) -> gpd.GeoDataFrame:
    rng = np.random.default_rng(seed)
    n_out = int(n * outside_fraction)
    n_in = n - n_out
    xs_in = rng.uniform(5.0, raster_size - 25.0, size=n_in)
    ys_in = rng.uniform(5.0, raster_size - 25.0, size=n_in)
    ws_in = rng.uniform(4.0, 16.0, size=n_in)
    hs_in = rng.uniform(4.0, 16.0, size=n_in)

    xs_out = rng.uniform(raster_size + 500.0, raster_size + 5000.0, size=n_out)
    ys_out = rng.uniform(raster_size + 500.0, raster_size + 5000.0, size=n_out)
    ws_out = rng.uniform(4.0, 16.0, size=n_out)
    hs_out = rng.uniform(4.0, 16.0, size=n_out)

    xs = np.concatenate([xs_in, xs_out])
    ys = np.concatenate([ys_in, ys_out])
    ws = np.concatenate([ws_in, ws_out])
    hs = np.concatenate([hs_in, hs_out])

    if sorted_spatial:
        max_c = float(max(xs.max(), ys.max(), 1.0))
        keys = np.array([
            _morton(int(x / max_c * 65535), int(y / max_c * 65535))
            for x, y in zip(xs, ys)
        ])
        order = np.argsort(keys, kind="stable")
    else:
        order = rng.permutation(n)

    xs, ys, ws, hs = xs[order], ys[order], ws[order], hs[order]
    geoms = [box(float(x), float(y), float(x + w), float(y + h)) for x, y, w, h in zip(xs, ys, ws, hs)]
    ids = [f"b_{i}" for i in range(n)]
    return gpd.GeoDataFrame({"zone_id": ids, "area_cls": np.arange(n, dtype=np.int32) % 8}, geometry=geoms, crs="EPSG:3857")


def make_overlapping_catchments(n: int, raster_size: int, seed: int = 99) -> gpd.GeoDataFrame:
    rng = np.random.default_rng(seed)
    xs = rng.uniform(80.0, raster_size - 80.0, size=n)
    ys = rng.uniform(80.0, raster_size - 80.0, size=n)
    geoms = []
    angles = np.linspace(0.0, 2.0 * np.pi, 17)
    cos_a, sin_a = np.cos(angles), np.sin(angles)
    for x, y in zip(xs, ys):
        r = float(rng.uniform(25.0, 65.0))
        pts = [(float(x + r * ca), float(y + r * sa)) for ca, sa in zip(cos_a, sin_a)]
        pts[-1] = pts[0]
        geoms.append(Polygon(pts))
    return gpd.GeoDataFrame({"zone_id": [f"c_{i}" for i in range(n)]}, geometry=geoms, crs="EPSG:3857")


def _peak_rss_mb() -> float:
    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024.0


def _run_subprocess_bench(script_body: str, env_extra: dict | None = None) -> dict:
    env = os.environ.copy()
    env["PYTHONPATH"] = str(Path(__file__).resolve().parents[1] / "bindings" / "python")
    if env_extra:
        env.update(env_extra)
    code = (
        "import json, resource, time\n"
        + script_body
        + "\nres['peak_rss_mb'] = round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024.0, 2)\n"
        + "print('__BENCH_JSON__' + json.dumps(res))\n"
    )
    proc = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, env=env, check=False)
    if proc.returncode != 0:
        raise RuntimeError(f"Benchmark subprocess failed (rc={proc.returncode}):\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}")
    for line in proc.stdout.splitlines():
        if line.startswith("__BENCH_JSON__"):
            return json.loads(line[len("__BENCH_JSON__"):])
    raise RuntimeError(f"Missing bench output:\n{proc.stdout}\n{proc.stderr}")


class _RangeHTTPHandler(http.server.SimpleHTTPRequestHandler):
    def do_HEAD(self):
        path = self.translate_path(self.path)
        size = os.path.getsize(path)
        self.send_response(200)
        self.send_header("Content-Length", str(size))
        self.send_header("Accept-Ranges", "bytes")
        self.end_headers()

    def do_GET(self):
        path = self.translate_path(self.path)
        size = os.path.getsize(path)
        rng = self.headers.get("Range")
        if rng and rng.startswith("bytes="):
            s_str, e_str = rng[6:].split("-", 1)
            start = int(s_str)
            end = min(int(e_str) if e_str else size - 1, size - 1)
            with open(path, "rb") as f:
                f.seek(start)
                body = f.read(end - start + 1)
            self.send_response(206)
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        else:
            with open(path, "rb") as f:
                body = f.read()
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    def log_message(self, format, *args):
        pass


def run_all_benchmarks(out_path: Path):
    results: dict = {"host": {"cpus": os.cpu_count()}, "workloads": {}}
    with tempfile.TemporaryDirectory(prefix="skarve_gp_bench_") as td:
        tmp = Path(td)
        print("Generating synthetic raster & GeoParquet fixtures...")
        r2048 = make_tiled_geotiff(tmp / "r2048.tif", size=2048, tile=256)
        r4096 = make_tiled_geotiff(tmp / "r4096.tif", size=4096, tile=256)

        # Compile SKV for r2048
        r2048_skv = tmp / "r2048.skv"
        with skarve.Engine() as eng:
            eng.infuse(r2048).compile(r2048_skv, chunk_edge=256)

        # ---- Workload 1: Ingestion Methods A-F + exactextract (10,000 buildings, r2048) ----
        print("\n[W1] 10,000 building footprints: Methods A-F + exactextract...")
        gdf_10k = make_building_footprints(10_000, 2048, sorted_spatial=True)
        gp20_10k = tmp / "b10k_v20.parquet"
        gp11_10k = tmp / "b10k_v11.parquet"
        gdf_10k.to_parquet(gp20_10k, schema_version="2.0.0", row_group_size=2500)
        gdf_10k.to_parquet(gp11_10k, schema_version="1.1.0", write_covering_bbox=True, row_group_size=2500)

        w1 = {
            "file_sizes_kb": {
                "geoparquet_2_0": round(gp20_10k.stat().st_size / 1024.0, 1),
                "geoparquet_1_1_bbox": round(gp11_10k.stat().st_size / 1024.0, 1),
            },
            "methods": {},
        }

        # Method A: GeoJSON (1k scaled note or 10k direct)
        w1["methods"]["A_geojson_cleave_columns"] = _run_subprocess_bench(f"""
import geopandas as gpd, skarve
t0 = time.perf_counter()
gdf = gpd.read_parquet({str(gp20_10k)!r})
t1 = time.perf_counter()
zones = [{{"id": str(i), "version": "v1", "geometry": g.__geo_interface__}} for i, g in enumerate(gdf.geometry)]
t2 = time.perf_counter()
with skarve.Engine() as eng:
    out = eng.cleave_columns({{"zones": zones, "slices": [{{"id": "s0", "spec": {{"location": {str(r2048)!r}}}}}], "crs": "EPSG:3857", "metrics": ["sum","mean","min","max","count"]}})
t3 = time.perf_counter()
res = {{"vector_load_ms": round((t1-t0)*1000,2), "prep_ms": round((t2-t1)*1000,2), "exec_ms": round((t3-t2)*1000,2), "total_ms": round((t3-t0)*1000,2), "rows": len(out["columns"]["zone_id"])}}
""")

        # Method C: PyArrow read -> cleave_arrow (improved with zero-hex WKB core!)
        w1["methods"]["C_pyarrow_cleave_arrow"] = _run_subprocess_bench(f"""
import pyarrow.parquet as pq, skarve
t0 = time.perf_counter()
tbl = pq.read_table({str(gp20_10k)!r}, columns=["zone_id", "geometry"])
wkb = tbl.column("geometry").combine_chunks()
t1 = time.perf_counter()
with skarve.Engine() as eng:
    rb = eng.cleave_arrow({{"zones": wkb, "slices": [{{"id": "s0", "spec": {{"location": {str(r2048)!r}}}}}], "crs": "EPSG:3857", "metrics": ["sum","mean","min","max","count"]}})
t2 = time.perf_counter()
res = {{"vector_load_ms": round((t1-t0)*1000,2), "exec_ms": round((t2-t1)*1000,2), "total_ms": round((t2-t0)*1000,2), "rows": rb.num_rows}}
""")

        # Method D: GeoPandas read -> cleave_arrow
        w1["methods"]["D_geopandas_cleave_arrow"] = _run_subprocess_bench(f"""
import geopandas as gpd, skarve
t0 = time.perf_counter()
gdf = gpd.read_parquet({str(gp20_10k)!r})
t1 = time.perf_counter()
with skarve.Engine() as eng:
    rb = eng.cleave_arrow({{"zones": gdf, "slices": [{{"id": "s0", "spec": {{"location": {str(r2048)!r}}}}}], "crs": "EPSG:3857", "metrics": ["sum","mean","min","max","count"]}})
t2 = time.perf_counter()
res = {{"vector_load_ms": round((t1-t0)*1000,2), "exec_ms": round((t2-t1)*1000,2), "total_ms": round((t2-t0)*1000,2), "rows": rb.num_rows}}
""")

        # Method E: Direct Skarve GeoParquet 1.1
        w1["methods"]["E_skarve_geoparquet_1_1"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
rb, m = skarve.cleave(raster={str(r2048)!r}, zones={str(gp11_10k)!r}, id_column="zone_id", stats=["sum","mean","min","max","count"], return_metrics=True)
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": rb.num_rows, "metrics": m}}
""")

        # Method F: Direct Skarve GeoParquet 2.0 (in-memory Arrow + direct Parquet write)
        w1["methods"]["F_skarve_geoparquet_2_0_arrow"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
rb, m = skarve.cleave(raster={str(r2048)!r}, zones={str(gp20_10k)!r}, id_column="zone_id", stats=["sum","mean","min","max","count"], return_metrics=True)
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": rb.num_rows, "metrics": m}}
""")

        out_gp20 = tmp / "out_10k_v20.parquet"
        w1["methods"]["F_skarve_geoparquet_2_0_write_enriched"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r2048)!r}, zones={str(gp20_10k)!r}, id_column="zone_id", passthrough=["zone_id","area_cls"], stats=["sum","mean","min","max","count"], include_geometry=True, output={str(out_gp20)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": m["output_rows"], "metrics": m}}
""")

        # External Engine: exactextract 0.3.0 (Class 1)
        w1["methods"]["EXT_exactextract_0_3_0"] = _run_subprocess_bench(f"""
import geopandas as gpd, exactextract
t0 = time.perf_counter()
gdf = gpd.read_parquet({str(gp20_10k)!r})
t1 = time.perf_counter()
df = exactextract.exact_extract({str(r2048)!r}, gdf, ["sum","mean","min","max","count"], include_cols=["zone_id"], output="pandas")
t2 = time.perf_counter()
res = {{"vector_load_ms": round((t1-t0)*1000,2), "exec_ms": round((t2-t1)*1000,2), "total_ms": round((t2-t0)*1000,2), "rows": len(df)}}
""")
        results["workloads"]["W1_10k_buildings_methods_comparison"] = w1

        # ---- Workload 2: Spatially Sorted vs Shuffled (30k all strategies + 100k streaming/hybrid) ----
        print("\n[W2] 30k (all strategies) & 100k (streaming/hybrid): Spatially Sorted vs Shuffled...")
        gdf_30k_sorted = make_building_footprints(30_000, 4096, sorted_spatial=True, seed=11)
        gdf_30k_shuffled = make_building_footprints(30_000, 4096, sorted_spatial=False, seed=11)
        p_30k_sorted = tmp / "b30k_sorted.parquet"
        p_30k_shuffled = tmp / "b30k_shuffled.parquet"
        gdf_30k_sorted.to_parquet(p_30k_sorted, schema_version="2.0.0", row_group_size=5_000)
        gdf_30k_shuffled.to_parquet(p_30k_shuffled, schema_version="2.0.0", row_group_size=5_000)

        gdf_100k_sorted = make_building_footprints(100_000, 4096, sorted_spatial=True, seed=11)
        gdf_100k_shuffled = make_building_footprints(100_000, 4096, sorted_spatial=False, seed=11)
        p_100k_sorted = tmp / "b100k_sorted.parquet"
        p_100k_shuffled = tmp / "b100k_shuffled.parquet"
        gdf_100k_sorted.to_parquet(p_100k_sorted, schema_version="2.0.0", row_group_size=10_000)
        gdf_100k_shuffled.to_parquet(p_100k_shuffled, schema_version="2.0.0", row_group_size=10_000)

        w2 = {}
        shared_30k_budget = {"working_bytes": 1024 << 20, "geometry_bytes": 384 << 20, "output_bytes": 128 << 20}
        for label, p_file in [("sorted", p_30k_sorted), ("shuffled", p_30k_shuffled)]:
            for strat in ("shared_scan", "streaming", "hybrid_spatial"):
                out_p = tmp / f"out_30k_{label}_{strat}.parquet"
                b_arg = f", budget={shared_30k_budget!r}" if strat == "shared_scan" else ""
                w2[f"30k_{label}_{strat}"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r4096)!r}, zones={str(p_file)!r}, id_column="zone_id", strategy={strat!r}, batch_size=5000{b_arg}, output={str(out_p)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "zones_per_sec": round(30000.0 / (t1-t0), 1), "metrics": m}}
""")
        for label, p_file in [("sorted", p_100k_sorted), ("shuffled", p_100k_shuffled)]:
            for strat in ("streaming", "hybrid_spatial"):
                out_p = tmp / f"out_100k_{label}_{strat}.parquet"
                w2[f"100k_{label}_{strat}"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r4096)!r}, zones={str(p_file)!r}, id_column="zone_id", strategy={strat!r}, batch_size=10000, output={str(out_p)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "zones_per_sec": round(100000.0 / (t1-t0), 1), "metrics": m}}
""")
        # 1-thread vs 4-thread scaling on 100k sorted streaming
        for th in (1, 4):
            out_p = tmp / f"out_100k_sorted_t{th}.parquet"
            w2[f"100k_sorted_streaming_threads_{th}"] = _run_subprocess_bench(
                f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r4096)!r}, zones={str(p_100k_sorted)!r}, id_column="zone_id", strategy="streaming", batch_size=10000, output={str(out_p)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "zones_per_sec": round(100000.0 / (t1-t0), 1), "metrics": m}}
""",
                env_extra={"SKARVE_THREADS": str(th)},
            )
        results["workloads"]["W2_100k_sorted_vs_shuffled_and_strategies"] = w2

        # ---- Workload 3: Predominantly Outside Raster Extent (50,000 zones, 90% outside) ----
        print("\n[W3] 50,000 zones (90% outside): Row-group pruning ON vs OFF (local & remote HTTP)...")
        gdf_out90 = make_building_footprints(50_000, 2048, sorted_spatial=True, outside_fraction=0.90, seed=21)
        p_out90 = tmp / "out90_50k.parquet"
        gdf_out90.to_parquet(p_out90, schema_version="2.0.0", row_group_size=5000)

        w3 = {"file_size_bytes": p_out90.stat().st_size}
        for prune in (True, False):
            out_p = tmp / f"out90_prune_{prune}.parquet"
            w3[f"local_prune_{prune}"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r2048)!r}, zones={str(p_out90)!r}, id_column="zone_id", strategy="streaming", batch_size=5000, prune_row_groups={prune!r}, output={str(out_p)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "metrics": m}}
""")

        # Remote HTTP selective range read benchmark
        handler = functools.partial(_RangeHTTPHandler, directory=str(tmp))
        with socketserver.TCPServer(("127.0.0.1", 0), handler) as httpd:
            port = httpd.server_address[1]
            t = threading.Thread(target=httpd.serve_forever, daemon=True)
            t.start()
            try:
                url = f"http://127.0.0.1:{port}/{p_out90.name}"
                for prune in (True, False):
                    out_p = tmp / f"out90_http_prune_{prune}.parquet"
                    w3[f"http_prune_{prune}"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r2048)!r}, zones={url!r}, id_column="zone_id", strategy="streaming", batch_size=5000, prune_row_groups={prune!r}, output={str(out_p)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "metrics": m}}
""")
            finally:
                httpd.shutdown()
        results["workloads"]["W3_50k_90pct_outside_pruning_local_and_http"] = w3

        # ---- Workload 4: Highly Overlapping Catchments (5,000 zones) & SKV vs GeoTIFF ----
        print("\n[W4] 5,000 overlapping catchments: GeoTIFF vs SKV vs exactextract...")
        gdf_ov = make_overlapping_catchments(5_000, 2048)
        p_ov = tmp / "catchments_5k.parquet"
        gdf_ov.to_parquet(p_ov, schema_version="2.0.0", row_group_size=2500)
        w4 = {}
        w4["skarve_geotiff_shared_scan"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
rb, m = skarve.cleave(raster={str(r2048)!r}, zones={str(p_ov)!r}, id_column="zone_id", strategy="shared_scan", return_metrics=True)
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": rb.num_rows, "metrics": m}}
""")
        w4["skarve_skv_shared_scan"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
rb, m = skarve.cleave(raster={str(r2048_skv)!r}, zones={str(p_ov)!r}, id_column="zone_id", strategy="shared_scan", return_metrics=True)
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": rb.num_rows, "metrics": m}}
""")
        w4["exactextract_geotiff"] = _run_subprocess_bench(f"""
import geopandas as gpd, exactextract
t0 = time.perf_counter()
gdf = gpd.read_parquet({str(p_ov)!r})
df = exactextract.exact_extract({str(r2048)!r}, gdf, ["sum","mean","min","max","count"], include_cols=["zone_id"], output="pandas")
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": len(df)}}
""")
        results["workloads"]["W4_5k_overlapping_catchments_geotiff_vs_skv_vs_exactextract"] = w4

        # ---- Workload 5: Row-group size sweep (100k sorted) & 1,000 complex polygons with holes ----
        print("\n[W5] Row-group size sweep (2.5k vs 10k vs 50k) & 1,000 complex polygons with holes...")
        w5 = {}
        for rg_sz in (2500, 10000, 50000):
            p_rg = tmp / f"b100k_sorted_rg{rg_sz}.parquet"
            gdf_100k_sorted.to_parquet(p_rg, schema_version="2.0.0", row_group_size=rg_sz)
            out_p = tmp / f"out_100k_rg{rg_sz}.parquet"
            bs = min(rg_sz, 16384)
            w5[f"sorted_streaming_rg_{rg_sz}"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
m = skarve.cleave(raster={str(r4096)!r}, zones={str(p_rg)!r}, id_column="zone_id", strategy="streaming", batch_size={bs}, output={str(out_p)!r})
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "file_kb": round({p_rg.stat().st_size} / 1024.0, 1), "metrics": m}}
""")

        # 1,000 complex polygons (64-vertex outer ring + 16-vertex hole)
        rng_c = np.random.default_rng(77)
        c_geoms = []
        ang_out = np.linspace(0.0, 2.0 * np.pi, 65)
        ang_in = np.linspace(2.0 * np.pi, 0.0, 17)
        for _ in range(1000):
            cx = float(rng_c.uniform(60.0, 1980.0))
            cy = float(rng_c.uniform(60.0, 1980.0))
            r_out = 25.0 + 6.0 * np.sin(5.0 * ang_out)
            outer = [(cx + float(r * np.cos(a)), cy + float(r * np.sin(a))) for r, a in zip(r_out, ang_out)]
            outer[-1] = outer[0]
            hole = [(cx + float(8.0 * np.cos(a)), cy + float(8.0 * np.sin(a))) for a in ang_in]
            hole[-1] = hole[0]
            c_geoms.append(Polygon(outer, [hole]))
        gdf_complex = gpd.GeoDataFrame({"zone_id": [f"cx_{i}" for i in range(1000)]}, geometry=c_geoms, crs="EPSG:3857")
        p_complex = tmp / "complex_1k.parquet"
        gdf_complex.to_parquet(p_complex, schema_version="2.0.0", row_group_size=500)
        w5["complex_1k_skarve_gp20"] = _run_subprocess_bench(f"""
import skarve
t0 = time.perf_counter()
rb, m = skarve.cleave(raster={str(r2048)!r}, zones={str(p_complex)!r}, id_column="zone_id", return_metrics=True)
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": rb.num_rows, "metrics": m}}
""")
        w5["complex_1k_exactextract"] = _run_subprocess_bench(f"""
import geopandas as gpd, exactextract
t0 = time.perf_counter()
gdf = gpd.read_parquet({str(p_complex)!r})
df = exactextract.exact_extract({str(r2048)!r}, gdf, ["sum","mean","min","max","count"], include_cols=["zone_id"], output="pandas")
t1 = time.perf_counter()
res = {{"total_ms": round((t1-t0)*1000,2), "rows": len(df)}}
""")
        results["workloads"]["W5_row_group_sizes_and_1k_complex_holes"] = w5

    out_path.write_text(json.dumps(results, indent=2))
    print(f"\nSaved full benchmark results to {out_path}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="benchmarks/geoparquet_results.json")
    args = ap.parse_args()
    run_all_benchmarks(Path(args.out))
