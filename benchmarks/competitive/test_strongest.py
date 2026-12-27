"""Selection-safe summaries of a fixed family of paired median contrasts."""
from itertools import product
import unittest

from inference import PLAN
from strongest import smallest, strongest


def pair_row(key,lo,value,hi,stage="primary"):
    return dict(rival=key,verdict="inconclusive",stage=stage,n=21 if stage=="primary" else 31,
                conflict=False,ratio=value,simultaneous=[lo,hi])


class StrongestTests(unittest.TestCase):
    def test_endpoints_may_come_from_different_rivals(self):
        tests = [pair_row("a",.8,.85,1.3),pair_row("b",.45,.95,1.5),
                 pair_row("c",.86,.94,1,"confirmation"),pair_row("d",1.01,2,4)]
        result = smallest(tests)
        self.assertEqual(result["simultaneous"],[.45,1])
        self.assertEqual(result["minimum_at"],["a"])
        self.assertEqual(result["possible"],["a","b","c"])
        self.assertEqual(result["confirmation"],["c"])
        self.assertEqual(result["lower_at"],["b"])
        self.assertEqual(result["upper_at"],["c"])
        for coordinates in product(*[(t["ratio"],*t["simultaneous"]) for t in tests]):
            self.assertTrue(.45 <= min(coordinates) <= 1)

    def test_inclusion_and_boundaries(self):
        a,b = pair_row("a",.8,1,1),pair_row("b",1,1,3)
        absent = dict(rival="unsupported",verdict="excluded")
        result = smallest([a,b,absent])
        self.assertEqual(result["possible"],["a","b"])
        self.assertEqual(result["minimum_at"],["a","b"])
        self.assertEqual(result["eligible"],2)
        self.assertEqual(result["excluded"],["unsupported"])
        self.assertIsNone(smallest([absent])["ratio"])
        with self.assertRaises(ValueError):
            smallest([a,b,a])
        with self.assertRaises(ValueError):
            smallest([a,dict(b,ratio=10)])

    def test_full_roster_excludes_internal_comparison(self):
        rows = [dict(pair_row(r,.85,1.1,1.4),case=w,cpus=n,target=t)
                for w,n,t,r in product(PLAN["workloads"],PLAN["cpu_budgets"],
                                        PLAN["targets"],PLAN["comparators"])]
        rows += [dict(p,rival="skarve",ratio=.51,simultaneous=[.1,.8])
                 for p in rows if p["target"]=="skarve-skv" and p["rival"]==PLAN["comparators"][0]]
        self.assertEqual(len(rows),306)
        summary = strongest(rows)
        self.assertEqual(len(summary),36)
        self.assertTrue(all(g["eligible"]==8 and g["ratio"]==1.1 for g in summary))
        with self.assertRaises(ValueError):
            strongest(rows[1:])
        self.assertFalse(strongest([]))
