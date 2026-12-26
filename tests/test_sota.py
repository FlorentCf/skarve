"""Numerical gates and paired results in the public benchmark suite."""

import json
from pathlib import Path
import sys

import pytest


@pytest.fixture
def suite(monkeypatch):
    monkeypatch.syspath_prepend(str(Path(__file__).resolve().parents[1] / "benchmarks" / "sota"))
    import analyze_and_report
    import correctness
    return correctness, analyze_and_report


def row(zone="a", **changes):
    band = {"sum": 0.0, "support": 2.0, "mean": 0.0, "min": -1.0, "max": 1.0}
    return {"zone_id": zone, "bands": [{**band, **changes}]}


@pytest.mark.parametrize("actual", [
    [], [row(), row()], [row(), row("extra")], [{"zone_id": "a", "bands": []}],
    [{"zone_id": "a", "bands": [{}]}], [row(sum=None)], [row(support=-1)],
    [row(mean=float("nan"))], [row(min=float("-inf"))], [row(max="1")], [row(max=True)],
])
def test_bad_benchmark_answers_cannot_pass(suite, actual):
    gate, _ = suite
    for first, second in [(actual, [row()]), ([row()], actual)]:
        check = gate.compare_rows(first, second, abs_tol=0.01, rel_tol=0.01)
        assert not check["passed"] and check["mismatch_count"]
        json.dumps(check, allow_nan=False)


def test_empty_sums_order_tolerances_and_diagnostics(suite):
    gate, _ = suite
    empty = dict(support=0, mean=None, min=None, max=None)
    got = [row("b", sum=None, **empty), row()]
    ref = [row(), row("b", **empty)]
    assert gate.compare_rows(got, ref, abs_tol=0, rel_tol=0)["passed"]
    assert not gate.compare_rows([], [], abs_tol=0, rel_tol=0)["passed"]
    # The protocol specifies an additive bound for Skarve's synthetic oracle
    # and either an absolute or a relative bound for the other engines.
    args = ([row(max=1.015)], [row()])
    assert gate.compare_rows(*args, abs_tol=0.01, rel_tol=0.01, additive=True)["passed"]
    assert not gate.compare_rows(*args, abs_tol=0.01, rel_tol=0.01)["passed"]
    assert gate.compare_rows(*args, abs_tol=None, rel_tol=None)["passed"] is None
    got = [row(str(i), mean=1) for i in range(40)]
    ref = [row(str(i)) for i in range(40)]
    check = gate.compare_rows(got, ref, abs_tol=0, rel_tol=0)
    assert check["mismatch_count"] == 40
    assert len(check["sample_mismatches"]) == 10


def test_a_failed_native_reference_is_recorded_even_if_skv_can_read_the_raster(suite, tmp_path, monkeypatch):
    gate, _ = suite
    datasets = ["worldcover_10m_cog", "copernicus_dem_30m_utm", "worldpop_bel_100m", "worldpop_bel_20band"]
    zones = ["wc_scale_10km", "dem_single_medium_12km", "dem_batch_admin", "wp_single_medium_15km"]
    manifest = {
        "rasters": {ds: dict(path="image", crs="local") for ds in datasets},
        "workloads": {z: dict(count=1, zone_ids=["a"], geojson="zones", gpkg="zones") for z in zones},
    }
    skv = {k: {"output": "snapshot"} for k in datasets + ["worldpop_bel_20band_band", "worldpop_bel_20band_rowgroup"]}
    (tmp_path / "dataset_manifest.json").write_text(json.dumps(manifest))
    (tmp_path / "skv_preparation.json").write_text(json.dumps({"artifacts": skv}))

    def measure(rt, engine, band_count, **kwargs):
        if engine == "skarve-native":
            return {"ok": True, "rows": [row("wrong zone")]}
        return {"ok": True, "rows": [dict(row(), bands=row()["bands"] * band_count)]}

    monkeypatch.setattr(gate, "run_engine", measure)
    monkeypatch.setattr(gate, "run_synthetic_oracle", lambda *_: {"engines": {}})
    monkeypatch.setattr(sys, "argv", ["correctness.py", "--work", str(tmp_path), "--out", str(tmp_path),
                                      "--competitor-python", sys.executable])
    assert gate.main() != 0
    checks = json.loads((tmp_path / "correctness.json").read_text())
    assert not checks["all_class1_passed"]
    assert set(checks["class1_disqualified"]) == {"skarve-native"}
    for check in checks["real_checks"].values():
        assert check["skarve-skv-nosum"]["role"] == "reference"
        assert not check["skarve-native"]["passed"]


def test_failed_checks_are_excluded_from_comparisons_and_raw_times_survive(suite, tmp_path, monkeypatch):
    _, report = suite
    assert report.paired_bootstrap_ratio_ci({1: 2}, {1: 1}) is None
    failed = {"ok": True, "passed": False}
    checks = {"real_checks": {"worldcover_10m_scale10km": {
        "skarve-native": failed, "exactextract-feature": failed,
    }}}
    engines = ["skarve-native-http-tuned", "skarve-skv", "exactextract-feature",
               "exactextract-raster", "rasterio-mask"]
    rows = [
        dict(bench_id="trial", category="example", title="test", dataset_id="worldcover_10m_cog",
             workload_id="probe", mode="single", stat_profile="standard5", bands="all", band_count=1,
             zone_count=1, estimated_cells_total=10, os_cache="warm", transport="local", emulated_rtt_ms=0,
             notes="", engine=engine, rep=i, ok=True, compute_wall_ms=ms)
        for i in range(3) for ms, engine in enumerate(engines, start=1)
    ]
    monkeypatch.setattr(report, "load_all", lambda _: ({}, {"rasters": {}}, {"artifacts": {}}, checks, rows))
    summary = report.analyze(tmp_path)
    result = summary["workloads"]["trial"]
    assert result["skarve_native_ref"] is None
    assert result["engines"][engines[0]]["compute_median_ms"] == 1
    assert result["engines"][engines[0]]["disqualified"]
    assert result["best_class1_competitor"] == "exactextract-raster"
    assert set(result["paired"]["vs_skarve_skv"]["comparisons"]) == {"exactextract-raster"}
    assert summary["family_stats"]["example"]["native_wlt"]["win"] == 0


def test_zero_quartiles_are_values(suite):
    from workers.exactextract_worker import extract_band_dict

    props = dict(b1_q25=0.0, b1_median=0.0, b1_quantile_75=0.0)
    assert extract_band_dict(props, "b1_", "quantile") == dict(q25=0., median=0., q50=0., q75=0.)


def test_baseline_comparison_uses_recorded_pairs_and_keeps_failures(suite):
    _, report = suite
    engine = "skarve-native"
    competitor = "exactextract-raster"
    measured = dict(ok_count=3, fail_count=0, accuracy_class="class1_exact_fractional")
    pair = report.paired_bootstrap_ratio_ci({1: 1, 2: 100, 3: 101}, {1: 1, 2: 2, 3: 100})
    trial = {
        "best_class1_competitor": competitor,
        "engines": {
            engine: dict(measured, compute_median_ms=2, http_total_requests_median=0),
            competitor: dict(measured, compute_median_ms=100),
        },
        "paired": {"vs_skarve_native": {"skarve_engine": engine, "comparisons": {competitor: pair}}},
    }

    def run(sha, **workloads):
        return dict(host_info=dict(skarve_git_sha=sha, host={"cpu_model": "local"}), workloads=workloads)

    failed = {"engines": {"skarve-skv": {"ok_count": 0, "fail_count": 2}}}
    text = "\n".join(report.baseline_table(run("abcdef123", other=failed), run("987654321", trial=trial)))
    assert "`abcdef1`" in text and "`9876543`" in text
    assert "1.01×" in text and "50.00×" not in text
    assert "2 failed" in text and "0 requests" in text and "budget cap" not in text
    pair["n_pairs"] = 1
    assert "×" not in report.recorded_comparison(trial, engine)
    pair["n_pairs"] = 3
    trial["engines"][competitor]["disqualified"] = True
    assert "×" not in report.recorded_comparison(trial, engine)
    trial["engines"][engine]["disqualified"] = True
    assert "Excluded" in report.recorded_comparison(trial, engine)


def test_baseline_is_read_before_writing_a_new_summary(suite, tmp_path, monkeypatch):
    _, report = suite
    previous = tmp_path / "summary.json"
    argv = ["report", "--out", str(tmp_path), "--baseline-summary", str(previous)]
    monkeypatch.setattr(sys, "argv", argv)
    seen = []

    def analyze(out):
        assert out == tmp_path.resolve()
        previous.write_text('{"build": "current"}')
        return {"build": "current"}

    monkeypatch.setattr(report, "analyze", analyze)
    monkeypatch.setattr(report, "generate_dashboard_html", lambda *args: None)
    monkeypatch.setattr(report, "generate_report_md", lambda *args, baseline_summary: seen.append(baseline_summary))
    with pytest.raises(SystemExit) as error:
        report.main()
    assert error.value.code == 2 and not previous.exists()
    previous.write_text('{"build": "previous"}')
    assert report.main() == 0
    assert seen == [{"build": "previous"}]
