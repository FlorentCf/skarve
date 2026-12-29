"""Tests for reusable compiled polygon stencils (prepare_zones / ZonalPlan / load_zones_plan)
and the 4-ULP positive-support boundary contract across Direct, SKV, and ZonalPlan."""
import math
import struct
from pathlib import Path

import numpy as np
import pytest

import skarve


def _write_uncompressed_geotiff(path: Path, arr: np.ndarray, transform, epsg: int, nodata=None):
    """Minimal pure-Python GeoTIFF writer (zero GDAL dependency, portable across all OSes)."""
    if arr.ndim == 2:
        bands = [arr]
    else:
        bands = [arr[i] for i in range(arr.shape[0])]
    h, w = bands[0].shape
    nb = len(bands)
    dt = bands[0].dtype
    if dt == np.float32:
        bps, sf = 32, 3
    elif dt == np.int16:
        bps, sf = 16, 2
    else:
        raise ValueError(dt)
    interleaved = np.stack(bands, axis=-1).astype(dt.newbyteorder("<"), copy=False)
    pixel_bytes = interleaved.tobytes()

    scale_x = abs(float(transform[1]))
    scale_y = abs(float(transform[5]))
    tie = struct.pack("<6d", 0.0, 0.0, 0.0, float(transform[0]), float(transform[3]), 0.0)
    scale = struct.pack("<3d", scale_x, scale_y, 0.0)
    model_type = 2 if epsg == 4326 else 1
    crs_key = 2048 if epsg == 4326 else 3072
    geokeys = struct.pack("<16H", 1, 1, 0, 3, 1024, 0, 1, model_type, 1025, 0, 1, 1, crs_key, 0, 1, epsg)
    bps_blob = struct.pack(f"<{nb}H", *([bps] * nb))
    sf_blob = struct.pack(f"<{nb}H", *([sf] * nb))

    cursor = 8 + len(pixel_bytes)
    extras = []

    def alloc(blob: bytes) -> int:
        nonlocal cursor
        if cursor & 1:
            cursor += 1
        off = cursor
        extras.append((off, blob))
        cursor += len(blob)
        return off

    scale_off = alloc(scale)
    tie_off = alloc(tie)
    gk_off = alloc(geokeys)
    bps_val = alloc(bps_blob) if nb > 2 else int.from_bytes(bps_blob.ljust(4, b"\0"), "little")
    sf_val = alloc(sf_blob) if nb > 2 else int.from_bytes(sf_blob.ljust(4, b"\0"), "little")
    entries = [
        (256, 4, 1, w),
        (257, 4, 1, h),
        (258, 3, nb, bps_val),
        (259, 3, 1, 1),
        (262, 3, 1, 1),
        (273, 4, 1, 8),
        (277, 3, 1, nb),
        (278, 4, 1, h),
        (279, 4, 1, len(pixel_bytes)),
        (284, 3, 1, 1),
        (339, 3, nb, sf_val),
        (33550, 12, 3, scale_off),
        (33922, 12, 6, tie_off),
        (34735, 3, 16, gk_off),
    ]
    if nodata is not None:
        nd_bytes = f"{nodata}\0".encode("ascii")
        nd_val = alloc(nd_bytes) if len(nd_bytes) > 4 else int.from_bytes(nd_bytes.ljust(4, b"\0"), "little")
        entries.append((42113, 2, len(nd_bytes), nd_val))
    entries.sort(key=lambda e: e[0])

    if cursor & 1:
        cursor += 1
    ifd_off = cursor
    out = bytearray(ifd_off + 2 + len(entries) * 12 + 4)
    out[0:8] = struct.pack("<2sHI", b"II", 42, ifd_off)
    out[8 : 8 + len(pixel_bytes)] = pixel_bytes
    for off, blob in extras:
        out[off : off + len(blob)] = blob
    struct.pack_into("<H", out, ifd_off, len(entries))
    pos = ifd_off + 2
    for tag, typ, cnt, val in entries:
        struct.pack_into("<HHII", out, pos, tag, typ, cnt, val)
        pos += 12
    struct.pack_into("<I", out, pos, 0)
    path.write_bytes(out)


def _assert_numpy_bit_exact(a: dict, b: dict):
    assert list(a.keys()) == list(b.keys())
    for k in a:
        x = np.asarray(a[k])
        y = np.asarray(b[k])
        assert x.shape == y.shape, k
        if np.issubdtype(x.dtype, np.floating):
            assert np.array_equal(np.isnan(x), np.isnan(y)), f"nan mismatch on {k}"
            m = ~np.isnan(x)
            assert np.array_equal(x[m].view(np.uint64), y[m].view(np.uint64)), f"bit mismatch on {k}"
        else:
            assert np.array_equal(x, y), f"mismatch on {k}"


def test_prepare_zones_parity_skv_changing_layers_and_disk_roundtrip(tmp_path):
    tr = (1000.0, 1.0, 0.0, 2032.0, 0.0, -1.0)
    crs = "EPSG:3857"
    rng = np.random.default_rng(42)
    layer1 = rng.integers(0, 30, size=(32, 32)).astype(np.float32)
    layer2 = rng.uniform(-50.0, 100.0, size=(32, 32)).astype(np.float32)
    layer2[::3, ::4] = -9999.0
    weights_arr = rng.uniform(0.5, 5.0, size=(32, 32)).astype(np.float32)
    all_nd = np.full((32, 32), -9999.0, dtype=np.float32)

    tif1 = tmp_path / "layer1.tif"
    tif2 = tmp_path / "layer2.tif"
    wtif = tmp_path / "weights.tif"
    skv1 = tmp_path / "layer1.skv"
    _write_uncompressed_geotiff(tif1, layer1, tr, 3857, nodata=-9999)
    _write_uncompressed_geotiff(tif2, layer2, tr, 3857, nodata=-9999)
    _write_uncompressed_geotiff(wtif, weights_arr, tr, 3857, nodata=-9999)
    with skarve.Skarve() as eng:
        with eng.infuse(str(tif1)) as src:
            src.compile(str(skv1))

    features = {
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": {"zone_id": "rect"},
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[[1002.2, 2002.3], [1022.7, 2002.3], [1022.7, 2021.8], [1002.2, 2021.8], [1002.2, 2002.3]]],
                },
            },
            {
                "type": "Feature",
                "properties": {"zone_id": "holed"},
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [
                        [[1004.0, 2004.0], [1028.0, 2004.0], [1028.0, 2028.0], [1004.0, 2028.0], [1004.0, 2004.0]],
                        [[1010.0, 2010.0], [1010.0, 2018.0], [1018.0, 2018.0], [1018.0, 2010.0], [1010.0, 2010.0]],
                    ],
                },
            },
            {
                "type": "Feature",
                "properties": {"zone_id": "diamond"},
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[[1006.0, 2008.0], [1008.0, 2003.0], [1010.0, 2008.0], [1008.0, 2013.0], [1006.0, 2008.0]]],
                },
            },
            {
                "type": "Feature",
                "properties": {"zone_id": "empty"},
                "geometry": None,
            },
        ],
    }

    stats = ["count", "sum", "mean", "min", "max", "std", "median", "p25", "p75", "majority", "weighted_mean"]
    with skarve.prepare_zones(features, tif1, crs=crs, include=["zone_id"]) as plan:
        assert plan.rows == 4
        assert plan.touching == 3
        assert plan.retained_bytes > 0
        assert plan.build_ms >= 0.0

        # Parity across GeoTIFF, SKV, NumPy array, all-NoData array, multi-raster dict, and threads 1 vs 2
        for target, extra in [
            (tif1, {"weights": wtif}),
            (skv1, {"weights": wtif}),
            (tif2, {"weights": wtif, "nodata": [0.0]}),
            (all_nd, {"transform": tr, "raster_crs": crs, "nodata": -9999.0, "weights": "area"}),
        ]:
            ref = skarve.zonal_stats(
                features, target, stats, crs=crs, include=["zone_id"], output="numpy", threads=1, **extra
            )
            for th in (1, 2):
                got = plan.zonal_stats(target, stats, output="numpy", threads=th, **extra)
                _assert_numpy_bit_exact(got, ref)

        # Multi-raster dict
        ref_multi = skarve.zonal_stats(
            features, {"a": tif1, "b": tif2}, ["count", "sum", "mean"], crs=crs, include=["zone_id"], output="numpy"
        )
        got_multi = plan.zonal_stats({"a": tif1, "b": tif2}, ["count", "sum", "mean"], output="numpy")
        _assert_numpy_bit_exact(got_multi, ref_multi)

        # Save, reload, and verify corruption fails closed
        plan_path = tmp_path / "zones.skzp"
        saved = plan.save(plan_path)
        assert saved["bytes"] > 40
        assert len(saved["blake3"]) == 64

        with skarve.load_zones_plan(plan_path) as reloaded:
            assert reloaded.included_columns == ("zone_id",)
            got_disk = reloaded.zonal_stats(tif2, ["count", "sum", "mean", "median"], output="numpy")
            ref_disk = skarve.zonal_stats(
                features, tif2, ["count", "sum", "mean", "median"], crs=crs, include=["zone_id"], output="numpy"
            )
            _assert_numpy_bit_exact(got_disk, ref_disk)

        bad_path = tmp_path / "corrupt.skzp"
        blob = bytearray(plan_path.read_bytes())
        blob[-1] ^= 0xFF
        bad_path.write_bytes(blob)
        with pytest.raises(skarve.EngineError, match="checksum mismatch"):
            skarve.load_zones_plan(bad_path)

    # Closed plan must refuse further queries
    with pytest.raises(skarve.EngineError, match="closed"):
        plan.zonal_stats(tif1, ["sum"], output="numpy")


def test_prepare_zones_rejects_incompatible_grids(tmp_path):
    tr = (0.0, 1.0, 0.0, 16.0, 0.0, -1.0)
    arr = np.ones((16, 16), dtype=np.float32)
    zones = [{"type": "Polygon", "coordinates": [[[2.0, 2.0], [10.0, 2.0], [10.0, 10.0], [2.0, 10.0], [2.0, 2.0]]]}]

    with skarve.prepare_zones(zones, arr, transform=tr, raster_crs="EPSG:3857", crs="EPSG:3857") as plan:
        # Half-pixel shift rejected
        with pytest.raises((skarve.RequestError, skarve.EngineError), match="match prepared zones"):
            plan.zonal_stats(arr, ["sum"], transform=(0.5, 1.0, 0.0, 16.0, 0.0, -1.0), raster_crs="EPSG:3857", output="numpy")
        # Dimension mismatch rejected
        with pytest.raises((skarve.RequestError, skarve.EngineError), match="match prepared zones"):
            plan.zonal_stats(np.ones((15, 16), dtype=np.float32), ["sum"], transform=tr, raster_crs="EPSG:3857", output="numpy")
        # CRS mismatch rejected
        with pytest.raises((skarve.RequestError, skarve.EngineError), match="match prepared zones"):
            plan.zonal_stats(arr, ["sum"], transform=tr, raster_crs="EPSG:4326", output="numpy")


def test_four_ulp_positive_support_direct_skv_and_plan(tmp_path):
    """PR #20 #8158430691: at x = 4,000,000 m (1 ULP = 2^-31 m), k <= 4 ULPs snap to pixel
    boundary while k >= 5 ULPs (including k=5 and k=22) preserve exact positive coverage across
    Direct GeoTIFF, SKV, and ZonalPlan."""
    tr = (4_000_000.0, 1.0, 0.0, 4_000_016.0, 0.0, -1.0)
    data = np.full((16, 16), -32768, dtype=np.int16)
    data[10, 6] = 8192
    tif = tmp_path / "probe.tif"
    skv = tmp_path / "probe.skv"
    _write_uncompressed_geotiff(tif, data, tr, 3857, nodata=-32768)
    with skarve.Skarve() as eng:
        with eng.infuse(str(tif)) as src:
            src.compile(str(skv))

    ulp = math.ldexp(1.0, -31)
    steps = [0, 4, 5, 22, 23]
    zones = [
        {
            "type": "Polygon",
            "coordinates": [[
                [4_000_004.0, 4_000_005.0],
                [4_000_006.0 + k * ulp, 4_000_005.0],
                [4_000_006.0 + k * ulp, 4_000_005.5],
                [4_000_004.0, 4_000_005.5],
                [4_000_004.0, 4_000_005.0],
            ]],
        }
        for k in steps
    ]
    stats = ["count", "min", "max", "mean", "median"]
    res_dir = skarve.zonal_stats(zones, tif, stats, crs="EPSG:3857", output="numpy")
    res_skv = skarve.zonal_stats(zones, skv, stats, crs="EPSG:3857", output="numpy")
    with skarve.prepare_zones(zones, tif, crs="EPSG:3857") as plan:
        res_plan_dir = plan.zonal_stats(tif, stats, output="numpy")
        res_plan_skv = plan.zonal_stats(skv, stats, output="numpy")

    _assert_numpy_bit_exact(res_dir, res_skv)
    _assert_numpy_bit_exact(res_dir, res_plan_dir)
    _assert_numpy_bit_exact(res_dir, res_plan_skv)

    for idx, k in enumerate(steps):
        if k <= 4:
            assert res_dir["count"][idx] == 0.0
            assert np.isnan(res_dir["max"][idx])
            assert np.isnan(res_dir["median"][idx])
        else:
            assert res_dir["count"][idx] == pytest.approx(k * ulp * 0.5, rel=1e-12)
            assert res_dir["min"][idx] == 8192.0
            assert res_dir["max"][idx] == 8192.0
            assert res_dir["mean"][idx] == 8192.0
            assert res_dir["median"][idx] == 8192.0


def test_zonal_plan_direct_dispatch_tight_non_native_and_edge_geometries(tmp_path):
    """Covers Astra PR #20 #8158553125 acceptance cases: direct zonal_stats(plan, ...),
    tight non-native tile reads (including extrema coords, area, weights), rotated rejection,
    multipart, overlapping, subpixel, zero-area contact, and exact diamond 4-quadrant tie."""
    tr = (0.0, 1.0, 0.0, 16.0, 0.0, -1.0)
    crs = "EPSG:3857"
    # 4-quadrant values around diamond center (8, 8) to test exact 4-quadrant tie symmetry
    arr = np.zeros((16, 16), dtype=np.float32)
    for r in range(16):
        for c in range(16):
            arr[r, c] = (10.0 if c < 8 else 20.0) + (0.0 if r < 8 else 20.0)
    tif = tmp_path / "sym.tif"
    skv = tmp_path / "sym.skv"
    _write_uncompressed_geotiff(tif, arr, tr, 3857)
    with skarve.Skarve() as eng:
        with eng.infuse(str(tif)) as src:
            rec = src.compile(str(skv), chunk_edge=64)
            assert rec["predictor"] == "byte_delta_v1"

    zones = [
        # Exact 4-quadrant symmetric diamond (PR #20 #8114769802)
        {"type": "Polygon", "coordinates": [[[6.0, 8.0], [8.0, 3.0], [10.0, 8.0], [8.0, 13.0], [6.0, 8.0]]]},
        # Multipart overlapping with diamond
        {
            "type": "MultiPolygon",
            "coordinates": [
                [[[1.25, 1.25], [4.75, 1.25], [4.75, 4.75], [1.25, 4.75], [1.25, 1.25]]],
                [[[7.0, 7.0], [9.5, 7.0], [9.5, 9.5], [7.0, 9.5], [7.0, 7.0]]],
            ],
        },
        # Subpixel sliver inside cell (row=12, col=11)
        {"type": "Polygon", "coordinates": [[[11.1, 3.1], [11.100001, 3.1], [11.100001, 3.6], [11.1, 3.6], [11.1, 3.1]]]},
        # Zero-area boundary contact along x=8.0
        {"type": "Polygon", "coordinates": [[[5.0, 10.0], [8.0, 10.0], [8.0, 12.0], [5.0, 12.0], [5.0, 10.0]]]},
    ]
    stats = ["count", "sum", "mean", "min", "max", "min_center_x", "min_center_y", "max_center_x", "max_center_y", "p25", "median", "p75", "majority", "area", "weighted_mean"]
    ref = skarve.zonal_stats(zones, tif, stats, crs=crs, weights="area", output="numpy", threads=1)

    # Use explicit tile_size=[8, 8] to force non-native tight sub-window reads on tif, skv, and NumPy!
    with skarve.prepare_zones(zones, tif, crs=crs, tile_size=(8, 8)) as plan:
        # Passing ZonalPlan directly to skarve.zonal_stats(...)
        for target, extra in [
            (tif, {"weights": "area"}),
            (skv, {"weights": "area"}),
            (arr, {"transform": tr, "raster_crs": crs, "weights": "area"}),
        ]:
            for th in (1, 2):
                got = skarve.zonal_stats(plan, target, stats, output="numpy", threads=th, **extra)
                _assert_numpy_bit_exact(got, ref)
                # Verify exact 4-quadrant inverted-CDF tie on diamond: p25=10, median=20, p75=30, majority=10
                assert got["p25"][0] == 10.0
                assert got["median"][0] == 20.0
                assert got["p75"][0] == 30.0
                assert got["majority"][0] == 10.0

        # Passing build-time options with ZonalPlan must fail closed
        with pytest.raises(ValueError, match="prepare_zones"):
            skarve.zonal_stats(plan, tif, ["sum"], reproject=True, output="numpy")

        # Rotated grid must be rejected
        with pytest.raises((skarve.RequestError, skarve.EngineError)):
            skarve.zonal_stats(plan, arr, ["sum"], transform=(0.0, 1.0, 0.1, 16.0, 0.1, -1.0), raster_crs=crs, output="numpy")

        # Nonfinite pixels (NaN, ±Inf) and all-NaN layers count as missing in zonal_stats (docs/zonal-stats.md)
        # and must recompute valid denominators bit-identically to fresh zonal_stats (zero stale validity).
        for bad_val in (np.nan, np.inf, -np.inf):
            bad_arr = arr.copy()
            bad_arr[8, 8] = bad_val
            ref_bad = skarve.zonal_stats(zones, bad_arr, ["count", "sum", "mean", "median"], transform=tr, raster_crs=crs, crs=crs, output="numpy")
            got_bad = skarve.zonal_stats(plan, bad_arr, ["count", "sum", "mean", "median"], transform=tr, raster_crs=crs, output="numpy")
            _assert_numpy_bit_exact(got_bad, ref_bad)
            assert got_bad["count"][0] == pytest.approx(ref["count"][0] - 1.0, rel=1e-12)
        all_nan = np.full_like(arr, np.nan)
        ref_all_nan = skarve.zonal_stats(zones, all_nan, ["count", "sum", "mean", "median"], transform=tr, raster_crs=crs, crs=crs, output="numpy")
        got_all_nan = skarve.zonal_stats(plan, all_nan, ["count", "sum", "mean", "median"], transform=tr, raster_crs=crs, output="numpy")
        _assert_numpy_bit_exact(got_all_nan, ref_all_nan)
        assert np.all(got_all_nan["count"] == 0.0)
        assert np.all(np.isnan(got_all_nan["mean"]))

    # Reordered features preserve exact feature IDs and per-zone values bit-for-bit
    fc = {
        "type": "FeatureCollection",
        "features": [
            {"type": "Feature", "properties": {"fid": f"z{i}"}, "geometry": g}
            for i, g in enumerate(zones)
        ],
    }
    fc_rev = {"type": "FeatureCollection", "features": list(reversed(fc["features"]))}
    with skarve.prepare_zones(fc_rev, tif, crs=crs, include=["fid"]) as rev_plan:
        got_rev = skarve.zonal_stats(rev_plan, tif, ["count", "sum", "median"], output="numpy")
        ref_rev = skarve.zonal_stats(fc_rev, tif, ["count", "sum", "median"], crs=crs, include=["fid"], output="numpy")
        _assert_numpy_bit_exact(got_rev, ref_rev)
        assert list(got_rev["fid"]) == ["z3", "z2", "z1", "z0"]


def test_skzp_persists_ordered_feature_identity_columns_and_enforces_max_bytes(tmp_path):
    """Blocker B regression (Astra v06 GATES.md): native SKZP disk plans must persist ordered
    feature identity and included columns (changing file bytes & checksum when IDs are swapped),
    round-trip rich attribute types, and enforce per-call max_bytes on prepare_zones and
    load_zones_plan without leaking session state."""
    import copy
    import datetime
    import hashlib

    crs = "EPSG:3857"
    tr = (1000.0, 1.0, 0.0, 2032.0, 0.0, -1.0)
    arr = np.arange(1024, dtype=np.int16).reshape(32, 32)
    tif = tmp_path / "template.tif"
    _write_uncompressed_geotiff(tif, arr, tr, 3857)

    base_fc = {
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": {
                    "zone_id": "outer",
                    "rank": 1,
                    "flag": True,
                    "day": datetime.date(2026, 1, 2),
                },
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[[1002.0, 2002.0], [1024.0, 2002.0], [1024.0, 2024.0], [1002.0, 2024.0], [1002.0, 2002.0]]],
                },
            },
            {
                "type": "Feature",
                "properties": {
                    "zone_id": "hole",
                    "rank": 2,
                    "flag": False,
                    "day": None,
                },
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [
                        [[1004.0, 2004.0], [1028.0, 2004.0], [1028.0, 2028.0], [1004.0, 2028.0], [1004.0, 2004.0]],
                        [[1010.0, 2010.0], [1010.0, 2018.0], [1018.0, 2018.0], [1018.0, 2010.0], [1010.0, 2010.0]],
                    ],
                },
            },
            {
                "type": "Feature",
                "properties": {
                    "zone_id": "empty",
                    "rank": None,
                    "flag": None,
                    "day": datetime.date(2026, 12, 28),
                },
                "geometry": None,
            },
        ],
    }

    swapped_fc = copy.deepcopy(base_fc)
    swapped_fc["features"][0]["properties"], swapped_fc["features"][1]["properties"] = (
        swapped_fc["features"][1]["properties"],
        swapped_fc["features"][0]["properties"],
    )
    reordered_fc = copy.deepcopy(base_fc)
    reordered_fc["features"].reverse()

    cols = ["zone_id", "rank", "flag", "day"]
    digests = {}
    for label, fc in [("orig", base_fc), ("swapped", swapped_fc), ("reordered", reordered_fc)]:
        skzp = tmp_path / f"{label}.skzp"
        fresh = skarve.zonal_stats(fc, tif, ["sum"], crs=crs, include=cols, output="records")
        with skarve.prepare_zones(fc, tif, crs=crs, include=cols, threads=1) as plan:
            assert plan.included_columns == tuple(cols)
            assert plan.zonal_stats(tif, ["sum"], output="records") == fresh
            plan.save(skzp)
        raw = skzp.read_bytes()
        digests[label] = hashlib.sha256(raw).hexdigest()
        with skarve.load_zones_plan(skzp) as disk:
            assert disk.included_columns == tuple(cols)
            assert disk.info["included_columns"] == cols
            got_disk = disk.zonal_stats(tif, ["sum"], output="records")
            assert got_disk == fresh

    assert digests["orig"] != digests["swapped"], "Swapping IDs must change SKZP bytes and checksum"
    assert digests["orig"] != digests["reordered"]

    # Per-call max_bytes enforcement on prepare_zones and load_zones_plan without leaking state.
    with skarve.Skarve() as session:
        before = session.call({"op": "stats"})
        with pytest.raises(skarve.EngineError, match="memory budget"):
            skarve.prepare_zones(base_fc, tif, crs=crs, include=cols, max_bytes=1, engine=session)
        with pytest.raises(skarve.EngineError, match="memory budget"):
            skarve.load_zones_plan(tmp_path / "orig.skzp", max_bytes=1, engine=session)
        with pytest.raises(ValueError, match="max_bytes"):
            skarve.prepare_zones(base_fc, tif, crs=crs, max_bytes=-5, engine=session)
        after = session.call({"op": "stats"})
        assert after == before
        # Session remains clean and usable afterwards.
        with skarve.load_zones_plan(tmp_path / "orig.skzp", engine=session) as ok_plan:
            assert ok_plan.zonal_stats(tif, ["sum"], output="records") == skarve.zonal_stats(
                base_fc, tif, ["sum"], crs=crs, include=cols, output="records"
            )


def test_positive_support_invariant_under_padding_and_far_endpoint_across_power_of_two(tmp_path):
    """Blocker A regression (Astra v06 PADDING.md / depth.py + extent.py):
    1. Padding empty leading NoData rows/columns across 2^22 must not change positive support.
    2. Extending the opposite side of a polygon across 2^22 on a fixed raster must not change
       positive support (both x & y axes, positive & negative signs, direct TIFF, SKV, RAM/disk
       ZonalPlan, and carve())."""
    import math

    crs = "EPSG:3857"
    nodata = -9999
    edge = float(2**22 - 6)
    base = edge - 6.0
    step = math.ulp(edge)
    assert step == 2.0**-31
    ks = [0, 4, 5, 6, 7, 8, 22, 23]

    # 1. Empty north padding (origin_y crosses 2^22: 4194300 -> 4194308).
    zones_pad = {
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": {"zone_id": f"k{k}"},
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[[4e6 + 5.0, base + 4.0], [4e6 + 5.5, base + 4.0], [4e6 + 5.5, edge + k * step], [4e6 + 5.0, edge + k * step], [4e6 + 5.0, base + 4.0]]],
                },
            }
            for k in ks
        ],
    }
    pad_results = {}
    for height in (8, 16):
        arr = np.full((height, 16), nodata, dtype=np.int16)
        arr[height - 7, 5] = 8192  # row 6 from bottom, col 5: y in [edge, edge + 1]
        tr = (4e6, 1.0, 0.0, base + height, 0.0, -1.0)
        tif = tmp_path / f"pad_{height}.tif"
        skv = tmp_path / f"pad_{height}.skv"
        _write_uncompressed_geotiff(tif, arr, tr, 3857, nodata=nodata)
        with skarve.Skarve() as eng:
            with eng.infuse(str(tif)) as src:
                src.compile(str(skv))
        for label, src_path in [("tif", tif), ("skv", skv)]:
            fresh = skarve.zonal_stats(
                zones_pad, src_path, ["count", "sum", "max", "median"], crs=crs, include=["zone_id"], output="records"
            )
            with skarve.prepare_zones(zones_pad, src_path, crs=crs, include=["zone_id"]) as plan:
                ram = plan.zonal_stats(src_path, ["count", "sum", "max", "median"], output="records")
                skzp = tmp_path / f"pad_{height}_{label}.skzp"
                plan.save(skzp)
            with skarve.load_zones_plan(skzp) as disk:
                from_disk = disk.zonal_stats(src_path, ["count", "sum", "max", "median"], output="records")
            assert ram == fresh
            assert from_disk == fresh
            pad_results[(height, label)] = fresh
        # Verify single-zone carve() too
        with skarve.Skarve() as eng:
            with eng.infuse(str(tif)) as src:
                for k, feat in zip(ks, zones_pad["features"]):
                    row = src.carve(feat["geometry"], metrics=["sum", "max"])["bands"][0]
                    if k <= 4:
                        assert row["max"] is None
                    else:
                        assert row["max"] == 8192.0
                        assert row["fractional_sum"] == pytest.approx(8192.0 * k * 2.0**-32, rel=1e-12)

    assert pad_results[(8, "tif")] == pad_results[(16, "tif")]
    assert pad_results[(8, "skv")] == pad_results[(16, "skv")]
    assert pad_results[(8, "tif")] == pad_results[(8, "skv")]
    for k, row in zip(ks, pad_results[(16, "tif")]):
        if k <= 4:
            assert row["count"] == 0.0
            assert row["max"] is None
        else:
            assert row["count"] == pytest.approx(k * 2.0**-32, rel=1e-12)
            assert row["max"] == 8192.0
            assert row["median"] == 8192.0

    # 2. Fixed raster, opposite side extended across 2^22 (east +x and south -y, plus full-column horizontal).
    for axis in ("east", "south"):
        arr = np.full((16, 16), nodata, dtype=np.int16)
        if axis == "east":
            tr = (edge - 4.0, 1.0, 0.0, 4e6 + 16.0, 0.0, -1.0)
            arr[10, 3] = 8192
            arr[10, 4] = 8192
            arr[10, 5] = 7
        else:
            tr = (4e6, 1.0, 0.0, -edge + 4.0, 0.0, -1.0)
            arr[3, 5] = 8192
            arr[4, 5] = 8192
            arr[5, 5] = 7
        tif = tmp_path / f"opp_{axis}.tif"
        _write_uncompressed_geotiff(tif, arr, tr, 3857, nodata=nodata)

        by_extent = {}
        for extent in (2.0, 10.0):
            feats = []
            for k in ks:
                lo = edge - k * step
                if axis == "east":
                    ring = [[lo, 4e6 + 5.0], [edge + extent, 4e6 + 5.0], [edge + extent, 4e6 + 5.5], [lo, 4e6 + 5.5], [lo, 4e6 + 5.0]]
                else:
                    ring = [[4e6 + 5.0, -edge - extent], [4e6 + 5.5, -edge - extent], [4e6 + 5.5, -lo], [4e6 + 5.0, -lo], [4e6 + 5.0, -edge - extent]]
                feats.append({"type": "Feature", "properties": {"zone_id": f"k{k}"}, "geometry": {"type": "Polygon", "coordinates": [ring]}})
            fc = {"type": "FeatureCollection", "features": feats}
            by_extent[extent] = skarve.zonal_stats(
                fc, tif, ["count", "max", "median"], crs=crs, include=["zone_id"], output="records"
            )
        assert by_extent[2.0] == by_extent[10.0], f"axis={axis} changed when far side crossed 2^22"
        for k, row in zip(ks, by_extent[10.0]):
            if k <= 4:
                assert row["median"] == 7.0
            else:
                assert row["median"] == 8192.0


def test_distant_horizontal_step_preserves_five_ulp_support_across_all_paths(tmp_path):
    """Regression (Astra round-2 STEP.md): a distant horizontal step crossing 2^22 in NoData
    columns must not enlarge doubt at an untouched valid pixel column on the same row."""
    import math

    crs = "EPSG:3857"
    nodata = -9999
    edge = 2.0**22 - 0.25
    ulp = math.ulp(edge)
    levels = dict(mask=(nodata, nodata, 8192), rank=(7, 8192, 8192), extreme=(7, 7, 8192))
    steps = (0, 4, 5, 6, 7, 8, 9)
    modes = ("flat", "near", "far")
    fields = ("count", "sum", "min", "max", "median")

    for axis in ("north", "south", "east", "west"):
        reflected = axis in ("south", "west")
        transposed = axis in ("east", "west")
        origin = -edge - 10.0 if reflected else edge - 6.0

        def place(x, y):
            if transposed:
                x, y = y, x
            if reflected:
                x, y = 16.0 - x, 16.0 - y
            return origin + x, origin + y

        for role, vals in levels.items():
            arr = np.full((16, 16), nodata, dtype=np.int16)
            for i, v in enumerate(vals):
                px, py = place(3.5, 4.5 + i)
                arr[15 - int(py - origin), int(px - origin)] = v
            tif = tmp_path / f"step_{axis}_{role}.tif"
            _write_uncompressed_geotiff(tif, arr, (origin, 1.0, 0.0, origin + 16.0, 0.0, -1.0), 3857, nodata=nodata)
            skv = tmp_path / f"step_{axis}_{role}.skv"
            if axis == "north" and role == "rank":
                with skarve.Skarve() as eng:
                    with eng.infuse(str(tif)) as src:
                        src.compile(str(skv))

            feats = []
            want = []
            for mode in modes:
                for k in steps:
                    top = 6.0 + k * ulp
                    ring = [(1.0, 4.0), (12.0, 4.0)]
                    if mode == "flat":
                        ring.append((12.0, top))
                    else:
                        h = 6.125 if mode == "near" else 6.75
                        ring.extend([(12.0, h), (8.0, h), (8.0, top)])
                    ring.append((1.0, top))
                    ring.append((1.0, 4.0))
                    coords = [[list(place(x, y)) for x, y in ring]]
                    feats.append({
                        "type": "Feature",
                        "properties": {"key": f"{mode}-{k}"},
                        "geometry": {"type": "Polygon", "coordinates": coords},
                    })
                    area = k * ulp if k > 4 else 0.0
                    low = [v for v in vals[:2] if v != nodata]
                    want.append({
                        "key": f"{mode}-{k}",
                        "count": float(len(low)) + area,
                        "sum": float(sum(low)) + 8192.0 * area,
                        "min": 7.0 if low else (8192.0 if area else None),
                        "max": 8192.0 if area else (float(max(low)) if low else None),
                        "median": (8192.0 if area else None) if not low else (8192.0 if area and role == "rank" else 7.0),
                    })
            fc = {"type": "FeatureCollection", "features": feats}

            got_tif = skarve.zonal_stats(fc, tif, fields, crs=crs, include=["key"], threads=1, output="records")
            assert got_tif == want, f"Direct TIFF mismatch on axis={axis} role={role}"

            if axis == "north" and role == "rank":
                got_skv = skarve.zonal_stats(fc, skv, fields, crs=crs, include=["key"], threads=2, output="records")
                assert got_skv == want, "SKV mismatch on north/rank"
                skzp = tmp_path / "step_north_rank.skzp"
                with skarve.prepare_zones(fc, tif, crs=crs, include=["key"], tile_size=(4, 4), threads=1) as plan:
                    assert plan.zonal_stats(tif, fields, threads=1, output="records") == want
                    assert plan.zonal_stats(skv, fields, threads=2, output="records") == want
                    plan.save(skzp)
                with skarve.load_zones_plan(skzp) as disk:
                    assert disk.zonal_stats(tif, fields, threads=1, output="records") == want
                    assert disk.zonal_stats(skv, fields, threads=2, output="records") == want
                with skarve.Skarve() as eng:
                    with eng.infuse(str(tif)) as src:
                        for feat, exp in zip(feats, want):
                            if feat["properties"]["key"] in ("flat-5", "near-5", "far-5"):
                                row = src.carve(feat["geometry"], metrics=["sum", "max"])["bands"][0]
                                assert row["fractional_sum"] == pytest.approx(exp["sum"], rel=1e-12)
                                assert row["max"] == exp["max"]
