"""Preserve original polygons, IDs and the exact reduction over uneven pieces."""
import math
import unittest

from agreement import ROOT
from cogzilla_parts import EDGE, merge, partition, window
from evidence import read_json


class PartitionChecks(unittest.TestCase):
    def test_partition_has_no_positive_overlap_and_preserves_a_hole(self):
        from rasterio.transform import from_origin
        import shapely
        t=from_origin(-2,17,0.5,0.5)
        zone=shapely.box(-1.875,11,4,16.75).difference(shapely.box(-1,13,2.25,14))
        pieces=list(partition(zone,t,4))
        self.assertGreater(len(pieces),1)
        self.assertEqual(shapely.union_all(pieces).symmetric_difference(zone).area,0)
        self.assertEqual(math.fsum(p.area for p in pieces),zone.area)
        for part in pieces:
            x,y,a,b=window(part.bounds,t)
            self.assertLessEqual(max(a-x,b-y),4)
        self.assertRaises(ValueError,list,partition(zone,t,4097))

    def test_weighted_by_actual_coverage_after_merge(self):
        rows=[dict(id="a",sum=15,count=3,min=3,max=7),dict(id="b",sum=11,count=.5,min=22,max=22),
              dict(id="c",sum=None,count=0,min=None,max=None)]
        fields=["count","sum","mean","max","min"]
        mapping={"c":0,"a":1,"b":1}
        self.assertEqual(merge(list(reversed(rows)),mapping,2,fields),
                         [[0,3.5],[0,26],[None,26/3.5],[None,22],[None,3]])
        self.assertRaises(ValueError,merge,rows[:-1],mapping,2,fields)
        self.assertRaises(KeyError,merge,rows+rows[:1],mapping,2,fields)

    def test_limit_reproduces_the_unpartitioned_result(self):
        receipt=read_json(ROOT/"data/definitions/cogzilla_resolution.json")
        self.assertEqual(receipt["edge"],EDGE)
        self.assertEqual([r["window"][0] for r in receipt["cases"]],[4096,4097,8200,16594])
        for r in receipt["cases"]:
            one=r["observed"]["single"]
            self.assertTrue(math.isclose(one,r["prediction"],rel_tol=1e-12))
            self.assertTrue(math.isclose(r["observed"]["partitioned"],r["expected"],rel_tol=1e-12))
            self.assertEqual(one<r["expected"],r["window"][0]>4096)

    def test_exact_terrain_pieces(self):
        from rasterio.transform import from_origin
        import shapely
        from terrain import geometry
        zone=shapely.geometry.shape(geometry("cover_48")["features"][0]["geometry"])
        t=from_origin(3,54,1/12000,1/12000)
        pieces=list(partition(zone,t))
        self.assertEqual(len(pieces),15)
        self.assertAlmostEqual(math.fsum(p.area for p in pieces),zone.area,places=12)
        for p in pieces:
            x,y,a,b=window(p.bounds,t)
            self.assertLess(max(a-x,b-y),4096)
