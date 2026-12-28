"""Exact quantiles against NumPy where not every value can be kept in memory."""

import math
from fractions import Fraction

import numpy as np
import pytest

from skarve import EngineError, Skarve

TRANSFORM = (0.0, 1.0, 0.0, 0.0, 0.0, -1.0)


def rectangle(width, height):
    ring = [[0, 0], [width, 0], [width, -height], [0, -height], [0, 0]]
    return {"type": "Polygon", "coordinates": [ring]}


def star(edge, radii):
    """A polygon around the raster center with one corner per radius, as a share of the edge."""
    angles = [2 * math.pi * i / len(radii) for i in range(len(radii))]
    ring = [
        [edge * (0.5 + r * math.cos(a)), edge * (r * math.sin(a) - 0.5)]
        for a, r in zip(angles, radii)
    ]
    return {"type": "Polygon", "coordinates": [ring + ring[:1]]}


def inverted_cdf(values, probabilities):
    """Smallest value whose cumulative count reaches p * n, with p as it is written."""
    ordered = np.sort(values, axis=None).astype(float)
    ranks = (max(math.ceil(Fraction(str(p)) * ordered.size), 1) for p in probabilities)
    return [float(ordered[rank - 1]) for rank in ranks]


def quantiles(source, zone, probabilities):
    result = source.carve(zone, metrics=["quantiles"], quantiles=probabilities)
    return [band["quantiles"]["values"] for band in result["bands"]]


@pytest.mark.parametrize("limit", [None, 1_000_000])
@pytest.mark.parametrize("dtype,weighted", [("f4", False), ("i2", False), ("f4", True)])
def test_batch_uses_the_size_of_each_zone_to_budget_small_quantiles(dtype, weighted, limit):
    # One 128² tile, split into 1,024 zones of 16 pixels each. Reserving
    # 65,536 samples per zone would cost more than 1.5 GiB.
    values = np.arange(128 * 128, dtype=dtype).reshape(128, 128)
    zones = []
    expected = []
    for row in range(0, 128, 4):
        for col in range(0, 128, 4):
            ring = [[col, -row], [col + 4, -row], [col + 4, -row - 4], [col, -row - 4]]
            geometry = {"type": "Polygon", "coordinates": [ring + ring[:1]]}
            zones.append(dict(id=str(len(zones)), version="1", geometry=geometry))
            block = values[row:row + 4, col:col + 4].ravel()
            expected.append(block[[3, 7, 15]].tolist())
    statistic = "weighted_quantiles" if weighted else "quantiles"
    options = {"statistics": [statistic], "quantiles": [0.25, 0.5, 0.95]}
    if limit is not None:
        options["quantile_max_samples"] = limit
    if weighted:
        values = np.stack([values, np.ones_like(values)])
        options.update(bands=[0], weight_band=1)
    with Skarve() as sk, sk.infuse_array(values, TRANSFORM, "EPSG:3857", copy=False) as source:
        job = {
            "zones": zones,
            "slices": [dict(id="s", source=source.id)],
            "crs": "EPSG:3857",
            "options": options,
            "budget": dict(
                working_bytes=128 << 20, geometry_bytes=20 << 20,
                tile_bytes=1 << 20, output_bytes=32 << 20,
            ),
        }
        pages = list(sk.cleave(job, max_rows=128))
    assert [r["bands"][0][statistic]["values"] for p in pages for r in p["rows"]] == expected
    assert pages[-1]["metrics"]["peak_tracked_bytes"] <= job["budget"]["working_bytes"]
    assert pages[-1]["metrics"]["windows_read"] == 1


@pytest.mark.parametrize("memory_mib,dtype", [(512, "f8"), (16, "f8"), (16, "i2")])
def test_batch_quantile_passes_only_expect_tiles_belonging_to_each_zone(memory_mib, dtype):
    # Two overlapping large zones, one disjoint large zone, and a small zone
    # in a tile that none of the large ones needs. The two bands have very
    # different distributions and can finish on different passes.
    rng = np.random.default_rng(16)
    shape = (600, 1800)
    values = np.stack([rng.uniform(1024, 1025, shape), rng.integers(-8, 9, shape)]).astype(dtype)
    values[0, ::5, ::3] = -9999
    probabilities = [0.25, 0.5, 0.75, 0.77]
    zones, expected = [], []
    for left, size in [(0, 600), (128, 600), (900, 12), (1200, 600)]:
        geometry = rectangle(size, size)
        for vertex in geometry["coordinates"][0]:
            vertex[0] += left
        zones.append(dict(id=str(left), version="1", geometry=geometry))
        blocks = values[:, :size, left:left + size]
        expected.append([inverted_cdf(b[b != -9999], probabilities) for b in blocks])
    with Skarve() as sk, sk.infuse_array(values, TRANSFORM, "EPSG:3857", nodata=-9999) as source:
        job = {
            "zones": zones,
            "slices": [dict(id="s", source=source.id)],
            "crs": "EPSG:3857",
            "tile_edge": 128,
            "options": {"statistics": ["quantiles"], "quantiles": probabilities},
            "budget": dict(
                working_bytes=memory_mib << 20, geometry_bytes=6 << 20,
                tile_bytes=1 << 20, output_bytes=1 << 20,
            ),
        }
        pages = list(sk.cleave(job, max_rows=2))
    actual = [[b["quantiles"]["values"] for b in r["bands"]] for p in pages for r in p["rows"]]
    assert actual == expected
    assert pages[-1]["metrics"]["peak_tracked_bytes"] <= memory_mib << 20


def test_batch_can_skip_row_summaries_when_only_the_pixels_fit():
    # Each memory window needs 8 bytes per value, a validity byte and 32 KiB
    # of metadata. The quantile pass leaves mean on the row reduction path.
    edge = 768
    pixels = np.arange(edge * edge, dtype="f8").reshape(edge, edge)
    window = 256 * 256 * 9 + (32 << 10)
    with Skarve() as engine, engine.infuse_array(pixels, TRANSFORM, "EPSG:3857") as source:
        job = {
            "zones": [dict(id="z", version="1", geometry=rectangle(edge, edge))],
            "slices": [dict(id="s", source=source.id)],
            "crs": "EPSG:3857",
            "tile_edge": 256,
            "geometry_layout": "compact_rows",
            "options": {"statistics": ["mean", "median"]},
        }
        for extra in (0, 64 << 10):
            job["budget"] = dict(tile_bytes=window + extra)
            page, = engine.cleave(job)
            band = page["rows"][0]["bands"][0]
            assert band["median"] == pixels.size // 2 - 1
            assert band["coverage_weighted_mean"] == pixels.mean()
            assert bool(page["metrics"]["row_prefix_builds"]) == bool(extra)


def test_batch_uses_the_range_seen_in_the_quantile_survey():
    # All values share their high bits. A first histogram over all possible
    # floats would put them in the same bucket and take a fourth pass.
    edge = 768
    values = np.random.default_rng(42).uniform(1024, 1025, (edge, edge))
    with Skarve() as engine, engine.infuse_array(values, TRANSFORM, "EPSG:3857", copy=False) as source:
        page, = engine.cleave({
            "zones": [dict(id="z", version="1", geometry=rectangle(edge, edge))],
            "slices": [dict(id="s", source=source.id)],
            "crs": "EPSG:3857",
            "tile_edge": 256,
            "options": {"statistics": ["median"]},
            "budget": dict(working_bytes=8 << 20, geometry_bytes=1 << 20,
                           tile_bytes=1 << 20, output_bytes=1 << 18, max_windows=27),
        })
    band = page["rows"][0]["bands"][0]
    assert band["median"] == inverted_cdf(values.ravel(), [0.5])[0]
    assert band.get("min") is None and band.get("max") is None
    assert page["metrics"]["windows_read"] <= 27


def test_values_that_share_their_leading_bits_do_not_exhaust_the_sample_budget():
    # Nine million distinct values, more than can be kept, all in one coarse histogram bucket.
    edge = 3000
    values = np.random.default_rng(1).uniform(1024, 1025, (edge, edge))
    with Skarve() as sk, sk.infuse_array(values, TRANSFORM, "EPSG:3857", copy=True) as source:
        got = quantiles(source, rectangle(edge, edge), [0.5, 0.99])
    assert got == [inverted_cdf(values, [0.5, 0.99])]


@pytest.mark.parametrize("batch", [False, True])
def test_large_quantiles_check_borrowed_pixels_and_masks(batch):
    # Both paths have to visit the tiles more than once. Batch windows start
    # partway into a physical tile and some have a small zone as well.
    edge = 1536
    crs = "EPSG:3857"
    values = np.random.default_rng(42).standard_normal((edge, edge), dtype=np.float32)
    mask = np.ones_like(values, dtype=np.uint8)
    mask[::11, ::3] = 0
    sizes = [edge, 193] if batch else [edge]
    zones = [rectangle(size, size) for size in sizes]
    ps = [0.5, 0.75, 0.77]
    expected = [inverted_cdf(values[:n, :n][mask[:n, :n] != 0], ps) for n in sizes]

    def measure():
        if not batch:
            return quantiles(source, zones[0], ps)
        job = {
            "zones": [dict(id=str(n), version="1", geometry=g) for n, g in zip(sizes, zones)],
            "slices": [dict(id="s", source=source.id)],
            "crs": crs,
            "tile_edge": 128,
            "options": {"statistics": ["quantiles"], "quantiles": ps},
        }
        return [r["bands"][0]["quantiles"]["values"] for page in sk.cleave(job) for r in page["rows"]]

    with Skarve() as sk, sk.infuse_array(values, TRANSFORM, crs, mask=mask, copy=False) as source:
        assert measure() == expected
        if batch:
            mask[1, 1] = 0
        else:
            values[1, 1] += 1
        with pytest.raises(EngineError, match="changed since registration"):
            measure()
        with pytest.raises(EngineError, match="quarantined"):
            measure()


def test_batch_quantile_subwindows_fit_even_when_a_full_tile_would_not():
    # A packed mask and padded sample rows require a copy to share the
    # same stride. Only a 128 × 128 window fits, not a 256 × 256 tile.
    n = 768
    values = np.arange(n * (n + 1), dtype="f8").reshape(n, n + 1)[:, :n]
    mask = np.ones((n, n), dtype="u1")
    mask[1::7, ::3] = 0
    with Skarve() as engine, engine.infuse_array(
            values, TRANSFORM, "EPSG:3857", mask=mask, copy=False) as source:
        page, = engine.cleave({
            "zones": [dict(id="z", version="1", geometry=rectangle(n, n))],
            "slices": [dict(id="s", source=source.id)],
            "crs": "EPSG:3857",
            "tile_edge": 128,
            "options": {"statistics": ["median"]},
            "budget": dict(working_bytes=24 << 20, geometry_bytes=6 << 20,
                           tile_bytes=192 << 10, output_bytes=1 << 18),
        })
    assert page["rows"][0]["bands"][0]["median"] == inverted_cdf(values[mask != 0], [0.5])[0]
    assert page["metrics"]["windows_read"] > (n // 128) ** 2


@pytest.mark.parametrize("threads", ["1", "3"])
def test_skv_matches_numpy_for_many_bands_and_probabilities(tmp_path, monkeypatch, threads):
    # More state than fits at once, so bands are selected in groups. Boundary tiles hold more whole
    # pixels than are kept, so they take part in the selection as well.
    monkeypatch.setenv("SKARVE_THREADS", threads)
    edge = 800
    random = np.random.default_rng(2)
    rows, cols = np.mgrid[0:edge, 0:edge] / edge
    bands = np.stack([
        300 * np.sin(6 * cols + band) + 200 * rows + random.normal(0, noise, (edge, edge))
        for band, noise in enumerate([0.1, 5, 400, 0.1, 5, 400, 0.1, 5])
    ]).astype(np.float32)
    bands[2] = np.round(bands[2], -1)  # Many equal values, and negative zero.
    probabilities = sorted([0.0, 0.5, 0.501, 1.0, *random.uniform(0.001, 0.999, 28)])
    zones = [star(edge, random.uniform(0.3, 0.49, 40)) for _ in range(2)]
    path = str(tmp_path / "bands.skv")
    with Skarve() as sk, sk.infuse_array(bands, TRANSFORM, "EPSG:3857", copy=True) as memory:
        memory.compile(path)
        with sk.infuse(path) as skv:
            expected = [inverted_cdf(band, probabilities) for band in bands]
            assert quantiles(skv, rectangle(edge, edge), probabilities) == expected
            for zone in zones:
                assert quantiles(skv, zone, probabilities) == quantiles(memory, zone, probabilities)


def _write_int16_geotiff(path, array_2d, origin_x, origin_y, pixel_size=1.0, epsg=3857, nodata=-9999):
    """Write a minimal single-strip little-endian 16x16 Int16 GeoTIFF without GDAL."""
    import struct

    rows, cols = array_2d.shape
    keys = [1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, epsg]
    nd_bytes = f"{nodata}\0".encode("ascii")
    tags = [
        (256, 4, [cols]),
        (257, 4, [rows]),
        (258, 3, [16]),
        (259, 3, [1]),
        (262, 3, [1]),
        (273, 4, [0]),
        (277, 3, [1]),
        (278, 4, [rows]),
        (279, 4, [rows * cols * 2]),
        (339, 3, [2]),
        (33550, 12, [float(pixel_size), float(pixel_size), 0.0]),
        (33922, 12, [0.0, 0.0, 0.0, float(origin_x), float(origin_y), 0.0]),
        (34735, 3, keys),
        (42113, 2, nd_bytes),
    ]
    head = bytearray(struct.pack("<2sHIH", b"II", 42, 8, len(tags)))
    base = len(head) + 12 * len(tags) + 4
    extra = bytearray()
    strip_offset_pos = 0
    for tag, kind, items in tags:
        if tag == 273:
            strip_offset_pos = len(head) + 8
        data = (
            items
            if kind == 2
            else struct.pack("<" + {3: "H", 4: "I", 12: "d"}[kind] * len(items), *items)
        )
        head.extend(struct.pack("<HHI", tag, kind, len(items)))
        if len(data) > 4:
            head.extend(struct.pack("<I", base + len(extra)))
            extra.extend(data)
        else:
            head.extend(data.ljust(4, b"\0"))
    head.extend(b"\0" * 4 + extra)
    struct.pack_into("<I", head, strip_offset_pos, len(head))
    payload = np.asarray(array_2d, dtype="<i2").tobytes()
    path.write_bytes(bytes(head) + payload)


def test_large_coordinate_edge_expansion_is_monotone_and_axis_independent(tmp_path):
    from skarve import zonal_stats

    # 1. Monotone east & north 2^-31 m boundary expansion at (4_000_000, 4_000_000),
    # both unmasked and masked initial cell, on native GeoTIFF and SKV.
    origin = 4_000_000.0
    step = math.ldexp(1.0, -31)
    steps = list(range(32))

    for masked in (False, True):
        grid = np.full((16, 16), -9999, dtype=np.int16)
        if not masked:
            grid[8, 7] = 7
        grid[8, 8] = 8192
        grid[7, 7] = 8192
        tif = tmp_path / f"sweep_{int(masked)}.tif"
        skv = tmp_path / f"sweep_{int(masked)}.skv"
        _write_int16_geotiff(tif, grid, origin, origin + 16.0, pixel_size=1.0, epsg=3857)
        with Skarve() as sk, sk.infuse(str(tif)) as src:
            src.compile(str(skv))

        east_zones = [
            {
                "type": "Polygon",
                "coordinates": [[
                    [origin + 7.0, origin + 7.0],
                    [origin + 8.0 + k * step, origin + 7.0],
                    [origin + 8.0 + k * step, origin + 8.0],
                    [origin + 7.0, origin + 8.0],
                    [origin + 7.0, origin + 7.0],
                ]],
            }
            for k in steps
        ]
        north_zones = [
            {
                "type": "Polygon",
                "coordinates": [[
                    [origin + 7.0, origin + 7.0],
                    [origin + 8.0, origin + 7.0],
                    [origin + 8.0, origin + 8.0 + k * step],
                    [origin + 7.0, origin + 8.0 + k * step],
                    [origin + 7.0, origin + 7.0],
                ]],
            }
            for k in steps
        ]

        first_transitions = set()
        for target in (tif, skv):
            for zones in (east_zones, north_zones):
                rows = zonal_stats(
                    zones,
                    str(target),
                    ["sum", "mean", "max", "median"],
                    output="records",
                    threads=1,
                )
                if masked:
                    first = next(i for i, r in enumerate(rows) if r["mean"] is not None)
                    assert all(r["mean"] is None and r["max"] is None for r in rows[:first])
                    assert all(r["mean"] == 8192.0 and r["max"] == 8192.0 for r in rows[first:])
                else:
                    first = next(i for i, r in enumerate(rows) if r["max"] == 8192.0)
                    assert all(r["max"] == 7.0 and r["median"] == 7.0 for r in rows[:first])
                    assert all(r["max"] == 8192.0 for r in rows[first:])
                    sums = [r["sum"] for r in rows]
                    assert sums == sorted(sums)
                first_transitions.add(first)

            with Skarve() as sk, sk.infuse(str(target)) as src:
                carve_max = [
                    src.carve(z, crs="EPSG:3857", metrics=["max"])["bands"][0]["max"]
                    for z in east_zones[:30]
                ]
                expected_first = next(iter(first_transitions))
                if masked:
                    assert all(v is None for v in carve_max[:expected_first])
                else:
                    assert all(v == 7.0 for v in carve_max[:expected_first])
                assert all(v == 8192.0 for v in carve_max[expected_first:])

        assert len(first_transitions) == 1

    # 2. Changing Northing in EPSG:32631 must not change Easting contact threshold.
    easting = 500_000.0
    step_utm = 5.0 * math.ldexp(1.0, -30)
    utm_firsts = []
    for tag, northing_top in (("equator", 160.0), ("north", 5_600_160.0)):
        grid = np.full((16, 16), -9999, dtype=np.int16)
        grid[8, 7] = 7
        grid[8, 8] = 8192
        tif = tmp_path / f"utm_{tag}.tif"
        _write_int16_geotiff(tif, grid, easting, northing_top, pixel_size=10.0, epsg=32631)
        y0 = northing_top - 90.0
        y1 = northing_top - 80.0
        zones = [
            {
                "type": "Polygon",
                "coordinates": [[
                    [easting + 70.0, y0],
                    [easting + 80.0 + k * step_utm, y0],
                    [easting + 80.0 + k * step_utm, y1],
                    [easting + 70.0, y1],
                    [easting + 70.0, y0],
                ]],
            }
            for k in range(32)
        ]
        rows = zonal_stats(zones, str(tif), ["max"], output="records", threads=1)
        utm_firsts.append(next(i for i, r in enumerate(rows) if r["max"] == 8192.0))
    assert utm_firsts[0] == utm_firsts[1]


def test_balanced_diamond_ties_preserve_exact_quadrant_symmetry(tmp_path):
    from skarve import zonal_stats

    classes = (1, 9, 500, 8192)  # SW, SE, NE, NW
    grid = np.empty((16, 16), dtype=np.int16)
    grid[8:, :8] = classes[0]
    grid[8:, 8:] = classes[1]
    grid[:8, 8:] = classes[2]
    grid[:8, :8] = classes[3]

    tif = tmp_path / "quadrants.tif"
    weights_tif = tmp_path / "ones.tif"
    skv = tmp_path / "quadrants.skv"
    _write_int16_geotiff(tif, grid, 0.0, 16.0, pixel_size=1.0, epsg=3857)
    _write_int16_geotiff(weights_tif, np.ones((16, 16), dtype=np.int16), 0.0, 16.0, pixel_size=1.0, epsg=3857)
    with Skarve() as sk, sk.infuse(str(tif)) as src:
        src.compile(str(skv))

    def diamond(shift, w, h, mode="normal"):
        c = 8.0 + shift
        pts = [(c - w, 8.0), (c, 8.0 - h), (c + w, 8.0), (c, 8.0 + h)]
        if mode == "reverse":
            pts = list(reversed(pts))
        elif mode == "rotate":
            pts = pts[1:] + pts[:1]
        return {"type": "Polygon", "coordinates": [pts + [pts[0]]]}

    specs = []
    for w, h in ((2, 5), (1, 3), (3, 7), (5, 2), (7, 7), (1, 1), (4, 6)):
        for shift in (0.0, -1.0 / 4096.0, 1.0 / 4096.0):
            for mode in ("normal", "reverse", "rotate"):
                specs.append((shift, w, h, mode))

    zones = [diamond(*s) for s in specs]
    expected_rows = []
    for shift, _, _, _ in specs:
        if shift == 0.0:
            expected_rows.append([1.0, 9.0, 500.0, 8192.0, 9.0, 1.0, 1.0])
        elif shift < 0.0:
            # West quadrants (SW=1, NW=8192) slightly larger than east (SE=9, NE=500).
            expected_rows.append([1.0, 9.0, 8192.0, 8192.0, 9.0, 1.0, 9.0])
        else:
            # East quadrants (SE=9, NE=500) slightly larger than west (SW=1, NW=8192);
            # cumulative mass of {1, 9} (south half) is still exactly 0.50 of total mass.
            expected_rows.append([9.0, 9.0, 500.0, 8192.0, 9.0, 9.0, 1.0])

    stat_names = ["p25", "p50", "p75", "p95", "median", "majority", "minority"]
    for target in (tif, skv):
        rows = zonal_stats(zones, str(target), stat_names, output="records", threads=1)
        assert [[r[k] for k in stat_names] for r in rows] == expected_rows

        w_names = ["weighted_" + k for k in stat_names]
        w_rows = zonal_stats(
            zones, str(target), w_names, weights=str(weights_tif), output="records", threads=1
        )
        assert [[r[k] for k in w_names] for r in w_rows] == expected_rows

        with Skarve() as sk, sk.infuse(str(target)) as src:
            for z, exp in zip(zones[:9], expected_rows[:9]):
                res = src.carve(
                    z,
                    crs="EPSG:3857",
                    metrics=["quantiles", "median", "majority"],
                    quantiles=[0.25, 0.5, 0.75, 0.95],
                    category_values=list(classes),
                )["bands"][0]
                got = [
                    *res["quantiles"]["values"],
                    res["median"],
                    float(res["majority"]),
                ]
                assert got == exp[:6]


def test_holed_multipolygon_and_multichunk_skv_exact_cdf_boundaries(tmp_path):
    from skarve import zonal_stats

    # 1. PR #20 #8119832947: unequal class masses (43, 2757/64, 2757/64, 43) with a hole
    # hitting an exact 0.50 cumulative share (86.078125 / 172.15625) -> lower median / p50 = 9.
    classes = (1, 9, 500, 8192)
    grid24 = np.empty((24, 24), dtype=np.int16)
    grid24[12:, :12] = classes[0]  # SW
    grid24[12:, 12:] = classes[1]  # SE
    grid24[:12, 12:] = classes[2]  # NE
    grid24[:12, :12] = classes[3]  # NW
    tif24 = tmp_path / "holed24.tif"
    skv24 = tmp_path / "holed24.skv"
    _write_int16_geotiff(tif24, grid24, 0.0, 24.0, pixel_size=1.0, epsg=3857)
    with Skarve() as sk, sk.infuse(str(tif24)) as src:
        src.compile(str(skv24), chunk_edge=64, summaries=True)

    outer = [[1.0, 12.0], [12.0, 22.0], [23.015625, 12.0], [12.0, 2.0], [1.0, 12.0]]
    hole = [[8.0, 15.0], [16.0, 15.0], [16.0, 9.0], [8.0, 9.0], [8.0, 15.0]]
    holed_variants = [
        {"type": "MultiPolygon", "coordinates": [[outer, hole]]},
        {"type": "MultiPolygon", "coordinates": [[list(reversed(outer)), list(reversed(hole))]]},
    ]
    for target in (tif24, skv24):
        for threads in (1, 4):
            rows = zonal_stats(
                holed_variants,
                str(target),
                ["count", "pixels", "sum", "median", "p50"],
                output="records",
                threads=threads,
            )
            for row in rows:
                assert row["count"] == 172.15625
                assert row["pixels"] == 214.0
                assert row["sum"] == 374225.765625
                assert row["median"] == 9.0
                assert row["p50"] == 9.0

    # 2. PR #20 #8121197163: 512x512 multi-chunk diamond across SKV 64, SKV 256, TIFF, and partial merges.
    grid512 = np.empty((512, 512), dtype=np.int16)
    grid512[256:, :256] = classes[0]  # SW
    grid512[256:, 256:] = classes[1]  # SE
    grid512[:256, 256:] = classes[2]  # NE
    grid512[:256, :256] = classes[3]  # NW
    tif512 = tmp_path / "quad512.tif"
    skv64 = tmp_path / "quad512_64.skv"
    skv256 = tmp_path / "quad512_256.skv"
    _write_int16_geotiff(tif512, grid512, 0.0, 512.0, pixel_size=1.0, epsg=3857)
    with Skarve() as sk, sk.infuse(str(tif512)) as src:
        src.compile(str(skv64), chunk_edge=64, summaries=True)
        src.compile(str(skv256), chunk_edge=256, summaries=True)

    diamond512 = {
        "type": "Polygon",
        "coordinates": [[[31.0, 256.0], [256.0, 41.0], [481.0, 256.0], [256.0, 471.0], [31.0, 256.0]]],
    }
    for target in (tif512, skv64, skv256):
        with Skarve() as sk, sk.infuse(str(target)) as src:
            res = src.carve(
                diamond512,
                crs="EPSG:3857",
                metrics=["quantiles", "median", "majority"],
                quantiles=[0.25, 0.5, 0.75],
                category_values=list(classes),
            )["bands"][0]
            assert res["quantiles"]["values"] == [1.0, 9.0, 500.0]
            assert res["median"] == 9.0
            assert res["majority"] == 1

        for threads in (1, 4):
            row = zonal_stats(
                [diamond512],
                str(target),
                ["p25", "p50", "p75", "median", "majority"],
                output="records",
                threads=threads,
            )[0]
            assert (row["p25"], row["p50"], row["p75"], row["median"], row["majority"]) == (
                1.0,
                9.0,
                500.0,
                9.0,
                1.0,
            )

    with Skarve() as sk, sk.infuse(str(tif512)) as src:
        windows = [(0, 0, 256, 256), (256, 0, 256, 256), (0, 256, 256, 256), (256, 256, 256, 256)]
        partials = [
            src.carve_partial(
                diamond512,
                crs="EPSG:3857",
                shard_window=w,
                metrics=["quantiles", "median", "majority"],
                quantiles=[0.25, 0.5, 0.75],
                category_values=list(classes),
            )
            for w in windows
        ]
        for order in (partials, list(reversed(partials)), [partials[2], partials[0], partials[3], partials[1]]):
            merged = sk.merge_partials(order)["bands"][0]
            assert merged["quantiles"]["values"] == [1.0, 9.0, 500.0]
            assert merged["median"] == 9.0
            assert merged["majority"] == 1


