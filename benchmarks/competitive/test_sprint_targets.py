"""Protect the profiling list against changes in scope or denominator."""
import csv
import io
import unittest

from inference import LOW
from recheck import CANDIDATE, inputs
from sprint_targets import csv_text, independent, profile, REUSE
from study import RELEASE


class SprintTargets(unittest.TestCase):
    def test_exact_threshold_and_row_references(self):
        series = inputs(RELEASE / "public/http", "http", CANDIDATE)
        data = dict(series=series, decisions=[])
        rows, _, _, _ = independent(data)
        from tradeoffs import external
        evidence = list(external(data))
        self.assertEqual(len(rows), sum(p["n"] > 0 and p["ratio"] < LOW for p in evidence))
        self.assertTrue(rows)
        for record in csv.DictReader(io.StringIO(csv_text(rows))):
            pair = evidence[int(record["record"]) - 1]
            for key in ("case", "target", "rival", "series"):
                self.assertEqual(record[key], pair[key])
            self.assertEqual(float(record["ratio"]), pair["ratio"])
            self.assertEqual(record["over_5pct_less_time"], str(pair["ratio"] < .95))

    def test_only_selected_stage_counts(self):
        series = inputs(RELEASE / "public/http", "http", CANDIDATE)
        for report in series:
            for pair in report["pairs"]:
                pair["stage"] = "primary"
        rows, _, _, _ = independent(dict(series=series, decisions=[]))
        self.assertFalse(rows)

    def test_stencil_takes_priority_over_geometry(self):
        row = dict(case="admin", cpus=4, target="skarve", rival="geohalo-ram",
                   clock="main", boundary="warm-files")
        self.assertEqual(profile(row, {("admin", 4, "skarve"): {}})[0], REUSE)
