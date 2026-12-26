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


def test_class2_measures_differences_but_rejects_broken_output(suite):
    gate, _ = suite
    for bad in ([], 1, [row(), row()], [row(max=False)], [row(mean=float("nan"))],
                [row(sum=10**400)], [{"zone_id": "a", "bands": [{}]}]):
        check = gate.compare_rows(bad, [row()], abs_tol=None, rel_tol=None)
        assert check["passed"] is False
        json.dumps(check, allow_nan=False)
    result = gate.compare_rows([row(mean=None)], [row()], abs_tol=None, rel_tol=None)
    assert result["passed"] is None and result["null_mismatches"] == 1
    for a, r in [(0, None), (None, 0), (-1, 0), (0, float("nan"))]:
        with pytest.raises(ValueError):
            gate.compare_rows([row()], [row()], abs_tol=a, rel_tol=r)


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
    assert checks["real_checks"]["worldcover_10m_scale10km"]["gdal-zonal-frac-mt"]["passed"]
    for check in checks["real_checks"].values():
        assert check["skarve-skv-nosum"]["role"] == "reference"
        assert not check["skarve-native"]["passed"]


def test_failed_checks_are_excluded_from_comparisons_and_raw_times_survive(suite, tmp_path, monkeypatch):
    _, report = suite
    assert report.paired_bootstrap_ratio_ci({1: 2}, {1: 1}) is None
    checks = verified("skarve-skv", "exactextract-raster")
    failed = {"ok": True, "passed": False}
    checks["real_checks"]["worldcover_10m_scale10km"].update({
        "skarve-native": failed, "exactextract-feature": failed,
    })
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


def verified(*engines):
    passed = {e: {"ok": True, "passed": True} for e in engines}
    return {
        "real_checks": {"worldcover_10m_scale10km": dict(passed)},
        "synthetic_oracle": {"engines": dict(passed)},
        "class1_disqualified": {},
    }


def trial_run(report, folder, patch, checks, series, profile="standard5"):
    rows = [
        dict(bench_id="trial", category="example", title="test", dataset_id="worldcover_10m_cog",
             workload_id="probe", mode="single", stat_profile=profile, bands="all", band_count=1,
             zone_count=1, estimated_cells_total=10, os_cache="warm", transport="local", emulated_rtt_ms=0,
             notes="", engine=engine, rep=i, ok=ms is not None, compute_wall_ms=ms,
             error="timeout" if ms is None else None)
        for engine, times in series.items() for i, ms in enumerate(times)
    ]
    patch.setattr(report, "load_all", lambda _: ({}, {"rasters": {}}, {"artifacts": {}}, checks, rows))
    return report.analyze(folder)


def test_unverified_readers_never_compete(suite, tmp_path, monkeypatch):
    _, report = suite
    checks = verified("skarve-native", "skarve-skv", "exactextract-feature")
    del checks["synthetic_oracle"]["engines"]["skarve-native"]
    checks["class1_disqualified"]["skarve-skv"] = ["synthetic_oracle"]
    engines = ["skarve-native-http-default", "skarve-skv-http", "exactextract-feature",
               "gdal-zonal-frac-mt", "exactextract-raster"]
    series = {engine: [1, 2, 3] for engine in engines}
    result = trial_run(report, tmp_path, monkeypatch, checks, series)["workloads"]["trial"]
    assert {e for e, d in result["engines"].items() if not d["disqualified"]} == {"exactextract-feature"}
    checks["class1_disqualified"]["skarve-skv"] = ["copernicus_dem_medium12km"]
    assert report.accuracy_issue(checks, "worldcover_10m_cog", "skarve-skv-http") is None
    checks["real_checks"].clear()
    result = trial_run(report, tmp_path, monkeypatch, checks, series)["workloads"]["trial"]
    assert all(d["disqualified"] for d in result["engines"].values())
    assert not result["paired"] and not result["best_class1_competitor"]


def test_partially_failed_runs_cannot_hide_complete_results(suite, tmp_path, monkeypatch):
    _, report = suite
    series = {"skarve-native": [2, 2, 2], "skarve-skv": [1, 1, None],
              "exactextract-feature": [1, None, None], "exactextract-raster": [3, 3, 3],
              "terra-exact": [1], "gdal-zonal-frac-raster": [0, 0, float("inf")]}
    summary = trial_run(report, tmp_path, monkeypatch, verified(*series), series)
    result = summary["workloads"]["trial"]
    assert result["best_class1_competitor"] == "exactextract-raster"
    assert result["skarve_skv_ref"] is None
    assert set(result["paired"]["vs_skarve_native"]["comparisons"]) == {"exactextract-raster"}
    assert summary["family_stats"]["example"]["native_wlt"]["inconclusive"] == 1
    assert {row["engine"] for row in summary["runtime_rejections"]} >= {
        "skarve-skv", "exactextract-feature", "gdal-zonal-frac-raster"}
    assert result["engines"]["skarve-skv"]["compute_median_ms"] == 1
    assert "fail_count" in (tmp_path / "summary.csv").read_text()
    json.dumps(summary, allow_nan=False)


def test_ratios_preserve_small_values_and_require_enough_pairs(suite, tmp_path, monkeypatch):
    _, report = suite
    for n in range(2, 7):
        x = dict.fromkeys(range(n), 1.0)
        ratio = report.paired_bootstrap_ratio_ci(x, dict.fromkeys(x, 2.0))
        if n < 6:
            assert ratio["verdict"] == "inconclusive" and ratio["ci95_low"] is None
            assert "inconclusive" in report.fmt_ratio(ratio)
        else:
            assert ratio["verdict"] == "loss" and ratio["ci95_high"] == 0.5
    assert report.paired_bootstrap_ratio_ci({1: 1, 2: float("inf")}, {1: 1, 2: 1}) is None
    series = {"skarve-native": [1e6] * 6, "exactextract-raster": [1] * 6}
    summary = trial_run(report, tmp_path, monkeypatch, verified(*series), series)
    assert summary["losses"][0]["ratio"] == pytest.approx(1e-6)
    assert "0.00×" not in report.fmt_ratio(summary["workloads"]["trial"]["paired"]
                                          ["vs_skarve_native"]["comparisons"]["exactextract-raster"])


def test_missing_or_repeated_trials_are_reported_before_ranking(suite, tmp_path, monkeypatch):
    _, report = suite
    series = {"skarve-native": [2, 2, 2], "exactextract-raster": [1, 1, 1]}
    trial_run(report, tmp_path, monkeypatch, verified(*series), series)
    rows = report.load_all(tmp_path)[-1]
    rows[-1]["rep"] = 1
    result = report.analyze(tmp_path)["workloads"]["trial"]
    assert not result["best_class1_competitor"] and not result["engines"]["exactextract-raster"]["eligible"]
    rows[-1]["rep"] = 2
    for r in rows:
        r["planned_reps"] = 5
    result = report.analyze(tmp_path)["workloads"]["trial"]
    assert not result["paired"] and not result["best_class1_competitor"]
    assert all("Missing" in d["error"] for d in result["engines"].values())


def test_zero_quartiles_are_values(suite):
    from workers.exactextract_worker import extract_band_dict

    props = dict(b1_q25=0.0, b1_median=0.0, b1_quantile_75=0.0)
    assert extract_band_dict(props, "b1_", "quantile") == dict(q25=0., median=0., q50=0., q75=0.)


def test_quartiles_need_matching_definitions_before_ranking(suite, tmp_path, monkeypatch):
    _, report = suite
    series = {"skarve-native": [1, 1], "exactextract-feature": [2, 2], "gdal-zonal-frac-feature": [3, 3]}
    checks = verified(*series)
    evidence = checks["synthetic_oracle"]["engines"]
    evidence["skarve-native"]["quartiles"] = {"passed": True}
    evidence["exactextract-feature"]["quartiles"] = {"passed": False}
    standard = trial_run(report, tmp_path, monkeypatch, checks, series)["workloads"]["trial"]
    assert standard["best_class1_competitor"] == "exactextract-feature"
    ranks = trial_run(report, tmp_path, monkeypatch, checks, series, profile="quantile")["workloads"]["trial"]
    assert ranks["best_class1_competitor"] is None
    assert ranks["skarve_native_ref"] == "skarve-native"
    for engine in ("exactextract-feature", "gdal-zonal-frac-feature"):
        assert ranks["engines"][engine]["compute_median_ms"]
        assert "quartile" in ranks["engines"][engine]["accuracy_issue"]
    standard["stat_profile"] = "quantile"
    assert "Competitor excluded" in report.recorded_comparison(standard, "skarve-native", checks)


def test_gdal_csv_matches_every_input_zone_and_band(suite, tmp_path):
    from workers.gdal_zonal_worker import parse_zonal_csv

    path = tmp_path / "out.csv"
    path.write_text("zone_id,sum_band_1,sum_band_2\nb,3,4\na,1,2\n")
    assert parse_zonal_csv(path, 2, "sum_only", ["a", "b"]) == [
        {"zone_id": "a", "bands": [{"sum": 1.0}, {"sum": 2.0}]},
        {"zone_id": "b", "bands": [{"sum": 3.0}, {"sum": 4.0}]},
    ]
    for body in ("a,2\na,1\nb,3", "a,1", "a,1\nb,3\nc,4", ",1\nb,3", "a,broken\nb,3"):
        path.write_text(f"zone_id,sum\n{body}\n")
        with pytest.raises(ValueError):
            parse_zonal_csv(path, 1, "sum_only", ["a", "b"])
    path.write_text("zone_id,sum\na,1\nb,3\n")
    with pytest.raises(ValueError):
        parse_zonal_csv(path, 2, "sum_only", ["a", "b"])


def test_exactextract_keeps_band_quartiles_and_checks_zone_ids(suite):
    from workers.exactextract_worker import extract_band_dict, ordered_properties

    def item(zid):
        return {"properties": {"zone_id": zid, "b0_median": 4.0, "b0_quantile_25": 0.0, "b0_quantile_75": 5.0}}

    a, b = item("a"), item("b")
    assert ordered_properties([b, a], ["a", "b"]) == [a["properties"], b["properties"]]
    for results in ([a], [a, a], [a, a, b], [a, item("unknown")]):
        with pytest.raises(ValueError):
            ordered_properties(results, ["a", "b"])
    props = a["properties"]
    assert extract_band_dict(props, "b0_", "quantile") == dict(q25=0., median=4., q50=4., q75=5.)
    with pytest.raises(ValueError):
        extract_band_dict(props, "b1_", "quantile")


def test_baseline_comparison_uses_recorded_pairs_and_keeps_failures(suite):
    _, report = suite
    engine = "skarve-native"
    competitor = "exactextract-raster"
    measured = dict(ok_count=3, fail_count=0, accuracy_class="class1_exact_fractional")
    pair = report.paired_bootstrap_ratio_ci({1: 1, 2: 100, 3: 101}, {1: 1, 2: 2, 3: 100})
    trial = {
        "dataset_id": "worldcover_10m_cog",
        "mode": "single",
        "best_class1_competitor": competitor,
        "engines": {
            engine: dict(measured, compute_median_ms=2, http_total_requests_median=0),
            competitor: dict(measured, compute_median_ms=100),
        },
        "paired": {"vs_skarve_native": {"skarve_engine": engine, "comparisons": {competitor: pair}}},
    }

    def run(sha, **workloads):
        return dict(host_info=dict(skarve_git_sha=sha, host={"cpu_model": "local"},
                                   competitor_versions={"engine": sha}),
                    correctness=verified(engine, competitor), workloads=workloads)

    failed = {"engines": {"skarve-skv": {"ok_count": 0, "fail_count": 2}}}
    text = "\n".join(report.baseline_table(run("abcdef123", other=failed), run("987654321", trial=trial)))
    assert "`abcdef1`" in text and "`9876543`" in text
    assert "1.01×" in text and "50.00×" not in text
    assert "2 failed" in text and "0 requests" in text and "budget cap" not in text
    old = run("abc", trial=dict(trial, mode="batch"))
    old["correctness"]["real_checks"]["worldcover_10m_scale10km"][engine]["passed"] = False
    current = run("xyz", trial=trial)
    text = "\n".join(report.baseline_table(old, current))
    assert "Excluded by accuracy checks" in text and text.count("1.01×") == 1
    assert "versions differ" in text and "mode" in text
    old = run("abc", trial=trial)
    old["correctness"]["real_checks"]["worldcover_10m_scale10km"].pop(competitor)
    assert "×" not in report.recorded_comparison(trial, engine, old["correctness"])
    trial["engines"]["skarve-native-mt"] = dict(measured, accuracy_class="class1_multicore")
    current["correctness"]["real_checks"]["worldcover_10m_scale10km"]["skarve-native-mt"] = {"passed": True}
    assert "Not a paired reference" in report.recorded_comparison(trial, "skarve-native-mt", current["correctness"])
    checks = current["correctness"]
    pair["n_pairs"] = 1
    assert "×" not in report.recorded_comparison(trial, engine, checks)
    pair["n_pairs"] = 3
    trial["engines"][competitor]["fail_count"] = 1
    assert "×" not in report.recorded_comparison(trial, engine, checks)
    trial["engines"][competitor]["fail_count"] = 0
    trial["engines"][competitor]["disqualified"] = True
    assert "×" not in report.recorded_comparison(trial, engine, checks)
    trial["engines"][engine]["disqualified"] = True
    assert "Excluded" in report.recorded_comparison(trial, engine, checks)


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
    for bad in ('{"build": "previous"}', '[]', '{"schema": "skarve_sota_summary_v1"}', '{'):
        previous.write_text(bad)
        with pytest.raises(SystemExit) as error:
            report.main()
        assert error.value.code == 2 and previous.read_text() == bad
    saved = dict(schema="skarve_sota_summary_v1", host_info=dict(
        skarve_git_sha="abc123", host={"cpu_model": "local"}, competitor_versions={}),
        correctness=verified("skarve-skv"), workloads={})
    previous.write_text(json.dumps(saved))
    assert report.main() == 0
    assert seen == [saved]
