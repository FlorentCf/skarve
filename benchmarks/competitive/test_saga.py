from unittest import TestCase
from unittest.mock import patch

import numpy as np
from rasterio import Affine
import shapely

from saga import components,decode


class PolygonSum(TestCase):
    def test_ring_extraction_is_additive(self):
        hole = shapely.box(1,1,2,2)
        shell = shapely.box(0,0,3,3).difference(hole)
        island = shapely.box(1.25,1.25,1.75,1.75)
        geometry = [shapely.MultiPolygon([shell,island]),shapely.box(10,11,12,16)]
        parts,rings = components(geometry,Affine(23,0,4,0,12,1))
        self.assertEqual(parts,[(0,1),(0,-1),(0,1),(1,1)])
        data = np.array([g.area for g in rings])
        fake = ({"fields":["zone_id","G01_SUM"]},None,None,[np.arange(len(rings))[::-1],data[::-1]])
        with patch("saga.pyogrio.raw.read",return_value=fake):
            keys,columns,_ = decode(None,23*12,["one","two"],parts)
        self.assertEqual(columns,[[g.area for g in geometry]])
        self.assertEqual(keys,["one","two"])

    def test_bad_component_and_sentinels(self):
        fake = ({"fields":["zone_id","G01_SUM"]},None,None,[[0,0,2],[np.nan,-99999,0]])
        with patch("saga.pyogrio.raw.read",return_value=fake):
            with self.assertRaises(ValueError):
                decode(None,1,["a","b","c"],[(0,1),(1,1),(2,1)])
            fake[-1][0] = np.array(["a","b","c"])
            self.assertEqual(decode(None,1,None,None)[1],[[None,None,0.]])
