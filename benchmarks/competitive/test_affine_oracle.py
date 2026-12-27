"""Exact controls for non-dyadic cell areas, topology, shifts and rank boundaries."""
import unittest
from fractions import Fraction as Q

import affine_oracle as ref
from affine_probe import jobs,shapes
from evidence import read_json


class Reference(unittest.TestCase):
    def test_cells(self):
        triangle=[(Q(0),Q(0)),(Q(3),Q(0)),(Q(0),Q(1))]
        for turn in ref.TURN:
            ring=ref.reorder(triangle,turn)
            self.assertEqual([ref.area(ring,x,0) for x in range(4)],
                             [Q(5,6),Q(1,2),Q(1,6),Q(0)])
            self.assertEqual(ref.area(ring,0,1),0)
        self.assertEqual(ref.area(triangle,0,0,4,4),Q(3,2))

    def test_exact_ties_and_support(self):
        zones=dict(ref.footprints())
        grid=ref.fractions(zones["kite_0"])
        answer,mass=ref.expected("north","quarters",grid)
        self.assertEqual(set(mass.values()),{Q(45,2)})
        self.assertEqual([answer[k] for k in ("p25","p50","p75","p90","majority","minority")],
                         [1,9,500,8192,1,1])
        for kind,bound in (("tenth","p10"),("quarter","p25"),("rectangle","p50")):
            values=[]
            for n in (-1,0,1):
                cells=ref.fractions(zones[kind+"_"+str(n)])
                values.append(ref.expected("north","halves",cells)[0][bound])
            self.assertEqual(values,[1,1,8192])
        for shape,total in (("inner",20*18-56),("frame",220-48)):
            self.assertEqual(sum(ref.fractions(zones[shape+"_0"]).values()),total)

    def test_extrema_order_and_locations(self):
        cells={(2,1):Q(1),(1,3):Q(1,2),(4,16):Q(1,3),(4,15):Q(1,5)}
        for grid in ref.GRIDS:
            r,_=ref.expected(grid,"halves",cells)
            self.assertEqual((r["min_center_x"],r["min_center_y"]),ref.transform(grid,3.5,1.5))
            self.assertEqual((r["max_center_x"],r["max_center_y"]),ref.transform(grid,15.5,4.5))

    def test_locked_affine_plans(self):
        lock=ref.receipt()
        self.assertEqual(read_json(ref.LOCK),lock)
        self.assertTrue(all(Q(v["smallest"])>Q(1,1_000_000) for v in lock["samples"].values()))
        self.assertEqual(len(set(jobs())),168)
        for grid in ref.GRIDS:
            self.assertEqual(len(dict(shapes(grid))),108)

    def test_strict_decisions_and_orientation(self):
        from affine_review import score,labels
        grid="rotated"
        palette="quarters"
        truth={(grid,palette,k):ref.expected(grid,palette,ref.fractions(parts))
               for k,parts in ref.footprints()}
        table=[[truth[grid,palette,label.rsplit("_",1)[0]][0][f] for f in ref.FULL]
               for label in labels(grid)]
        tag=(grid,palette,"tif","all",1,1)
        self.assertEqual(score(tag,table,truth)[1],[])
        table[1][ref.FULL.index("count")]+=1e-10
        table[2][ref.FULL.index("majority")]+=1e-10
        table[2][ref.FULL.index("min_center_y")]+=1
        table[4][ref.FULL.index("pixels")]=None
        summary,examples=score(tag,table,truth)
        self.assertEqual(len(examples),3)
        self.assertEqual(summary["wrong_rows"],2)
        self.assertEqual(summary["representation_changes"],{"majority":1,"min_center_y":1,"pixels":1})
        self.assertRaises(ValueError,score,tag,table[1:],truth)

    def test_exact_crossing_is_distinct_from_equal_classes(self):
        from affine_review import boundary
        # All masses are positive. The lower two need only equal half their total.
        masses={"1":"43","9":"2757/64","500":"2757/64","8192":"43"}
        self.assertEqual(boundary("p50",9,500,masses),"next value at exact CDF crossing")
        self.assertEqual(boundary("p50",9,8192,masses),"other rank decision")
        self.assertEqual(boundary("minority",1,8192,masses),"equal class masses")
        self.assertEqual(boundary("majority",9,1,masses),"other class decision")
        masses["1"]=Q(43)+Q(1,2**60)
        self.assertEqual(boundary("median",9,500,masses),"other rank decision")
        self.assertEqual(boundary("pixels",12,13,masses),"outside distribution")
