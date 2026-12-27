"""Audit FID coverage, result assembly, granted resources and the recorded adapters."""
from copy import deepcopy
import unittest

from agreement import CASES, ROOT
from batch_readers import BATCHES, COUNT, ENGINES, POOLED, inspect, verify
from evidence import read_json, rows
from pool_reader import bounds, join

FOLDER = ROOT / "data/diagnostic/diag-pools"


class PoolTest(unittest.TestCase):
    def test_partition_covers_nondivisible_and_even_batches_once(self):
        for size in (4, 17, 103, *(CASES[k]["count"] for k in BATCHES)):
            ids = []
            fragments = []
            for part in range(COUNT):
                start, end = bounds(size, part)
                group = list(range(start, end + 1))
                ids.extend(group)
                fragments.append((size, [str(i) for i in group], group))
            self.assertEqual(ids, list(range(1, size + 1)))
            self.assertEqual(join(fragments), (list(map(str, ids)), [ids], []))
        self.assertRaises(ValueError, join, fragments[:-1])
        self.assertRaises(ValueError, join, [*fragments[:-1], (0, [], [])])
        self.assertRaises(ValueError, bounds, 0, 0)
        self.assertRaises(ValueError, bounds, 7, 4)

    def test_cpu_and_memory_and_cache_receipts(self):
        raw = next(r for r in rows(FOLDER / "trials.jsonl") if r["engine"].endswith("-processes"))
        self.assertIsNone(inspect(raw))
        for field in ("child_cpu_ms", "child_affinity", "pool_upper_mib", "pool_start_ms",
                      "child_logical_read", "coordinator_physical_read", "open_inputs_after"):
            with self.subTest(field=field):
                item = deepcopy(raw)
                del item[field]
                self.assertIsNotNone(inspect(item))
        for override in [dict(child_affinity=[99]), dict(child_peaks_mib=[1]), dict(pool_size=2),
                         dict(open_inputs_after=1), dict(cpu_ms=-1), dict(child_cpu_ms=0)]:
            self.assertIsNotNone(inspect(dict(raw, **override)))

    def test_every_untimed_adapter_returns_the_oracle_table(self):
        meta = read_json(FOLDER / "host.json")
        self.assertEqual((meta["stage"], meta["pairs"]), ("diagnostic", 0))
        got = list(rows(FOLDER / "trials.jsonl"))
        self.assertEqual(len(got), len(POOLED) * len(BATCHES))
        self.assertEqual({(r["workload"],r["engine"]) for r in got},
                         {(k,e) for k in BATCHES for e in POOLED})
        for row in got:
            self.assertEqual(row["rep"], 0)
            self.assertEqual(row["status"], "ok")
            self.assertTrue(row["check"]["valid"])
            self.assertEqual(row["check"]["slots"], CASES[row["workload"]]["count"])
            self.assertIsNone(inspect(row))

    def test_plan_rejects_smaller_or_changed_rosters_and_budgets(self):
        meta = read_json(FOLDER / "host.json")
        indexes = {f"4/{CASES[k]['raster']}.skv": "a" * 64 for k in BATCHES}
        full = dict(meta, stage="secondary", pairs=13, cpus=[4], engines=ENGINES, indexes=indexes)
        verify(full)
        for override in (dict(engines=POOLED), dict(cpus=[1, 4]), dict(indexes={}), dict(cache_mib=512)):
            self.assertRaises(ValueError, verify, dict(full, **override))
