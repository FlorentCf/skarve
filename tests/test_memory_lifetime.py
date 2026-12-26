"""Arrays registered without a copy must outlive every native read of them.

Each test checks that the array is alive before the native engine touches it again, so a
regression fails instead of crashing the interpreter.
"""

import gc
import weakref

import numpy as np
import pytest

from skarve import EngineError, Skarve

EDGE = 64
TRANSFORM = (0.0, 1.0, 0.0, 0.0, 0.0, -1.0)
ZONE = {"type": "Polygon", "coordinates": [[[0, 0], [EDGE, 0], [EDGE, -EDGE], [0, -EDGE], [0, 0]]]}
TOTAL = float(sum(range(EDGE * EDGE)))


@pytest.fixture
def engine():
    with Skarve() as sk:
        yield sk


def register(engine, **options):
    """Register an array that nothing else refers to."""
    array = np.arange(EDGE * EDGE, dtype=np.float32).reshape(EDGE, EDGE)
    source = engine.infuse_array(array, TRANSFORM, "EPSG:3857", **options)
    return source, weakref.ref(array)


def is_alive(array):
    gc.collect()
    return array() is not None


def total(engine, source_id):
    result = engine.measure_source(ZONE, "EPSG:3857", source=source_id, statistics=["sum"])
    return result["bands"][0]["fractional_sum"]


def test_array_outlives_a_dropped_source_handle(engine):
    array = register(engine, id="dem")[1]
    assert is_alive(array)
    assert total(engine, "dem") == TOTAL


def test_failed_close_keeps_the_array_and_can_be_retried(engine):
    source, array = register(engine)
    with engine._guard:  # The state while another thread is inside a native call.
        with pytest.raises(EngineError, match="busy"):
            source.close()
    assert is_alive(array)
    assert not source.closed
    assert total(engine, source.id) == TOTAL
    source.close()
    assert source.closed
    assert not is_alive(array)


def test_closing_by_id_releases_the_array(engine):
    _, array = register(engine, id="dem")
    engine.close_source("dem")
    assert not is_alive(array)


def test_closing_the_engine_releases_the_array():
    with Skarve() as sk:
        _, array = register(sk)
    assert not is_alive(array)


def test_rejected_duplicate_id_keeps_the_first_array(engine):
    _, first = register(engine, id="dem")
    with pytest.raises(EngineError, match="there is already a raster"):
        register(engine, id="dem")
    assert is_alive(first)
    assert total(engine, "dem") == TOTAL


def test_copied_array_is_not_kept(engine):
    _, array = register(engine, id="dem", copy=True)
    assert not is_alive(array)
    assert total(engine, "dem") == TOTAL
