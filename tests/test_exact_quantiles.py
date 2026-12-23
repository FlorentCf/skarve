"""Exact quantiles against NumPy where not every value can be kept in memory."""

import math
from fractions import Fraction

import numpy as np
import pytest

from skarve import Skarve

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
    """Smallest value whose cumulative count reaches p * n, with p as its exact binary value."""
    ordered = np.sort(values, axis=None).astype(float)
    ranks = (max(math.ceil(Fraction(p) * ordered.size), 1) for p in probabilities)
    return [float(ordered[rank - 1]) for rank in ranks]


def quantiles(source, zone, probabilities):
    result = source.carve(zone, metrics=["quantiles"], quantiles=probabilities)
    return [band["quantiles"]["values"] for band in result["bands"]]


def test_values_that_share_their_leading_bits_do_not_exhaust_the_sample_budget():
    # Nine million distinct values, more than can be kept, all in one coarse histogram bucket.
    edge = 3000
    values = np.random.default_rng(1).uniform(1024, 1025, (edge, edge))
    with Skarve() as sk, sk.infuse_array(values, TRANSFORM, "EPSG:3857", copy=True) as source:
        got = quantiles(source, rectangle(edge, edge), [0.5, 0.99])
    assert got == [inverted_cdf(values, [0.5, 0.99])]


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
