"""Columns of `cleave_columns` and `cleave_arrow` against the rows of `cleave`."""
import numpy as np
import pytest

from skarve import EngineError, Skarve

CRS = "EPSG:32631"
LEFT, TOP, CELL = 500_000.0, 6_000_000.0, 10.0
VALUES = np.random.default_rng(3).normal(50, 10, (100, 100)).astype("float32")
VALUES[:30, :30] = -9999
BASIC = {
    "sum": "fractional_sum", "support": "covered_cell_equivalents", "mean": "coverage_weighted_mean",
    "min": "min", "max": "max", "count": "valid_cell_count",
}
OPTIONAL = ("variance", "stddev", "median")


def box(x0, y0, x1, y1):
    left, right, top, bottom = LEFT + CELL * x0, LEFT + CELL * x1, TOP - CELL * y0, TOP - CELL * y1
    return {"type": "Polygon", "coordinates": [[[left, bottom], [right, bottom], [right, top], [left, top], [left, bottom]]]}


ZONES = {
    "ok": box(40.3, 40.2, 70.7, 60.1),
    "partial": box(20.5, 20.5, 50.5, 50.5),  # some NoData
    "no_valid_data": box(3.5, 3.5, 20.5, 20.5),
    "outside": box(200, 200, 210, 210),
    "empty": {"type": "MultiPolygon", "coordinates": []},
}
ZONES_BY_ID = {**ZONES, "over the edge": box(80.5, 80.5, 120, 120)}


@pytest.fixture(scope="module")
def sk():
    with Skarve() as engine:
        engine.infuse_array(VALUES, (LEFT, CELL, 0, TOP, 0, -CELL), CRS, nodata=-9999, copy=True, id="dem")
        yield engine


def job(zones=None, crs=CRS, **options):
    zones = [{"id": k, "version": "1", "geometry": g} for k, g in ZONES_BY_ID.items()] if zones is None else zones
    return {"zones": zones, "slices": [{"id": "s", "source": "dem"}], "crs": crs, "options": options}


def rows_of(sk, **options):
    pages = sk.cleave(job(**options))
    return {row["zone_id"]: row["bands"][0] for page in pages for row in page["rows"]}


def columns_of(sk, how, request):
    if how == "columns":
        return sk.cleave_columns(request)["columns"]
    pytest.importorskip("pyarrow")
    return sk.cleave_arrow(request).to_pydict()


@pytest.mark.parametrize("how", ["columns", "arrow"])
@pytest.mark.parametrize(
    "statistics", [None, ["mean"], ["min", "count"], ["median"], ["variance"], ["stddev", "sum", "median"]], ids=str
)
def test_columns_hold_what_the_rows_hold(sk, how, statistics):
    expected = rows_of(sk, statistics=[*BASIC, *OPTIONAL])
    options = {} if statistics is None else {"statistics": statistics}
    columns = columns_of(sk, how, job(**options))
    assert columns["zone_id"] == list(ZONES_BY_ID)
    for i, name in enumerate(columns["zone_id"]):
        row = expected[name]
        for column in [*BASIC.values(), "selected_cell_equivalents", "status"]:
            assert columns[column][i] == row[column], (name, column)
        for column in OPTIONAL:
            assert columns[column][i] == (row[column] if column in (statistics or ()) else None), (name, column)
        # without a request for new statistics these zones take a separate, faster path
        assert columns["status"][i] == {"over the edge": "partial"}.get(name, name)


@pytest.mark.parametrize("how", ["columns", "arrow"])
@pytest.mark.parametrize(
    "options",
    [
        {"statistics": ["quantiles", "sum"], "quantiles": [0.1, 0.9]},
        {"statistics": ["categories"], "category_values": [1.0, 2.0]},
        {"statistics": ["majority"], "category_values": [1.0, 2.0]},
        {"statistics": ["weighted_mean"], "weight_band": 0},
        {"weight_band": 0},
        {"histogram_edges": [0.0, 50.0, 100.0]},
        {"statistics": ["histogram"], "histogram_edges": [0.0, 50.0, 100.0]},
    ],
    ids=str,
)
def test_a_statistic_without_a_column_is_refused(sk, how, options):
    with pytest.raises(EngineError, match="has no columns? for .*use cleave for"):
        columns_of(sk, how, job(**options))


def frame(crs, **zones):
    geopandas = pytest.importorskip("geopandas")
    shape = pytest.importorskip("shapely.geometry").shape
    return geopandas.GeoDataFrame({"id": list(zones)}, geometry=[shape(g) for g in zones.values()], crs=crs)


def test_a_geodataframe_must_be_in_the_crs_of_the_job(sk):
    pytest.importorskip("pyarrow")
    zones = {name: ZONES[name] for name in ("ok", "partial")}
    expected = rows_of(sk, statistics=["sum"])
    for crs in (CRS, None):  # None: the frame says nothing, so the job's word counts
        columns = sk.cleave_arrow(job(frame(crs, **zones))).to_pydict()
        assert columns["zone_id"] == list(zones)
        assert columns["fractional_sum"] == [expected[name]["fractional_sum"] for name in zones]

    degrees = frame(CRS, **zones).to_crs("EPSG:4326")
    for request in (job(degrees), job(degrees.geometry), {**job(degrees), "crs": None}):
        with pytest.raises(ValueError, match="the zones use EPSG:4326, but the job's crs is"):
            sk.cleave_arrow(request)
    # an explicit reprojection names the CRS of the zones
    columns = sk.cleave_arrow({**job(degrees, crs="EPSG:4326"), "reproject": True}).to_pydict()
    assert columns["fractional_sum"] == pytest.approx([expected[name]["fractional_sum"] for name in zones], rel=1e-6)
    # longitude and latitude keep their order in GeoPandas, whatever the CRS says about it
    columns = sk.cleave_arrow({**job(degrees.to_crs("OGC:CRS84"), crs="EPSG:4326"), "reproject": True}).to_pydict()
    assert columns["fractional_sum"] == pytest.approx([expected[name]["fractional_sum"] for name in zones], rel=1e-6)
