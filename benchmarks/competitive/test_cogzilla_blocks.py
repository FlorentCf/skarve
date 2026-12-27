"""Block limits, masking, native-resolution geometry and ordered band batches."""
from types import SimpleNamespace
import unittest

from agreement import ROOT
from cogzilla_blocks import CAP, combine, pieces, plan
from evidence import access_issue, read_json, rows
from satellite import CALLS, ENGINES, IMAGES, verify


class SatelliteChecks(unittest.TestCase):
    def test_gate_requires_exact_schedule_and_cpu_and_block_records(self):
        path = ROOT / "data/diagnostic/diag-satellite"
        host = read_json(path / "host.json")
        indexes = {f"{cpu}/{name}.tif.skv": "a" * 64
                   for cpu in [1, 4] for name in ("landsat", "fragments", "stress")}
        full = dict(host, engines=ENGINES, cpus=[1, 4], stage="secondary", pairs=13, indexes=indexes)
        verify(full)
        for key, value in (("engines", ENGINES[:-1]), ("indexes", {}), ("pairs", 12)):
            self.assertRaises(ValueError, verify, {**full, key: value})
        row = next(r for r in rows(path / "trials.jsonl") if r["engine"] == "cogzilla-blocks")
        self.assertIsNone(access_issue(host, row))
        for key, value in (("source_windows", None), ("zonal_calls", 1), ("observed_cpus", [13])):
            self.assertIsNotNone(access_issue(host, {**row, key: value}))

    def test_strips_and_tiles(self):
        for layout, sizes in [
            ((1, 1060, 4, False, 1128, 1), (1, 512, 4)),
            ((26, 34, 4, True, 32, 32), (15, 34, 1)),
            ((6, 6, 20, True, 256, 256), (6, 6, 14)),
        ]:
            with self.subTest(layout=layout):
                self.assertEqual(plan(*layout), sizes)
                dx, dy, nb = sizes
                self.assertLessEqual(dx * dy * (nb if layout[3] else 1), CAP)
        self.assertRaises(ValueError, plan, 1, 1, 1, False, 5000, 10)
        self.assertRaises(ValueError, plan, 0, 1, 1, False, 1, 1)

    def test_pixel_disjoint_coverage_with_holes_and_offset(self):
        import shapely
        from rasterio.transform import from_origin

        grid = SimpleNamespace(transform=from_origin(0, 2000, 1, 1), width=1900, height=2000,
                               block_shapes=[(32, 32)] * 4, profile={"interleave": "band"}, count=4)
        shape = shapely.box(91.25, 849.5, 879.75, 1908.125).difference(shapely.box(405, 990, 777, 1104))
        result = list(pieces(shape, grid))
        self.assertEqual(len(result), 2)
        self.assertEqual(sum(p.area for p, _ in result), shape.area)
        self.assertTrue(shape.equals(shapely.union_all([p for p, _ in result])))
        for p, batches in result:
            self.assertEqual(batches, [[1], [2], [3], [4]])
            self.assertIn(544, p.bounds)

    def test_band_split_is_complete_and_in_order(self):
        import shapely
        from rasterio.transform import from_origin

        grid = SimpleNamespace(transform=from_origin(0, 4096, 1, 1), width=4096, height=4096,
                               block_shapes=[(256, 256)] * 20, profile={"interleave": "band"}, count=20)
        shape = shapely.box(1519, 1504, 2682, 2667)
        (part, batches), = pieces(shape, grid)
        self.assertTrue(part.equals(shape))
        self.assertEqual(batches, [list(range(1, 15)), list(range(15, 21))])
        self.assertRaises(ValueError, list, pieces(shapely.box(-10, 0, 1, 1), grid))

    def test_weights_and_empty_pieces(self):
        fields = ["sum", "count", "mean", "min", "max"]
        empty = dict(count=0, sum=None, min=None, max=None)
        active = [dict(count=0.25, sum=1, min=4, max=4), dict(count=2, sum=7, min=1, max=6)]
        self.assertEqual(combine([empty] + active, fields), [8, 2.25, 8 / 2.25, 1, 6])
        self.assertEqual(combine([empty], fields), [0, 0, None, None, None])
        self.assertEqual(combine([empty] + active, ["sum"]), [8])
        self.assertRaises(ValueError, combine, active, ["median"])

    def test_real_gate_including_all_twenty_bands(self):
        path = ROOT / "data/diagnostic/diag-satellite"
        host = read_json(path / "host.json")
        self.assertEqual((host["stage"], host["pairs"]), ("diagnostic", 0))
        trials = list(rows(path / "trials.jsonl"))
        self.assertEqual(len(trials), 6)
        for case, blocks in zip(IMAGES, (1060, 3536, 720), strict=True):
            original, = [r for r in trials if r["workload"] == case and r["engine"] == "cogzilla"]
            self.assertFalse(original["ok"])
            self.assertIn(f"{blocks} source blocks", original["error"])
            split, = [r for r in trials if r["workload"] == case and r["engine"] == "cogzilla-blocks"]
            self.assertTrue(split["ok"] and split["check"]["valid"])
            self.assertEqual(split["open_inputs_after"], 0)
            self.assertEqual(split["check"]["slots"], 20)
            self.assertLess(split["check"]["max_scaled"], 4e-15)
            self.assertEqual((split["source_windows"], split["zonal_calls"]), CALLS[case])
