"""Exercise the process driver and exact-call gates without a native library or privilege."""
from collections import defaultdict
import io
import json
from pathlib import Path
import sys

import pytest


@pytest.fixture
def runner(monkeypatch):
    monkeypatch.syspath_prepend(str(Path(__file__).resolve().parents[1] / "benchmarks" / "sota"))
    import run_sota
    return run_sota


def roster(runner, intensity="quick"):
    ds = defaultdict(lambda: {"bands": 1, "source_url": "https://example.com/data.tif",
                              "live_s3_tile_url": "https://example.com/demo.tif", "path": "file.tif"})
    wk = defaultdict(lambda: dict(crs="EPSG:4326", geojson="a", gpkg="b", count=1,
                                  zone_ids=["x"], estimated_cells_total=3))
    prep = defaultdict(lambda: {"output": "path.skv"})
    return runner.build_benchmark_plan({"rasters": ds, "workloads": wk}, prep,
                                       intensity=intensity, drop_caches_ok=True)


def answer(**kwargs):
    record = {"sum": 5, "support": 1, "min": 5, "max": 5, "mean": 5}
    return dict(ok=True, rows=[dict(zone_id="x", bands=[record])],
                compute_wall_ms=1, process_wall_ms=2, **kwargs)


def test_rigorous_pairs_and_sharding(runner):
    plan = roster(runner, "rigorous")
    assert len({p["bench_id"] for p in plan}) == len(plan) == 44
    assert {p["reps"] for p in plan} == {13}
    assert sorted(p["bench_id"] for p in plan if p["category"].startswith("Horizon")) == sorted(
        f"horizon_wp{n}_sum_{r:02d}km" for n in (1, 20) for r in (3, 30))
    assert {runner.stable_seed(p["bench_id"], -5) % 4 for p in plan} == set(range(4))
    with pytest.raises(ValueError):
        roster(runner, "unknown")


def test_failed_eviction_is_not_a_cold_measurement(runner, monkeypatch):
    job = next(p for p in roster(runner) if p["os_cache"] == "cold")
    monkeypatch.setattr(runner, "try_drop_caches", lambda: False)
    monkeypatch.setattr(runner, "run_engine", lambda *a, **k: pytest.fail("unverified cold measurement"))
    out = io.StringIO()
    runner.execute_item(job, None, out)
    rows = [json.loads(x) for x in out.getvalue().splitlines()]
    assert len(rows) == job["reps"] * len(job["engines"])
    assert all(not r["ok"] and not r["gate"]["accepted"] and r["os_cache"] == "unverified" for r in rows)


def test_no_implicit_cache_eviction(runner, monkeypatch, tmp_path):
    from dispatch import RuntimeConfig
    monkeypatch.setattr(runner, "try_drop_caches", lambda: pytest.fail("implicit sudo"))
    monkeypatch.setattr(runner, "run_cmd_out", lambda *a, **k: "unavailable")
    rt = RuntimeConfig(skarve_python=sys.executable, competitor_python=sys.executable, competitor_gdal="gdal")
    monkeypatch.setenv("CPL_VSIL_CURL_CACHE_SIZE", "123")
    assert "CPL_VSIL_CURL_CACHE_SIZE" not in rt.competitor_env()
    assert not runner.collect_host_info(rt, tmp_path)["host"]["drop_caches_requested"]


def test_warmups_disagreements_and_order(runner, monkeypatch):
    job = roster(runner)[0]
    job["engines"] = [(e, "raster") for e in ("skarve-native","exactextract-feature","gdal-zonal-frac-feature")]
    seen = defaultdict(int)

    def fake(rt, engine, return_rows, **kwargs):
        assert return_rows
        seen[engine] += 1
        response = answer()
        if seen[engine] == 1 and engine == "gdal-zonal-frac-feature":
            response["rows"] = []
        if seen[engine] == 3 and engine == "skarve-native":
            response["rows"][0]["bands"][0]["sum"] = 0
        return response

    monkeypatch.setattr(runner, "run_engine", fake)
    measured, warmups = io.StringIO(), io.StringIO()
    runner.execute_item(job, None, measured, warmups)
    warm = [json.loads(r) for r in warmups.getvalue().splitlines()]
    rows = [json.loads(r) for r in measured.getvalue().splitlines()]
    assert len(warm) == 3 and all(r["rep"] == -1 for r in warm)
    assert len(rows) == 6 and all("rows" not in r and r["compute_wall_ms"] for r in rows)
    assert [r["order"] for r in rows] == [0,1,2,0,1,2]
    assert all(r["gate"]["accepted"] for r in rows[:3])
    assert not any(r["gate"]["accepted"] for r in rows[3:])
    assert all(r.get("warmup_failed") == (True if r["engine"].startswith("gdal") else None) for r in rows)


def test_malformed_responses_and_counters(runner):
    from dispatch import parse_response
    from run_summary import interval
    ok = {"engine":"a", "ok":True, "compute_wall_ms":1}
    for bad in [None, [], {"ok":False}, {**ok,"engine":"b"}, {**ok,"compute_wall_ms":0},
                {**ok,"bad":float("inf")}, {**ok,"ok":1}]:
        with pytest.raises(ValueError):
            parse_response(json.dumps(bad), "a")
    assert parse_response(json.dumps(ok), "a") == ok
    assert interval([1]*5) == "too few pairs"
    assert interval(list(range(1,14))) == "7 [3, 11]"


def test_repeated_vector_crs_and_mem_nulls(runner):
    from workers.gdal_zonal_worker import normalize_rows, zone_collection
    zone = json.loads(zone_collection([{"id": 0}], "EPSG:32631"))
    assert zone["crs"]["properties"]["name"] == "EPSG:32631"
    raw = {"zone_id":"x", "sum":0, "count":0, "mean":None, "min":None, "max":None}
    result = normalize_rows([raw], list(raw), 1, "standard5", ["x"])
    assert result[0]["bands"] == [dict(sum=0, support=0, mean=None, min=None, max=None)]
