"""Agreement checks and paired scheduling of benchmarks/many-zones/compare.py."""

import json
from pathlib import Path
import sys

import numpy as np
import pytest


@pytest.fixture
def many(monkeypatch, tmp_path):
    monkeypatch.syspath_prepend(str(Path(__file__).resolve().parents[1] / "benchmarks" / "many-zones"))
    import compare

    monkeypatch.setattr(compare, "ZONES", {"small": (2, 1)})
    monkeypatch.setattr(compare.shutil, "which", lambda _: None)
    monkeypatch.setattr(compare, "versions", lambda *_: [])
    monkeypatch.setattr(sys, "argv", ["compare.py", str(tmp_path / "work")])
    return compare


@pytest.mark.parametrize("bad", [
    [[1.0]], [[1.0, 1.0]], [[1.0], [1.0], [1.0]], [[np.inf], [1.0]], [[np.nan], [1.0]],
])
def test_invalid_answers_cannot_agree(many, bad):
    good = np.ones((2, 1))
    for a, b in ((good, np.asarray(bad)), (np.asarray(bad), good)):
        with pytest.raises(ValueError):
            many.difference(a, b)
    same = np.array([[1.0], [np.nan]])
    assert many.difference(same, same) == 0


@pytest.mark.parametrize("args", [
    ["--rounds", "0"], ["--sets", "other"], ["--sets", "small,small"],
    ["--only", "nothing"], ["--statistics", ""], ["--statistics", "sum,sum"],
])
def test_options_checked_before_creating_data(many, tmp_path, monkeypatch, args):
    monkeypatch.setattr(many, "make_raster", lambda _: pytest.fail("tried to write a large raster"))
    sys.argv += ["--sets", "small", *args]
    with pytest.raises(SystemExit) as error:
        many.main()
    assert error.value.code == 2 and not (tmp_path / "work").exists()


def fake_inputs(monkeypatch, many, runner):
    monkeypatch.setattr(many, "make_raster", lambda p: p.touch())
    monkeypatch.setattr(many, "make_zones", lambda p, *_: p.touch())
    monkeypatch.setattr(many, "run_function", runner)
    monkeypatch.setattr(many.importlib.util, "find_spec", lambda _: True)
    sys.argv += ["--sets", "small", "--rounds", "7", "--statistics", "median"]


def test_paired_rounds_keep_all_timings_and_separate_median_rules(many, monkeypatch, capsys):
    count = dict.fromkeys(many.FUNCTIONS, 0)

    def fake(name, *_):
        count[name] += 1
        value = 2 if name.startswith("skarve") else 2.5
        return {"seconds": count[name], "memory": None}, np.array([[value], [np.nan]])

    fake_inputs(monkeypatch, many, fake)
    many.main()
    out, err = capsys.readouterr()
    assert "interpolated" in out and "inverted" in out
    assert out.count("4.00") == len(count)
    assert "n/a" in out
    events = [json.loads(line) for line in err.splitlines()]
    assert len(events) == len(count) * 7
    orders = set()
    for i in range(1, 8):
        batch = [event for event in events if event["round"] == i]
        assert all(event["seconds"] == i and event["difference"] == 0 for event in batch)
        order = tuple(event["program"] for event in batch)
        assert sorted(order) == sorted(count)
        orders.add(order)
    assert len(orders) > 1


@pytest.mark.parametrize("wrong", [np.array([[1.0]]), np.full((2, 1), np.nan), np.full((2, 1), np.inf)])
def test_bad_first_answer_cannot_be_a_reference(many, monkeypatch, wrong):
    fake_inputs(monkeypatch, many, lambda *_: ({"seconds": 1, "memory": 0}, wrong))
    with pytest.raises(ValueError):
        many.main()


def test_wrong_answers_prevent_comparison_but_keep_their_timings(many, monkeypatch, capsys):
    results = iter([1.0, 1.0, 1.0, 10.0])

    def fake(*_):
        return {"seconds": 8, "memory": 1}, np.full((2, 1), next(results))

    fake_inputs(monkeypatch, many, fake)
    with pytest.raises(ValueError, match="disagree"):
        many.main()
    out, err = capsys.readouterr()
    assert not out
    last = json.loads(err.splitlines()[-1])
    assert last["seconds"] == 8 and last["difference"] == 9
    assert "tolerance" in last["error"]
