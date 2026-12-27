import itertools
import unittest

from costs import cheaper_counts, envelopes, strict_window
from inference import first_cheaper


class IndexedCosts(unittest.TestCase):
    def test_including_own_alternatives_can_shorten_a_window(self):
        fixed=dict(series="run",case="case",cpus=1,boundary="warm-files")
        options = [("skarve",5,0),("skarve-skv",2,30),("skarve-other",1,100),("reader",7,0)]
        cells = [dict(fixed,engine=k,index=bool(b),ms=q,semantics="Planar fractional",eligible=True)
                 for k,q,b in options]
        costs = [dict(fixed,target=k,build_ms=b,indexed_ms=q) for k,q,b in options if b]
        skv,other = envelopes(dict(cells=cells,costs=costs))
        self.assertEqual((skv["first"],skv["last"]),(7,None))
        self.assertEqual((skv["first_all"],skv["last_all"]),(11,69))
        self.assertEqual(other["first_all"],71)
        self.assertEqual(len(other["priced_all"]),4)
        self.assertFalse(other["unpriced_all"])

    def test_paired_difference_and_two_lines_agree(self):
        for b,c,d in itertools.product((.5,2,7,10),(0,1.5,3,7),(-1.5,-1,0,1,1.5)):
            expected = strict_window((b,3),[(c,3+d)])
            self.assertEqual(cheaper_counts(b,c,d),list(expected) if expected else [None,None])
        self.assertRaises(ValueError,cheaper_counts,5,0,float("inf"))

    def test_strict_boundaries(self):
        self.assertEqual(strict_window((100,5),[(0,10),(150,4)]),(21,49))
        self.assertIsNone(strict_window((100,5),[(0,10),(120,4)]))
        self.assertEqual(strict_window((0,5),[(.11,4.99)]),(1,10))
        self.assertIsNone(strict_window((1,2),[(1,2)]))
        self.assertEqual(strict_window((1,2),[(2,2)]),(1,None))
        self.assertRaises(ValueError,strict_window,(0,1),[])
        self.assertRaises(ValueError,strict_window,(0,1),[(3,float("nan"))])

    def test_matches_registered_formula(self):
        for b,q,d in itertools.product((.5,10,75), (2,3,5), (1,3,6)):
            first = first_cheaper(b,q,d)
            window = strict_window((b,q),[(0,d)])
            self.assertEqual(window,(first,None) if first else None)

    def test_bounded_intervals_against_full_enumeration(self):
        options = list(itertools.product((0,2,9),(1,2,4)))
        for target,a,b in itertools.product(options,repeat=3):
            limits = strict_window(target,[a,b])
            for n in range(1,20):
                expected = all(target[0]+n*target[1]<x+n*y for x,y in (a,b))
                self.assertEqual(bool(limits and n>=limits[0] and (limits[1] is None or n<=limits[1])),expected)
