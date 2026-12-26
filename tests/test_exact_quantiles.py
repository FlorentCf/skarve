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
