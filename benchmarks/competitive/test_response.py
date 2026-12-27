"""Keep opening, individual query latency and the end-to-end session distinct."""
from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest

from agreement import ROOT
from evidence import analyze, expected_order, read_json, rows, summarize, validate
from response import ENGINES, SEQUENCES, inspect, results, verify

FOLDER = ROOT / "data/diagnostic/diag-delivery"


class ResponseTest(unittest.TestCase):
    def setUp(self):
        self.meta = read_json(FOLDER / "host.json")
        self.diag = list(rows(FOLDER / "trials.jsonl"))

    def full(self):
        meta = dict(self.meta, stage="secondary", cpus=[1, 4], cpu_ids=[0, 1, 2, 3], pairs=13)
        for key in ("indexes", "prefixes"):
            meta[key] = {str(n)+k[1:]: v for k, v in self.meta[key].items() for n in (1, 4)}
        return meta

    def test_recorded_diagnostic_all_ids_in_order(self):
        self.assertEqual(len(self.diag), 24)
        self.assertEqual(self.meta["stage"], "diagnostic")
        for seq in SEQUENCES:
            subset = [r for r in self.diag if r["workload"] == seq]
            self.assertEqual([r["engine"] for r in subset], expected_order(self.meta, seq, 1, 0))
            for r in subset:
                self.assertEqual(r["status"], "ok")
                self.assertEqual(r["check"]["slots"], 25)
                self.assertTrue(r["check"]["valid"])
                self.assertIsNone(inspect(r))

    def test_no_hidden_or_invalid_clock(self):
        item = self.diag[0]
        for diff in (dict(open_inputs_after=1), dict(delivery_ms=[0]*25), dict(opened_ms=0),
                     dict(opened_ms=item["delivery_ms"][0]), dict(query_ms=[float("nan")]*25),
                     dict(ms=item["delivery_ms"][-1] - .001), dict(query_ms=item["query_ms"][1:]),
                     dict(setup_rss_mib=False), dict(delivery_ms=[item["ms"]]*25)):
            self.assertIsNotNone(inspect(dict(item, **diff)))

    def test_both_budgets_and_all_twelve_modes(self):
        verify(self.full())
        for diff in (dict(cpus=[1]), dict(cases=["visit"]), dict(engines=ENGINES[:-1]),
                     dict(indexes={}), dict(prefixes={}), dict(pairs=1), dict(boundary="warm-files")):
            self.assertRaises(ValueError, validate, dict(self.full(), **diff))

    def fixture(self):
        # Repeat diagnostic data only in the temporary unit-test ledger.
        meta = self.full()
        for row in self.diag:
            for n in meta["cpus"]:
                for rep in range(14):
                    order = expected_order(meta, row["workload"], n, rep)
                    yield dict(deepcopy(row), rep=rep, order=order.index(row["engine"]),
                               stage="secondary", cpus=n, planned=13,
                               assigned_cpus=meta["cpu_ids"][:n], observed_cpus=meta["cpu_ids"][:n])

    def test_incomplete_or_out_of_order_session_cannot_qualify(self):
        meta = self.full()
        trials = [r for r in self.fixture()
                  if (r["workload"], r["cpus"], r["engine"]) == ("visit", 1, "terrio-lazy")]

        def summary(records):
            return summarize("test", meta, "visit", 1, "terrio-lazy", records)[0]

        cell = summary(trials)
        self.assertTrue(cell["eligible"])
        self.assertEqual(cell["first_ms"], trials[1]["query_ms"][0])
        self.assertEqual(cell["first_total_ms"], trials[1]["delivery_ms"][0])
        self.assertEqual(cell["opened_ms"], trials[1]["opened_ms"])
        self.assertGreater(cell["ms"], cell["first_total_ms"])
        self.assertFalse(summary(trials[:-1])["eligible"])
        for diff in (dict(order=99), dict(observed_cpus=[1]), dict(delivery_ms=[1]*25)):
            broken = deepcopy(trials)
            broken[2].update(diff)
            self.assertFalse(summary(broken)["eligible"])

    def test_all_prefixes_match_complete_eligible_sessions(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder/"host.json").write_text(json.dumps(self.full()))
            (folder/"trials.jsonl").write_text("".join(json.dumps(r)+"\n" for r in self.fixture()))
            report = analyze(folder)
            self.assertEqual(len(report["cells"]), 2*2*12)
            self.assertEqual(len(report["pairs"]), 2*2*(9*3+3))
            entries = list(results(folder))
            self.assertEqual(len(entries), 2*2*3*11*25)
            self.assertTrue(all(r["n"] == 13 for r in entries))
            first = next(r for r in entries if r["calls"] == 1)
            cell = next(c for c in report["cells"] if (c["case"], c["cpus"], c["engine"]) ==
                        (first["case"], first["cpus"], first["target"]))
            self.assertEqual(first["target_ms"], cell["first_total_ms"])
