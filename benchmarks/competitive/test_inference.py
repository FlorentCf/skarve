"""Numerical and plan-integrity tests. No benchmark results are test fixtures."""
from copy import deepcopy
from fractions import Fraction
import unittest

from evidence import contrast, definition, expected_order, summarize, validate
from definitions import rank_points
from inference import HIGH, LOW, bounds, crossover, decision, first_cheaper, index, paired, triggered


class Intervals(unittest.TestCase):
    def test_weighted_rank_definitions(self):
        self.assertEqual(rank_points([1,3,7,9],[1]*4,.5), (3,5))
        self.assertEqual(rank_points([1,1,1,9],[1]*4,.5), (1,5))
        self.assertEqual(rank_points([1,2,9],[2,1,1],.5), (1,1.8))
        self.assertEqual(rank_points([],[],.25), (None,None))
        self.assertEqual(rank_points([3],[.5],.25), (3,3))
        self.assertEqual(rank_points([4,8],[.45,.5],1), (8,8))
        self.assertRaises(ValueError,rank_points,[4],[0],.5)
        self.assertRaises(ValueError,rank_points,[4],[1],1.1)
    def test_registered_interval_ranks(self):
        self.assertEqual(index(5), 0)
        self.assertEqual(index(6), 1)
        self.assertEqual(index(13), 3)
        self.assertEqual(index(21), 6)
        self.assertEqual(index(21, Fraction(25, 1000*306)), 2)
        self.assertEqual(index(31, Fraction(25, 1000*306)), 5)
        self.assertEqual(bounds([1] * 5), None)
        self.assertEqual(bounds(range(6)), [0,5])
        self.assertEqual(bounds(range(21)), [5,15])

    def test_decisions(self):
        for interval in (None, [.9,1.3], [HIGH,HIGH+.01], [LOW-.01,LOW]):
            self.assertEqual(decision(interval), "inconclusive")
        self.assertEqual(decision([LOW,HIGH]), "equivalent")
        self.assertEqual(decision([1.051,2]), "win")
        self.assertEqual(decision([.5,.95]), "loss")
        self.assertRaises(ValueError, decision, [1.1,1.0])

    def test_matched_not_marginal(self):
        a = dict(enumerate([1.,10.,20.]*7,1))
        b = dict(enumerate([10.,20.,1.]*7,1))
        ans = paired(a,b,"primary",21)
        self.assertEqual(ans["ratio"], 2)
        self.assertEqual(ans["verdict"], "inconclusive")
        self.assertEqual(ans["simultaneous"], [0.05,10])
        self.assertEqual(paired(a,a,"primary",21)["verdict"],"equivalent")
        self.assertEqual(paired(a,a,"secondary",21)["verdict"],"descriptive")
        self.assertRaises(ValueError, paired, a, b, "confirmation", 21)
        for missing in (dict(list(b.items())[1:]),{**b, 1:float("inf")},{**b, 1:0},{**b, 21:True}):
            self.assertEqual(paired(a,missing,"primary",21)["verdict"],"excluded")

    def test_confirmation_only_for_unresolved_close_pairs(self):
        r = dict(stage="primary", cpus=4, case="retail", verdict="inconclusive", ratio=.8)
        self.assertTrue(triggered(r))
        self.assertTrue(triggered({**r,"ratio":1.25}))
        for invalid in [dict(cpus=1),dict(case="admin"),dict(ratio=1.25001),dict(stage="confirmation"),
                        dict(verdict="loss"),dict(verdict="win"),dict(verdict="excluded"),dict(verdict="equivalent")]:
            self.assertFalse(triggered({**r,**invalid}))

    def test_costs(self):
        self.assertEqual(first_cheaper(.3,.2,.3), 4)
        self.assertEqual(first_cheaper(0,1,1.1), 1)
        self.assertEqual(first_cheaper(10,1,4), 4)
        self.assertIsNone(first_cheaper(3,5,4))
        self.assertIsNone(first_cheaper(3,5,5))
        self.assertRaises(ValueError, first_cheaper,3,5,float("nan"))
        r = crossover([4,3,5], {1:1,2:2,3:1}, {1:3,2:4,3:3})
        self.assertEqual(r["first"],3)
        self.assertEqual(r["first_observed"],3)
        self.assertEqual(r["saving_at_n"],2)


class RawRecords(unittest.TestCase):
    def test_pilot_cannot_reenter(self):
        digest = "37d2b0a4fc0b65b82ef8befbb8866f528ddb22e587792e63fef8b7e53f005807"
        with self.assertRaisesRegex(ValueError, "Quarantined"):
            validate({"scripts":{"worker.py":digest}})

    def setUp(self):
        self.meta = dict(pairs=21,stage="primary",boundary="warm-files",engines=["skarve","other"])
        self.samples = []
        for i in range(22):
            order = expected_order(self.meta, "three", 4, i)
            self.samples.append(dict(order=order.index("skarve"),rep=i,status="ok",ok=True,ms=5,time_ms=5,
                                     planned=21,client_ms=8,stage="primary",boundary="warm-files",
                                     open_inputs_after=0,
                                     check=dict(valid=True, mismatches=0, null_mismatches=0, slots=1, max_abs=0,
                                                max_scaled=0,answer_sha256="digest", tighter=0)))

    def aggregate(self, r):
        return summarize("test",self.meta,"three",4,"skarve",r)

    def test_complete(self):
        summary, times = self.aggregate(self.samples)
        self.assertTrue(summary["eligible"])
        self.assertEqual(summary["completed"],21)
        self.assertEqual(summary["throughput"],200)
        self.assertEqual(list(times),list(range(1,22)))

    def test_definitions_even_when_values_match(self):
        self.assertEqual(definition("landsat","terra"),"Ellipsoidal cell fraction")
        self.assertEqual(definition("landsat","terra-latest"),"Planar fractional")
        self.assertEqual(definition("three","terra-latest"),"Ellipsoidal cell fraction")
        for key in ["terra-grid","terra-latest-grid","exact-feature","terrio","cogzilla"]:
            self.assertEqual(definition("three",key),"Planar fractional")
        for key in ["exact-feature","exact-raster","terrio","exactextractr"]:
            self.assertEqual(definition("ranks",key),"Interpolated weighted median")
        trial = dict(self.meta, engines=["terra","other"])
        cell,times = summarize("test",trial,"three",4,"terra",self.samples)
        self.assertFalse(cell["eligible"])
        self.assertEqual(cell["status"],"different definition")
        self.assertEqual(cell["completed"],21)
        self.assertFalse(times)

    def test_bad_evidence_does_not_get_a_verdict(self):
        cases = [self.samples[1:], self.samples[:-1], self.samples+[self.samples[0]], []]
        for field, value in (("order",-1), ("open_inputs_after",1), ("ms",0.), ("ms",None),
                             ("check",{}), ("status","timeout"), ("ok",False), ("time_ms",True)):
            altered = deepcopy(self.samples)
            altered[0][field] = value
            cases.append(altered)
        for records in cases:
            good = self.aggregate(self.samples)
            bad = self.aggregate(records)
            self.assertFalse(bad[0]["eligible"])
            self.assertFalse(bad[1])
            self.assertEqual(contrast(good,bad,"primary")["verdict"],"excluded")


if __name__ == "__main__":
    unittest.main()
