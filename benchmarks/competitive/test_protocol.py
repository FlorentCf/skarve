"""Use python -m unittest discover -s benchmarks/competitive in the locked study environment."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import numpy as np
import shapely as sh

from agreement import Check, REG
from oracle import aggregate, coverage, lower_median
from run import evaluate
from worker import coverage_mean, peak_mib, kept_open


class Geometry(unittest.TestCase):
    def test_planar_coverage_mean(self):
        rows = [dict(b1_sum=5., b1_count=.25, b2_sum=None, b2_count=0.)]
        result, = coverage_mean(rows, 2)
        self.assertEqual(result["b1_mean"], 20.)
        self.assertIsNone(result["b2_mean"])
        self.assertEqual(coverage_mean([dict(sum=0., count=1.)], 1)[0]["mean"], 0.)

    def test_partial_cells_holes_thin_parts(self):
        big = sh.box(0.5, 0.125, 68.5, 68.5)
        ring = big.difference(sh.box(12, 14, 33, 37))
        spike = sh.box(69.25, 30, 69.25 + 2**-20, 33)
        shape = sh.MultiPolygon([ring, spike])
        for block in (16, 32, 127):
            window, mass = coverage(shape, 72, 72, block=block)
            self.assertAlmostEqual(mass.sum(), 68 * 68.375 - 21 * 23 + 3 * 2**-20)
            self.assertEqual(mass[0, 0], 0.5 * 0.875)
            self.assertEqual(mass[16, 14], 0)
            self.assertEqual(mass[31, 69], 2**-20)
            self.assertEqual(window.width, 70)
            self.assertEqual(window.height, 69)

    def test_clipping_and_boundary_touches(self):
        self.assertEqual(coverage(sh.box(3, 0, 5, 1), 3, 1), (None, None))
        _, mass = coverage(sh.Polygon([(-1, -2), (3, 2), (-1, 2)]), 3, 3)
        np.testing.assert_array_equal(mass, [[1, .5, 0], [1, 1, .5]])

    def test_agrees_with_unprepared_individual_cell_intersections(self):
        polygon = sh.Point(4.5, 10.1).buffer(10.8).difference(sh.Point(5.2, 8).buffer(3.21))
        _, tiled = coverage(polygon, 18, 19, block=4)
        brute = [[polygon.intersection(sh.box(x, y, x+1, y+1)).area
                  for x in range(tiled.shape[1])] for y in range(tiled.shape[0])]
        np.testing.assert_allclose(tiled, brute, atol=1e-14, rtol=0)

    def test_mask_and_accurate_sum(self):
        v = np.ma.array([1e16, 9.0, 2.0, -1e16], mask=[False, True, False, False])
        w = np.array([1., .8, .25, 1.])
        out = aggregate(v, w, True)
        self.assertEqual(out["sum"], 0.5)
        self.assertEqual(out["count"], 2.25)
        self.assertEqual(out["median"], 2)
        empty = aggregate(np.ma.masked_all(1), np.array([1.]), True)
        self.assertEqual(empty, dict(sum=0, count=0, mean=None, min=None, max=None, median=None))

    def test_rank_is_lower_not_interpolated(self):
        v = np.array([10, 4], dtype=float)
        self.assertEqual(lower_median(v, np.array([1., 1.])), 4)
        self.assertEqual(lower_median(v, np.array([1., np.nextafter(1., 0.)])), 10)


class Eligibility(unittest.TestCase):
    def test_peak_ignores_pre_exec_high_water(self):
        with patch("worker.Path.read_text", return_value="VmPeak:  4096000 kB\nVmHWM:\t  65536 kB\n"):
            self.assertEqual(peak_mib(), 64)

    def setUp(self):
        ref = dict(a=[dict(count=1., sum=5., max=5.)], b=[dict(count=0., sum=0., max=None)])
        with tempfile.TemporaryDirectory() as d:
            path = Path(d)/"ref.json"
            path.write_text(json.dumps(ref))
            self.check = Check(path, ["sum", "count", "max"])
        self.valid = dict(ids=["b","a"], columns=[[None, 5.], [0., 1.], [None, 5.]])

    def test_reorder_and_empty(self):
        self.assertTrue(self.check.check(self.valid)["valid"])
        self.valid["columns"][0][0] = 0
        self.assertTrue(self.check.check(self.valid)["valid"])
        self.valid["columns"][0][0] = 9
        self.assertFalse(self.check.check(self.valid)["valid"])

    def test_schema_errors(self):
        for table in (None, {}, {"ids": [1,2]}, {**self.valid, "ids": ["a","a"]},
                      {**self.valid, "columns": [[None]]}, {**self.valid, "ids": ["a","b"]}):
            self.assertFalse(self.check.check(table)["valid"])
        for bad in (None, False, float("inf"), float("nan"), "5", 5.000051):
            self.valid["columns"][0][1] = bad
            self.assertFalse(self.check.check(self.valid)["valid"])

    def test_exact_extrema_and_support_masks(self):
        self.valid["columns"][0][1] = 5.000049
        self.assertTrue(self.check.check(self.valid)["valid"])
        self.assertEqual(self.check.check(self.valid)["tighter"], 1)
        self.valid["columns"][2][1] += 1e-10
        self.assertFalse(self.check.check(self.valid)["valid"])
        self.valid["columns"][2][1] = 5
        self.valid["columns"][1][0] = 1e-12
        self.assertFalse(self.check.check(self.valid)["valid"])

    def test_clocks(self):
        for kind, elapsed in (("cold", 32), ("warm-files", 1)):
            row = evaluate(dict(ok=True, table=self.valid, ms=1, client_ms=32, open_inputs_after=0), self.check, kind)
            self.assertEqual(row["time_ms"], elapsed)
            self.assertEqual(row["status"], "ok")
            self.assertNotIn("table", row)
        for t in (0, None, False, float("inf"), float("nan")):
            row = evaluate(dict(ok=True, table=self.valid, ms=t, client_ms=32), self.check, "warm-files")
            self.assertEqual(row["status"], "failed")

    def test_file_boundaries(self):
        table = dict(ok=True, table=self.valid, ms=1, client_ms=32, open_inputs_after=1)
        self.assertEqual(evaluate(dict(table), self.check, "warm-files")["status"], "invalid")
        self.assertEqual(evaluate(dict(table), self.check, "default")["status"], "ok")
        if Path("/proc/self/fd").is_dir():
            with tempfile.NamedTemporaryFile() as f:
                self.assertEqual(kept_open({"raster": f.name}), 1)
            self.assertEqual(kept_open({"raster": f.name}), 0)

    def test_slots(self):
        plan = REG["primary"]
        k = len(plan["targets"]) * len(plan["comparators"]) + 1
        self.assertEqual(k * len(plan["workloads"]) * len(plan["cpu_budgets"]), plan["family_size"])


if __name__ == "__main__":
    unittest.main()
