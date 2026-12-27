"""Cross-check spherical quadrature with independent integrable cases."""
import json
import math
from pathlib import Path
import unittest

from area_rules import PROBES, REQUESTS, latitude_weight, ring, triangle

DATA = Path(__file__).parent / "data/definitions"


class AreaFractions(unittest.TestCase):
    def test_quadrature_on_closed_ring_matches_analytic_strip(self):
        for lat,delta in PROBES:
            coords = [(0.,1.), (1.,1.), (1.,0.), (0.,0.), (0.,1.)]
            exact = ((math.sin(math.radians(lat+delta))-math.sin(math.radians(lat)))
                     /math.radians(delta))
            actual = ring(coords,lat+delta,-delta)
            self.assertAlmostEqual(actual,exact,places=10)
            self.assertAlmostEqual(actual,latitude_weight(lat,delta),places=13)
            self.assertAlmostEqual(actual,ring(coords[::-1],lat+delta,-delta),places=13)
            self.assertAlmostEqual(actual,ring(coords,-lat-delta,delta),places=13)

    def test_triangle_nonuniform_width_and_signed_area(self):
        # Vertices (0,0), (1,0), (0,1). At y the slice width is 1-y.
        p,q,r = (0,0),(1,0),(0,1)
        k = math.radians(10)
        value = (1-math.cos(k))/(k*k)
        self.assertAlmostEqual(triangle(p,q,r,0.,10.),value,places=13)
        self.assertAlmostEqual(triangle(q,p,r,0.,10.),-value,places=13)
        self.assertEqual(triangle(p,p,q,0.,10.),0.)

    def test_controls_distinguish_models(self):
        rows = json.loads((DATA/"area_rules.json").read_bytes())["control"]
        earlier = json.loads((DATA/"weights.json").read_bytes())["cases"][0]
        self.assertEqual(len(rows),len(PROBES))
        self.assertAlmostEqual(earlier["weights"]["ellipsoid"],rows[0]["ellipsoid"])
        self.assertLess(rows[0]["plane"], rows[0]["sphere"])
        self.assertLess(rows[0]["sphere"], rows[0]["ellipsoid"])
        for row in rows:
            values = row["skarve"]
            self.assertAlmostEqual(row["plane"],.3,places=10)
            self.assertAlmostEqual(values["planar"],row["plane"],places=10)
            for mode in ("direct","summary"):
                self.assertAlmostEqual(values[mode]["mass"],row["sphere"],places=10)
                self.assertAlmostEqual(values["reference"]["spherical"],row["sphere"],places=10)
            coeffs = row["geohalo"]
            self.assertEqual(coeffs["planar"]["whole"],1)
            self.assertGreater(coeffs["physical"]["whole"],1)
            self.assertAlmostEqual(coeffs["physical"]["ratio"],.3,places=6)

    def test_angular_population_requests(self):
        rows = json.loads((DATA/"area_rules.json").read_bytes())["observed"]
        self.assertEqual(len(rows),14)
        self.assertEqual({key.split("/")[0] for key in rows},set(REQUESTS))
        self.assertTrue(any(row["summary"]["summaries"]>0 for row in rows.values()))
        for row in rows.values():
            ref = row["reference"]
            self.assertTrue(math.isclose(row["planar"],ref["planar"],rel_tol=1e-10))
            self.assertLess(abs(ref["spherical"]-ref["planar"]),.001)
            for name in ("mass","covered","valid"):
                self.assertEqual(row["direct"][name],row["summary"][name])
                expected = ref["spherical" if name=="mass" else name]
                self.assertLess(abs(row["direct"][name]-expected),1e-8)
