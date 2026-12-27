"""Definitions for the untimed native-grid diagnostics, independent of GIS packages."""
from copy import deepcopy
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from edge_probe import exact, OFFSETS, OPS, summarize, ZONES


class EdgeTest(unittest.TestCase):
    def test_representable(self):
        for shift in OFFSETS:
            for rects in ZONES.values():
                for rect in rects:
                    for x in rect:
                        self.assertEqual(Fraction(x+shift)-shift, Fraction(x))

    def test_extrema(self):
        self.assertEqual(exact(ZONES["contact"]),[7,1,7,7,7])
        self.assertEqual(exact(ZONES["missing"]),[0,0,None,None,None])
        self.assertEqual(exact(ZONES["hole"]),[16,8,2,2,2])
        for k in (10,20,24,26,28,30):
            d = 2**-k
            self.assertEqual(exact(ZONES[f"after_{k}"])[:2],[7+8192*d,1+d])
            self.assertEqual(exact(ZONES[f"after_{k}"])[-2:],[7,8192])
            self.assertEqual(exact(ZONES[f"before_{k}"])[-2:],[7,7])
            self.assertEqual(exact(ZONES[f"north_{k}"])[-2:],[-128,8192])
            self.assertEqual(exact(ZONES[f"hole_{k}"])[0],16+8192*d)
            self.assertEqual(exact(ZONES[f"thin_{k}"]),[8192*d,d,8192,8192,8192])
            self.assertEqual(exact(ZONES[f"cancel_{k}"])[0],-(2**20)*d)

    def test_order_and_gate(self):
        self.assertEqual(exact(ZONES["large_small_large"])[0],1)
        self.assertEqual(exact(ZONES["large_small_large"]),exact(ZONES["large_large_small"]))
        reverse = list(reversed(ZONES))
        rows = [exact(ZONES[z]) for z in reverse]
        table = dict(ids=reverse,columns=[list(r) for r in zip(*rows,strict=True)])
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.assertTrue(summarize(root,table)["check"]["valid"])
            for field,value in (("count",0),("max",8192-1e-10),("mean",None)):
                changed = deepcopy(table)
                changed["columns"][OPS.index(field)][reverse.index("thin_30")] = value
                result = summarize(root,changed)["check"]
                self.assertEqual(result["mismatches"],1)
                self.assertEqual(result["first"][2],field)


if __name__ == "__main__":
    unittest.main()
