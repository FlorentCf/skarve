from copy import deepcopy
import unittest

from agreement import ROOT
import probe_review
import public_ledger
from reproduce import CANDIDATE


class PublicProbes(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw=public_ledger.baseline()
        cls.base=probe_review.analyze(ROOT/"data/rc/public/probes",CANDIDATE)
        cls.report=cls.base["first"]

    def test_scored_repeats(self):
        self.assertTrue(self.base["identical_raw"])
        self.assertEqual(self.base["changed"],{})
        self.assertEqual(len(self.report["cli"]),34)
        self.assertEqual(sum(r["lost_support"] for r in self.report["edges"]),4)
        self.assertEqual(sum(len(r["wrong_max"]) for r in self.report["edges"]),100)
        self.assertEqual(len(self.report["edges"]),16)
        self.assertEqual(len(self.report["contact"]),72)
        self.assertEqual([x["first_contact"] for x in self.report["contact"]
                          if x["path"]=="tif-6" and x["case"]=="rank"],[1,5,23,257])

    def test_monotonicity_is_distinct_from_positive_area(self):
        sweep=deepcopy(self.raw["edge_sweep"]["data"])
        target=sweep["offsets"]["4000000"]["direct"]
        for i in range(41):
            target[f"east_{i}"][-1]=7 if i<2 else 8192
        row,=[r for r in probe_review.edge_rows(sweep) if r["path"]=="direct"
              and r["origin"]==4000000 and r["direction"]=="east"]
        self.assertEqual(row["lost_support"],0)
        self.assertEqual(row["wrong_max"],[1])

    def test_strict_selections(self):
        ranks=self.report["ranks"]
        for fmt in ("tif","skv"):
            self.assertEqual(ranks["carve"][fmt]["diamond"]["observed_ranks"],23)
            self.assertEqual(ranks["carve"][fmt]["diamond"]["observed_majority"],21)
            self.assertEqual(ranks["table"][fmt+"_combined"]["diamond"],[16,6,13,0,6,8,6])
            for shape in ("short","tall","box"):
                self.assertEqual(ranks["carve"][fmt][shape]["observed_ranks"],0)

    def test_complete_ranges_and_operations(self):
        self.assertEqual(len(self.report["transfers"]),65)
        self.assertEqual(self.report["shards"]["verified_operations"],48)
        self.assertEqual([t["gets"] for t in self.report["shards"]["trials"] if t["limit"]],
                         [[8,0],[9,0]])
        trials=deepcopy(self.raw)
        trials["open_policy"]["data"]["measurements"]["stack"][0]["body_bytes"]+=1
        self.assertRaises(ValueError,probe_review.review,trials)

    def test_overlap_distinguishes_extra_from_repeated_bytes(self):
        ranges=[(2,5,True),(1,4,True),(3,7,True),(7,8,False),(10,11,True)]
        self.assertEqual(probe_review.overlap(ranges),{1:5,2:2,3:1})
        self.assertEqual(probe_review.overlap([(1,2,True)]*5),{5:1})
        self.assertRaises(ValueError,probe_review.overlap,[(2,2,True)])
        self.assertRaises(ValueError,probe_review.overlap,[])
        sample,=[r for r in self.report["transfers"] if
                 (r["case"],r["api"],r["policy"])==("fragments","zonal_stats","gap256")]
        self.assertEqual(sample["peak"],3)
        self.assertEqual(sample["duplicate"],sample["twice"]+sample["thrice"])

    def test_require_the_whole_shard_operation_trace(self):
        bad=deepcopy(self.raw)
        bad["shard_access"]["data"]["trials"][1]["queries"]=[]
        self.assertRaises(ValueError,probe_review.review,bad)
        bad=deepcopy(self.raw)
        bad["shard_operations"]["data"]["checks"][0]["tests"][0]["calls"][0]["answer"]=[]
        self.assertRaises(ValueError,probe_review.review,bad)

    def test_cannot_drop_failed_cli_checks(self):
        trials=deepcopy(self.raw)
        trials["check_candidate"]["data"]["failures"].pop()
        self.assertRaises(ValueError,probe_review.review,trials)
