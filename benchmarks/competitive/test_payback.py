from collections import Counter
from copy import deepcopy
from fractions import Fraction
from math import comb
import unittest

from inference import index
from payback import ALPHA, SIZE, project, summarize
from study import CANDIDATE, data_root, local
from reproduce import SERIES, raw_path


class Payback(unittest.TestCase):
    def test_error_budget_includes_ineligible_slots(self):
        self.assertEqual(SIZE,180)
        k=index(21,ALPHA)
        self.assertEqual(k,3)
        def budget(m):
            return Fraction(SIZE*2*sum(comb(21,i) for i in range(m)),2**21)
        self.assertLessEqual(budget(k),Fraction(1,20))
        self.assertGreater(budget(k+1),Fraction(1,20))

    def test_winner_can_change(self):
        r=project([12,10,9],[1,1.5,2],{"a":[2.25,4,9],"b":[3,3,7],"c":[4,5,6],"d":[7,8,9]})
        self.assertEqual(r["minimum_at"],["b"])
        self.assertEqual(r["low_at"],["a"])
        self.assertEqual(r["high_at"],["c"])
        self.assertEqual(r["possible"],["a","b","c"])
        self.assertEqual([r[k] for k in ("earliest","first","latest")],[3,7,41])
        self.assertEqual([r[k] for k in ("earliest_with_builds","latest_with_builds")],[2,49])

    def test_equal_or_negative_saving(self):
        for upper in (1,1.2):
            r=project([1]*3,[1.2,1.3,1.5],{"a":[0.8,0.9,upper]})
            self.assertEqual(r["crossing"],"none")
            self.assertIsNone(r["earliest"])
        r=project([10]*3,[1,1.2,1.3],{"a":[1.3,1.4,1.6]})
        self.assertEqual(r["crossing"],"uncertain")
        self.assertIsNone(r["latest"])
        self.assertEqual(r["first"],51)
        self.assertEqual(project([2]*3,[0.1]*3,{"b":[0.4]*3})["first"],7)
        self.assertEqual(project([3]*3,[0.1]*3,{"b":[0.4]*3})["first"],11)
        self.assertRaises(ValueError,project,[1,2],[1,1,1],{"a":[2,2,2]})

    def test_full_baseline(self):
        path=data_root("primary",CANDIDATE)
        area,folder=raw_path(SERIES["primary"]["steps"][-1])
        first=local("primary",path/area/folder,path/"build")
        records=list(summarize(first))
        self.assertEqual(len(records),54)
        panel={(r["case"],r["cpus"]):r for r in records if r["against"]=="all"}
        self.assertEqual(len(panel),18)
        self.assertEqual(Counter(r["crossing"] for r in panel.values()),dict(none=1,finite=9,uncertain=8))
        r=panel["three",4]
        self.assertEqual((r["earliest"],r["first"],r["latest"]),(15,23,36))
        self.assertEqual(r["excluded"],["terra"])
        self.assertEqual(panel["admin",1]["crossing"],"none")
        corrupt=deepcopy(first)
        corrupt["cells"].pop()
        self.assertRaises(ValueError,list,summarize(corrupt))
        corrupt=deepcopy(first)
        corrupt["costs"][0]["indexed_ms"]+=0.1
        self.assertRaises(ValueError,list,summarize(corrupt))
