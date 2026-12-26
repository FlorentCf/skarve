"""End-to-end Python tests for Skarve v0.5.0 architectural & ecosystem capabilities."""
from __future__ import annotations

import json
import math
from pathlib import Path
import zlib

import numpy as np
import pytest
import rasterio
from rasterio.transform import Affine

from skarve import ArrowCResult, EngineError, Skarve


def _rect_poly(x0: float, y0: float, x1: float, y1: float) -> dict:
    return {
        "type": "Polygon",
        "coordinates": [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]],
    }


def _write_geotiff(
    path: Path,
    data: np.ndarray,
    transform: Affine,
    crs: str = "EPSG:3857",
    nodata: float | None = None,
) -> None:
    if data.ndim == 2:
        data = data[np.newaxis, :, :]
    count, height, width = data.shape
    with rasterio.open(
        path,
        "w",
        driver="GTiff",
        height=height,
        width=width,
        count=count,
        dtype=data.dtype,
        crs=crs,
        transform=transform,
        nodata=nodata,
        tiled=True,
        blockxsize=64,
        blockysize=64,
        compress="deflate",
    ) as dst:
        dst.write(data)


@pytest.mark.parametrize("layout", ["band", "pixel"])
@pytest.mark.parametrize("weighted", [False, True])
def test_carve_bounds_partial_histograms_and_merges_in_tile_order(tmp_path, monkeypatch, layout, weighted):
    # 625 tiles, with 4 histograms per tile. The last row and column of tiles
    # are only one pixel wide. The polygon covers part of those edge pixels.
    n = 385
    path = tmp_path / "blocks.tif"
    values = np.random.default_rng(42).integers(0, 256, (5, n, n), dtype="uint8")
    with rasterio.open(
        path, "w", driver="GTiff", width=n, height=n, count=len(values), dtype="uint8",
        transform=Affine(1, 0, 0, 0, -1, n), crs="EPSG:3857", tiled=True,
        blockxsize=16, blockysize=16, interleave=layout,
    ) as dst:
        dst.write(values)
    bands = [3, 0, 4, 2]
    query = dict(bands=bands, metrics=["sum", "histogram"], histogram_edges=list(range(257)))
    if weighted:
        query["weight_band"] = 1
        query["metrics"].append("weighted_sum")
    zone = _rect_poly(0.25, 0.5, n - 0.5, n - 0.25)
    edge = np.ones(n)
    edge[0], edge[-1] = 0.75, 0.5
    coverage = np.outer(edge, edge)
    with Skarve() as engine, engine.infuse(path) as src:
        one = src.carve(_rect_poly(1, 1, 2, 2), **query)
        monkeypatch.setenv("SKARVE_THREADS", "1")
        result = src.carve(zone, **query)
        monkeypatch.setenv("SKARVE_THREADS", "4")
        assert src.carve(zone, **query)["bands"] == result["bands"]
    info = result["streaming"]
    assert info["tiles_selected"] == 625
    assert one["streaming"]["reducer_bound_bytes"] < info["reducer_bound_bytes"] <= 32 << 20
    for band, row in zip(bands, result["bands"], strict=True):
        samples = values[band]
        counts = np.bincount(samples.ravel(), weights=coverage.ravel(), minlength=256)
        assert row["histogram"]["counts"] == counts.tolist()
        assert row["fractional_sum"] == (samples * coverage).sum()
        if weighted:
            assert row["weighted_sum"] == (samples * coverage * values[1]).sum()


def test_infuse_array_zero_copy_xarray_and_mutation_quarantine(tmp_path: Path):
    rng = np.random.default_rng(20261223)
    arr = rng.normal(loc=42.0, scale=15.0, size=(2, 128, 128)).astype(np.float32)
    arr[0, 10:20, 10:20] = -9999.0
    arr[1, 30:40, 50:60] = -9999.0
    transform = Affine(10.0, 0.0, 500_000.0, 0.0, -10.0, 6_000_000.0)
    tif_path = tmp_path / "ref.tif"
    _write_geotiff(tif_path, arr, transform, crs="EPSG:3857", nodata=-9999.0)

    zone = _rect_poly(500_055.25, 5_998_820.75, 501_190.5, 5_999_945.125)
    metrics = ["sum", "support", "mean", "min", "max", "count", "variance", "stddev", "median", "quantiles"]

    with Skarve() as sk:
        with sk.infuse(tif_path) as s_tif, sk.infuse_array(
            arr, transform, "EPSG:3857", nodata=-9999.0, copy=False
        ) as s_pin, sk.infuse_array(
            arr, transform.to_gdal(), "EPSG:3857", nodata=-9999.0, copy=True
        ) as s_cpy:
            r_tif = s_tif.carve(zone, metrics=metrics, quantiles=[0.25, 0.5, 0.75])
            r_pin = s_pin.carve(zone, metrics=metrics, quantiles=[0.25, 0.5, 0.75])
            r_cpy = s_cpy.carve(zone, metrics=metrics, quantiles=[0.25, 0.5, 0.75])

            for b in range(2):
                for key in (
                    "fractional_sum",
                    "covered_cell_equivalents",
                    "coverage_weighted_mean",
                    "min",
                    "max",
                    "valid_cell_count",
                    "variance",
                    "stddev",
                    "median",
                ):
                    assert r_pin["bands"][b][key] == r_tif["bands"][b][key]
                    assert r_cpy["bands"][b][key] == r_tif["bands"][b][key]
                assert r_pin["bands"][b]["quantiles"] == r_tif["bands"][b]["quantiles"]

            # Mutating a pinned zero-copy array mid-session must fail closed via BLAKE3 guard!
            arr_mut = arr.copy()
            with sk.infuse_array(arr_mut, transform, "EPSG:3857", nodata=-9999.0, copy=False) as s_guard:
                _ = s_guard.carve(zone, metrics=["sum"])
                arr_mut[0, 64, 64] = 123456.0
                with pytest.raises(EngineError, match="changed|mutated|invalidated"):
                    s_guard.carve(zone, metrics=["sum"])

        # Fake lightweight xarray.DataArray duck-type verification
        class _Coord:
            def __init__(self, vals):
                self.values = vals
                self.attrs = {}

        class _FakeDataArray:
            def __init__(self, values, xs, ys, attrs):
                self.values = values
                self.dims = ("band", "y", "x")
                self.coords = {"x": _Coord(xs), "y": _Coord(ys)}
                self.attrs = attrs

        xs = 500_005.0 + np.arange(128, dtype=np.float64) * 10.0
        ys = 5_999_995.0 - np.arange(128, dtype=np.float64) * 10.0
        da = _FakeDataArray(arr, xs, ys, {"crs": "EPSG:3857", "_FillValue": -9999.0})
        with sk.infuse_xarray(da) as s_xr:
            r_xr = s_xr.carve(zone, metrics=metrics, quantiles=[0.25, 0.5, 0.75])
            assert r_xr["bands"][0]["fractional_sum"] == r_tif["bands"][0]["fractional_sum"]
            assert r_xr["bands"][1]["variance"] == r_tif["bands"][1]["variance"]


def test_rotated_and_south_up_geotiff_exact_analytical_pullback(tmp_path: Path):
    # Construct a constant-value=10.0 rotated grid: cell area in world space is |det(A)|.
    # For rotation theta=30 deg and pixel spacing s=4.0 m: det = -s^2 = -16.0 m^2 per cell.
    theta = math.radians(30.0)
    s = 4.0
    # x = x0 + col * (s cos t) + row * (s sin t)
    # y = y0 + col * (s sin t) + row * (-s cos t)
    gt_rot = Affine(s * math.cos(theta), s * math.sin(theta), 1000.0, s * math.sin(theta), -s * math.cos(theta), 2000.0)
    data = np.full((1, 64, 64), 10.0, dtype=np.float64)
    rot_tif = tmp_path / "rotated.tif"
    _write_geotiff(rot_tif, data, gt_rot, crs="EPSG:3857")

    # Interior world square [1080, 1120] x [1900, 1940] (area = 40 * 40 = 1600 m^2 = 100.0 exact cells!)
    zone = _rect_poly(1080.0, 1900.0, 1120.0, 1940.0)

    with Skarve() as sk:
        # Default allow_rotated=False must strictly reject rotated rasters
        with pytest.raises(EngineError, match="rotated|north-up"):
            sk.infuse(rot_tif)

        with sk.infuse({"location": str(rot_tif), "allow_rotated": True}) as s_rot:
            res = s_rot.carve(zone, metrics=["sum", "support", "mean"])
            b0 = res["bands"][0]
            # 1600 m^2 / 16 m^2 per cell = 100.0 cell equivalents, sum = 1000.0!
            assert abs(b0["covered_cell_equivalents"] - 100.0) < 1e-11
            assert abs(b0["fractional_sum"] - 1000.0) < 1e-10
            assert abs(b0["coverage_weighted_mean"] - 10.0) < 1e-13

        # South-up grid (dy = +5.0 > 0)
        gt_south = Affine(5.0, 0.0, 0.0, 0.0, 5.0, 0.0)
        south_arr = (np.arange(64 * 64, dtype=np.float32).reshape(64, 64) + 1.0)
        south_tif = tmp_path / "south_up.tif"
        _write_geotiff(south_tif, south_arr, gt_south, crs="EPSG:3857")
        with pytest.raises(EngineError):
            sk.infuse(south_tif)
        with sk.infuse({"location": str(south_tif), "allow_rotated": True}) as s_south:
            # Box [5, 10] x [15, 25] -> cols 1..2 (1 col), rows 3..5 (2 rows): (3,1) and (4,1)
            expected = float(south_arr[3, 1] + south_arr[4, 1])
            r_south = s_south.carve(_rect_poly(5.0, 15.0, 10.0, 25.0), metrics=["sum", "support"])
            assert abs(r_south["bands"][0]["covered_cell_equivalents"] - 2.0) < 1e-12
            assert abs(r_south["bands"][0]["fractional_sum"] - expected) < 1e-12


def test_native_zarr_v2_and_v3_parity_with_geotiff(tmp_path: Path):
    arr = (np.arange(2 * 96 * 96, dtype=np.float32).reshape(2, 96, 96) * 0.25) - 50.0
    arr[0, 0:10, 0:10] = -999.0
    transform = Affine(2.0, 0.0, 100.0, 0.0, -2.0, 500.0)
    tif_path = tmp_path / "base.tif"
    _write_geotiff(tif_path, arr, transform, crs="EPSG:3857", nodata=-999.0)

    # Write a Zarr v2 directory with zlib compressor + consolidated .zmetadata
    z2_dir = tmp_path / "sample_v2.zarr"
    z2_dir.mkdir()
    zarray = {
        "zarr_format": 2,
        "shape": [2, 96, 96],
        "chunks": [1, 64, 64],
        "dtype": "<f4",
        "compressor": {"id": "zlib", "level": 1},
        "fill_value": -999.0,
        "order": "C",
        "filters": None,
        "dimension_separator": ".",
    }
    zattrs = {
        "crs": "EPSG:3857",
        "GeoTransform": [100.0, 2.0, 0.0, 500.0, 0.0, -2.0],
        "_ARRAY_DIMENSIONS": ["band", "y", "x"],
        "_FillValue": -999.0,
    }
    (z2_dir / ".zarray").write_text(json.dumps(zarray))
    (z2_dir / ".zattrs").write_text(json.dumps(zattrs))
    (z2_dir / ".zmetadata").write_text(
        json.dumps({"zarr_consolidated_format": 1, "metadata": {".zarray": zarray, ".zattrs": zattrs}})
    )
    for b in range(2):
        for cy in range(2):
            for cx in range(2):
                chunk = np.full((1, 64, 64), -999.0, dtype="<f4")
                y0, y1 = cy * 64, min((cy + 1) * 64, 96)
                x0, x1 = cx * 64, min((cx + 1) * 64, 96)
                chunk[0, : y1 - y0, : x1 - x0] = arr[b, y0:y1, x0:x1]
                (z2_dir / f"{b}.{cy}.{cx}").write_bytes(zlib.compress(chunk.tobytes(), level=1))

    # Write a Zarr v3 directory with gzip codec
    import gzip

    z3_dir = tmp_path / "sample_v3.zarr"
    z3_dir.mkdir()
    z3_meta = {
        "zarr_format": 3,
        "node_type": "array",
        "shape": [2, 96, 96],
        "data_type": "float32",
        "chunk_grid": {"name": "regular", "configuration": {"chunk_shape": [1, 64, 64]}},
        "chunk_key_encoding": {"name": "default", "configuration": {"separator": "/"}},
        "fill_value": -999.0,
        "codecs": [
            {"name": "bytes", "configuration": {"endian": "little"}},
            {"name": "gzip", "configuration": {"level": 1}},
        ],
        "attributes": {
            "crs": "EPSG:3857",
            "transform": [2.0, 0.0, 100.0, 0.0, -2.0, 500.0],
            "_FillValue": -999.0,
        },
    }
    (z3_dir / "zarr.json").write_text(json.dumps(z3_meta))
    for b in range(2):
        for cy in range(2):
            for cx in range(2):
                chunk = np.full((1, 64, 64), -999.0, dtype="<f4")
                y0, y1 = cy * 64, min((cy + 1) * 64, 96)
                x0, x1 = cx * 64, min((cx + 1) * 64, 96)
                chunk[0, : y1 - y0, : x1 - x0] = arr[b, y0:y1, x0:x1]
                cpath = z3_dir / "c" / str(b) / str(cy) / str(cx)
                cpath.parent.mkdir(parents=True, exist_ok=True)
                cpath.write_bytes(gzip.compress(chunk.tobytes(), compresslevel=1))

    zone = _rect_poly(105.5, 325.25, 285.75, 492.5)
    metrics = ["sum", "support", "mean", "min", "max", "count", "variance", "stddev", "median"]
    with Skarve() as sk:
        with sk.infuse(tif_path) as s_tif, sk.infuse(z2_dir) as s_z2, sk.infuse(
            {"location": str(z3_dir), "format": "zarr"}
        ) as s_z3:
            r_tif = s_tif.carve(zone, metrics=metrics)
            r_z2 = s_z2.carve(zone, metrics=metrics)
            r_z3 = s_z3.carve(zone, metrics=metrics)
            for b in range(2):
                for k in ("fractional_sum", "covered_cell_equivalents", "coverage_weighted_mean", "min", "max", "valid_cell_count", "variance", "stddev", "median"):
                    assert r_z2["bands"][b][k] == r_tif["bands"][b][k]
                    assert r_z3["bands"][b][k] == r_tif["bands"][b][k]


def test_virtual_mosaic_and_distributed_partial_mapreduce_bit_exact(tmp_path: Path):
    rng = np.random.default_rng(991122)
    # Band 0: integer-like categories 1..8, Band 1: continuous float32, Band 2: positive weights
    b0 = rng.integers(1, 9, size=(256, 256)).astype(np.float32)
    b1 = rng.uniform(-20.0, 150.0, size=(256, 256)).astype(np.float32)
    b2 = rng.uniform(0.5, 5.0, size=(256, 256)).astype(np.float32)
    full = np.stack([b0, b1, b2], axis=0)
    full[:, 120:135, 120:135] = -9999.0

    gt_full = Affine(5.0, 0.0, 1000.0, 0.0, -5.0, 5000.0)
    full_tif = tmp_path / "unified.tif"
    _write_geotiff(full_tif, full, gt_full, crs="EPSG:3857", nodata=-9999.0)

    quad_paths = []
    for qy in range(2):
        for qx in range(2):
            sub = full[:, qy * 128 : (qy + 1) * 128, qx * 128 : (qx + 1) * 128]
            sub_gt = Affine(5.0, 0.0, 1000.0 + qx * 128 * 5.0, 0.0, -5.0, 5000.0 - qy * 128 * 5.0)
            qp = tmp_path / f"quad_{qy}_{qx}.tif"
            _write_geotiff(qp, sub, sub_gt, crs="EPSG:3857", nodata=-9999.0)
            quad_paths.append(str(qp))

    zone = _rect_poly(1042.3, 3815.7, 2211.9, 4933.1)
    all_stats = [
        "sum",
        "support",
        "mean",
        "min",
        "max",
        "count",
        "variance",
        "stddev",
        "histogram",
        "median",
        "quantiles",
        "weighted_sum",
        "weight_sum",
        "weighted_mean",
        "weighted_variance",
        "weighted_stddev",
        "weighted_median",
        "weighted_quantiles",
    ]
    edges = [-50.0, 0.0, 25.0, 50.0, 100.0, 200.0]
    q_probs = [0.1, 0.5, 0.9]

    with Skarve() as sk:
        with sk.infuse(full_tif) as s_full, sk.infuse(
            {"format": "mosaic", "locations": quad_paths}
        ) as s_mosaic:
            ref = s_full.carve(
                zone,
                bands=[0, 1],
                weight_band=2,
                metrics=all_stats,
                histogram_edges=edges,
                quantiles=q_probs,
            )
            mos = s_mosaic.carve(
                zone,
                bands=[0, 1],
                weight_band=2,
                metrics=all_stats,
                histogram_edges=edges,
                quantiles=q_probs,
            )
            assert mos["bands"] == ref["bands"]

            # Distributed Map-Reduce over 4 disjoint shard windows on unified source
            windows = [
                [0, 0, 128, 128],
                [128, 0, 128, 128],
                [0, 128, 128, 128],
                [128, 128, 128, 128],
            ]
            partials_win = [
                s_full.carve_partial(
                    zone,
                    bands=[0, 1],
                    weight_band=2,
                    metrics=all_stats,
                    histogram_edges=edges,
                    quantiles=q_probs,
                    shard_window=w,
                )
                for w in windows
            ]
            def _assert_partial_matches_ref(merged_res: dict, ref_res: dict) -> None:
                for b in range(len(ref_res["bands"])):
                    mb = merged_res["bands"][b]
                    rb = ref_res["bands"][b]
                    for exact_k in (
                        "fractional_sum",
                        "covered_cell_equivalents",
                        "coverage_weighted_mean",
                        "min",
                        "max",
                        "valid_cell_count",
                        "histogram",
                        "median",
                        "quantiles",
                        "weighted_sum",
                        "weight_sum",
                        "weighted_mean",
                        "weighted_median",
                        "weighted_quantiles",
                    ):
                        assert mb[exact_k] == rb[exact_k], f"band {b} {exact_k}: {mb[exact_k]} != {rb[exact_k]}"
                    for mom_k in ("variance", "stddev", "weighted_variance", "weighted_stddev"):
                        assert abs(mb[mom_k] - rb[mom_k]) <= 1e-13 * max(abs(rb[mom_k]), 1.0)

            # Merge in reversed / permuted worker arrival orders -> 0.00e+00 arrival-order bit-exact!
            merged_rev = sk.merge_partials([partials_win[3], partials_win[1], partials_win[2], partials_win[0]])
            merged_fwd = sk.merge_partials(partials_win)
            assert merged_rev["bands"] == merged_fwd["bands"]
            _assert_partial_matches_ref(merged_rev, ref)

            # Also verify categorical / majority / variety exact rational mass across mosaic & distributed partials on discrete band 0!
            cat_domain = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
            cat_metrics = ["categories", "majority", "variety"]
            ref_cat = s_full.carve(zone, bands=[0], metrics=cat_metrics, category_values=cat_domain)
            mos_cat = s_mosaic.carve(zone, bands=[0], metrics=cat_metrics, category_values=cat_domain)
            assert mos_cat["bands"] == ref_cat["bands"]
            cat_partials = [
                s_full.carve_partial(zone, bands=[0], metrics=cat_metrics, category_values=cat_domain, shard_window=w)
                for w in windows
            ]
            merged_cat = sk.merge_partials([cat_partials[2], cat_partials[0], cat_partials[3], cat_partials[1]])
            assert merged_cat["bands"] == ref_cat["bands"]

        # Distributed Map-Reduce across separate physical shard files (zero shared filesystem!)
        partials_files = [
            sk.carve_partial(
                zone,
                spec=qp,
                crs="EPSG:3857",
                bands=[0, 1],
                weight_band=2,
                metrics=all_stats,
                histogram_edges=edges,
                quantiles=q_probs,
            )
            for qp in quad_paths
        ]
        merged_files = sk.merge_partials([partials_files[2], partials_files[0], partials_files[3], partials_files[1]])
        assert merged_files["bands"] == merged_rev["bands"]
        _assert_partial_matches_ref(merged_files, ref)

        # A wrong checksum must fail closed
        tampered = json.loads(json.dumps(partials_files[0]))
        tampered["blake3_checksum"] = "0" * 64
        with pytest.raises(EngineError, match="integrity checksum"):
            sk.merge_partials([tampered, partials_files[1]])

        # Overlapping shard windows must fail closed
        with pytest.raises(EngineError, match="overlapping"):
            sk.merge_partials([partials_files[0], partials_files[0]])


@pytest.mark.parametrize("metrics", [["sum", "count", "mean"], ["sum", "count", "median"]])
def test_skv_uses_a_summary_when_the_exact_scan_covers_the_entire_leaf(tmp_path, metrics):
    # 25 constant tiles. The last row and column of tiles are one pixel wide.
    n = 257
    r, c = np.indices((n, n))
    data = (5 * (r // 64) + c // 64).astype("i2")
    mask = ((r + c) % 7 != 0).astype("u1")
    transform = (0., 1., 0., float(n), 0., -1.)
    path = tmp_path / "aligned.skv"
    whole = _rect_poly(0, 0, n, n)
    fractional = _rect_poly(0.125, 0, n, n)
    hole = _rect_poly(0, 0, n, n)
    hole["coordinates"].append(_rect_poly(9.25, 210, 10.5, 211)["coordinates"][0][::-1])
    with Skarve() as engine, engine.infuse_array(data, transform, "EPSG:3857", mask=mask) as original:
        original.compile(path, chunk_edge=64)
        with engine.infuse(path) as stored:
            for zone, reads in [(whole, 0), (fractional, 5), (hole, 1)]:
                result = stored.carve(zone, metrics=metrics)
                assert result["bands"] == original.carve(zone, metrics=metrics)["bands"]
                assert result["streaming"]["tiles_read"] == reads
                assert result["work"]["summary_tiles"] == 25 - reads


def test_unbounded_2_5m_exact_quantiles_and_skv_order_stat_pruning(tmp_path: Path):
    # 1600 x 1600 = 2,560,000 pixels (> old 2,097,152 sample cap!)
    h, w = 1600, 1600
    vals = ((np.arange(h * w, dtype=np.uint32) * np.uint32(2654435761)) % np.uint32(1_000_003)).astype(
        np.float32
    ).reshape(h, w) * np.float32(0.125)
    gt = Affine(1.0, 0.0, 0.0, 0.0, -1.0, float(h))
    zone = _rect_poly(0.0, 0.0, float(w), float(h))

    sorted_ref = np.sort(vals.ravel())
    n = sorted_ref.size
    probs = [0.1, 0.5, 0.9]
    expected_q = [float(sorted_ref[min(max(math.ceil(p * n) - 1, 0), n - 1)]) for p in probs]

    with Skarve() as sk:
        with sk.infuse_array(vals, gt, "EPSG:3857") as src:
            # Explicit quantile_max_samples=100_000 must still fail closed
            with pytest.raises(EngineError, match="quantile sample budget exceeded"):
                src.carve(zone, metrics=["median", "quantiles"], quantiles=probs, quantile_max_samples=100_000)

            # Default quantile_max_samples=None uses 2-pass spatial-interval + 16-bit radix exact selection!
            res = src.carve(zone, metrics=["sum", "median", "quantiles"], quantiles=probs)
            b0 = res["bands"][0]
            assert b0["valid_cell_count"] == n
            assert b0["median"] == expected_q[1]
            assert b0["quantiles"]["values"] == expected_q

        # Verify SKV spatial-interval order-statistic summary pruning avoids interior tiles on spatial terrain
        yy, xx = np.meshgrid(np.arange(512, dtype=np.float32), np.arange(512, dtype=np.float32), indexing="ij")
        small = (yy * 100.0 + xx * 0.5 + (vals[:512, :512] % 40.0)).astype(np.float32)
        small_tif = tmp_path / "prune_src.tif"
        small_skv = tmp_path / "prune_src.skv"
        _write_geotiff(small_tif, small, Affine(1.0, 0.0, 0.0, 0.0, -1.0, 512.0), crs="EPSG:3857")
        with sk.infuse(small_tif) as s_in:
            s_in.compile(small_skv, chunk_edge=64)

        sub_zone = _rect_poly(8.25, 8.25, 503.75, 503.75)
        with sk.infuse(small_skv) as s_pruned, sk.infuse(
            {"location": str(small_skv), "use_summaries": False}
        ) as s_raw:
            r_pruned = s_pruned.carve(sub_zone, metrics=["sum", "mean", "min", "max", "median", "quantiles"], quantiles=probs)
            r_raw = s_raw.carve(sub_zone, metrics=["sum", "mean", "min", "max", "median", "quantiles"], quantiles=probs)
            assert r_pruned["bands"] == r_raw["bands"]
            assert r_pruned["work"]["eligible_raw_interior_tiles_avoided"] >= 15


def test_arrow_c_data_interface_and_5000_zones_batch(tmp_path: Path):
    arr = (np.arange(128 * 128, dtype=np.float32).reshape(128, 128) * 0.5) + 1.0
    gt = Affine(1.0, 0.0, 0.0, 0.0, -1.0, 128.0)

    # 5,000 zones (> old 4,096 ceiling!)
    zones = []
    for i in range(5000):
        x0 = float(i % 100)
        y0 = float((i // 100) * 2)
        zones.append({"id": f"z_{i}", "version": "1", "geometry": _rect_poly(x0, y0, x0 + 2.0, y0 + 2.0)})

    with Skarve() as sk:
        with sk.infuse_array(arr, gt, "EPSG:3857", id="mem0"):
            job = {
                "zones": zones,
                "slices": [{"id": "s0", "source": "mem0"}],
                "crs": "EPSG:3857",
                "metrics": ["sum", "support", "mean", "min", "max"],
            }
            capsule = sk.cleave_arrow(job, as_capsule=True)
            assert isinstance(capsule, ArrowCResult)
            assert capsule.rows == 5000
            capsule.close()

            cols = sk.cleave_columns(job)
            assert cols["rows"] == 5000
            assert len(cols["columns"]["fractional_sum"]) == 5000
            assert cols["columns"]["zone_id"][0] == "z_0"
            assert cols["columns"]["zone_id"][-1] == "z_4999"
            assert all(v == 4.0 for v in cols["columns"]["covered_cell_equivalents"])

            # Verify cleave_arrow / cleave_dataframe (via pyarrow or pandas fallback)
            arrow_or_cap = sk.cleave_arrow(job)
            if isinstance(arrow_or_cap, ArrowCResult):
                arrow_or_cap.close()
            else:
                assert arrow_or_cap.num_rows == 5000
                assert arrow_or_cap.column("fractional_sum").to_pylist()[:10] == cols["columns"]["fractional_sum"][:10]
