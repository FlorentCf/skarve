"""Analytic controls and sensitivity to the first rank crossing."""
import unittest
from fractions import Fraction

from rank_symmetry import VALUES, cases, ring, masses, expected, summarize


class AnalyticRanks(unittest.TestCase):
    def test_exact_coordinates_and_area(self):
        self.assertEqual(len(cases()),294)
        for spec in cases().values():
            pts = ring(*spec)
            for pair in pts:
                for x in pair:
                    self.assertEqual(x,Fraction.from_float(float(x)))
                    self.assertTrue(0 < x < 16)
            signed = sum(Fraction(x*v-y*u,2) for (x,y),(u,v) in zip(pts,pts[1:]+pts[:1]))
            self.assertEqual(abs(signed),sum(masses(*spec)))
            self.assertEqual(signed < 0, spec[0] == "reverse")

    def test_expected_quartiles(self):
        for s,w,h in cases().values():
            self.assertEqual(expected(s,w,h), [9,500,8192,8192] if s=="tall" else list(VALUES))

    def test_changed_ring(self):
        answers = {k:expected(*spec) for k,spec in cases().items()}
        answers["rotate_7_4"][1] = 500
        result = summarize(answers)
        self.assertEqual(result["rotate"],[0,1,0,0])
        self.assertEqual(result["rotate_changes"],1)
        self.assertEqual(result["reverse_changes"],0)
        del answers["diamond_6_1"]
        with self.assertRaises(ValueError):
            summarize(answers)
