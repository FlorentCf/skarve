from fractions import Fraction
import json
import math
from pathlib import Path
import random
import tempfile
import unittest

from agreement import Check
from evidence import COGZILLA_RANKS, definition
from percentiles import DESIGN, RECEIPT, ROSTER, SCRIPTS, verify
from rank_oracle import COLUMNS, inverted


class RankTests(unittest.TestCase):
    def test_exact_ties_and_slivers(self):
        row, gap = inverted([2,10,20,30], [.25]*4)
        self.assertEqual([row[k] for k in COLUMNS],[2,10,20,30])
        self.assertEqual(gap, 0)
        row, _ = inverted([20,1,1], [1,.5,.5])
        self.assertEqual(row["p50"],1)
        row, _ = inverted([20,1,1], [1,.5,math.nextafter(.5,0)])
        self.assertEqual(row["p50"],20)
        row, gap = inverted([],[])
        self.assertTrue(all(row[k] is None for k in COLUMNS))
        self.assertIsNone(gap)
        self.assertEqual(inverted([1,2], [1,5e-324])[0]["p95"],1)
        with self.assertRaises(ValueError):
            inverted([1], [0])
        with self.assertRaises(ValueError):
            inverted([1,2], [1])

    def test_random_fraction_mass(self):
        rng = random.Random(1999)
        for n in range(1,100):
            x = [rng.randint(-5,5) for i in range(n)]
            w = [rng.uniform(.001,1) for i in range(n)]
            row, _ = inverted(x,w)
            samples = sorted(zip(x,map(Fraction,w)))
            total = sum(v for _,v in samples)
            for k in COLUMNS:
                goal = total*int(k[1:])/100
                self.assertLess(sum(m for item,m in samples if item < row[k]),goal)
                self.assertGreaterEqual(sum(m for item,m in samples if item <= row[k]),goal)

    def test_distinct_answer_within_tolerance_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            file = Path(tmp)/"answer.json"
            file.write_text('{"z":[{"count":1,"p95":10}]}')
            gate = Check(file, ["p95"])
            self.assertTrue(gate.check(dict(ids=["z"], columns=[[10]]))["valid"])
            self.assertFalse(gate.check(dict(ids=["z"], columns=[[10.000000000001]]))["valid"])

    def test_plan_and_area_rule(self):
        info = json.loads(RECEIPT.read_bytes())
        meta = dict(category="percentiles",cases=list(DESIGN),engines=ROSTER,cpus=[1,4],
                    boundary="warm-files",stage="secondary",cache_mib=128,
                    scripts=dict.fromkeys(SCRIPTS),reference={k:v["sha256"] for k,v in info["cases"].items()})
        verify(meta)
        self.assertEqual(sum(v["rows"] for v in info["cases"].values()),6836)
        self.assertEqual(definition("ranks","cogzilla"), COGZILLA_RANKS)
        self.assertEqual(definition("three","cogzilla"), "Planar fractional")
        for change in (dict(cpus=[4]),dict(engines=ROSTER[:-1]),dict(reference={}),dict(scripts={})):
            with self.assertRaises(ValueError):
                verify({**meta,**change})

    def test_custom_numpy_reduction(self):
        try:
            import numpy  # noqa: F401
        except ModuleNotFoundError:
            self.skipTest("Requires benchmark NumPy")
        from rank_api import lower_ranks
        self.assertEqual(lower_ranks([4,1,5,0],[.5,.5,.5,.5]),[0,1,4,5])
        self.assertEqual(lower_ranks([2,4,6],[1,0,1]),[2,2,6,6])
        self.assertEqual(lower_ranks([],[]),(None,)*4)
        with self.assertRaises(ValueError):
            lower_ranks([6],[float("inf")])
        with self.assertRaises(ValueError):
            lower_ranks([4,1],[1])


if __name__ == "__main__":
    unittest.main()
