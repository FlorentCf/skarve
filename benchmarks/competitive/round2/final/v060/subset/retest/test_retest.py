"""Offline checks for the new oracle and the three-worker decision."""
from fractions import Fraction as Q
import itertools
import unittest

import revision
import span_oracle as oracle
import gates
import paired
from paired import key,margin,targets
import receipts


class Oracle(unittest.TestCase):
    def test_exact_area_and_support(self):
        rows = oracle.weights()
        self.assertEqual(len(rows),32)
        self.assertEqual(sum(map(len,rows)),30432)
        for width,cells in zip(oracle.LENGTHS,rows):
            self.assertEqual(len(cells),5*width)
            self.assertEqual(cells[-1],(383,383,Q(1)))
            self.assertEqual(sum(t[2] for t in cells),5*width)
        self.assertEqual(len(rows[17]),128*128)

    def test_exact_reflection(self):
        rows = oracle.weights()
        for center,pos in [(128,18),(256,24)]:
            for j in (0,2,4):
                first,second = rows[pos+j:pos+j+2]
                self.assertEqual(sorted((2*center-1-x,y,z) for x,y,z in first),sorted(second))
        for j in range(6):
            self.assertEqual([(x+128,y+128,z) for x,y,z in rows[18+j]],rows[24+j])

    def test_known_triangle(self):
        triangle = [(0,0),(24,0),(0,8)]
        self.assertEqual(oracle.area(triangle),Q(3,2))
        left = oracle.cut(triangle,0,8,False)
        self.assertEqual(oracle.area(left),Q(5,6))
        self.assertEqual(oracle.area(oracle.cut(triangle,0,8,True)),Q(2,3))
        self.assertEqual(oracle.area(oracle.cut(triangle,0,24,True)),0)

    def test_independent_layout(self):
        for w,h in itertools.product((511,512,513), repeat=2):
            for dtype,depth in (("float32",4),("int16",2),("int8",1),("uint8",1)):
                for n in (1,2,20):
                    expected = 128 if min(w,h)==513 and depth>1 and n>1 else 256
                    predictor = "none" if depth==1 else "byte_delta_v1"
                    self.assertEqual(revision.automatic(w,h,n,dtype),(expected,predictor))
                    self.assertEqual(revision.automatic(w,h,n,dtype,old=True),(256,predictor))

    def test_wrong_value_and_thread(self):
        image = ("uint8",2,False)
        ref = [[1,1,1,1,1,1]*2]
        rows = [[m,n,list(fields),[[1]*(2*len(fields))]]
                for m,n,fields in itertools.product(oracle.METHODS,(1,4),oracle.METRICS)]
        stats,_ = gates.span_score.compare(rows,image,ref)
        self.assertEqual((stats["wrong"],stats["by_cpu"]),(0,0))
        rows[0][3][0][-1] += 1e-14
        stats,_ = gates.span_score.compare(rows,image,ref)
        self.assertEqual((stats["wrong"],stats["by_cpu"]),(1,1))
        rows.pop()
        with self.assertRaises(ValueError):
            gates.span_score.compare(rows,image,ref)


class Protocol(unittest.TestCase):
    def test_archived_roster(self):
        self.assertEqual(len(receipts.TAGS),20)
        self.assertEqual(len(targets()),8)
        self.assertEqual(len(paired.grids()[0]),24)
        self.assertEqual(sum(len(gates.read_json(revision.PREV/f"signals-{p}.json"))
                             for p in paired.layout.d.BANDS),101)
        self.assertEqual(paired.layout.automatic(647,389,7,"float32")[0],256)
        self.assertEqual(paired.layout.automatic(2796,2286,20,"float32")[0],128)

    def test_worker_requirement(self):
        item=targets()[0]
        def decide(a,b,c):
            trials=[(a,1),(b,2),(c,3)]
            workers={str(i):([dict(**item,run=i,current_ms=1,reference_ms=1)],
                             [],{key(item):values}) for values,i in trials}
            return margin(item,workers,8)
        good = [Q(1)]*21
        bad = [Q(9,10)]*11+good[:10]
        self.assertTrue(decide(good,good,good)["cleared"])
        self.assertFalse(decide(good,good,bad)["cleared"])
        self.assertGreater(decide(good,good,bad)["lower"],20/21)
        close = [Q(20,21)]*7+good[:14]
        result = decide(close,close,close)
        self.assertTrue(all(w["passes"] for w in result["workers"]))
        self.assertFalse(result["cleared"])
        self.assertEqual(result["over"],0)
        # Equality is inside the historical equivalence band. Sign-off requires strict clearance.
        self.assertEqual(result["result"],"equivalent")
        beyond = [Q(19,20)]*7+good[:14]
        uncertain = decide(beyond,beyond,beyond)
        self.assertFalse(uncertain["cleared"])
        self.assertEqual(uncertain["result"],"inconclusive")
        with self.assertRaises((ValueError,AssertionError,RuntimeError)):
            decide(good,good,good[1:])


if __name__=="__main__":
    unittest.main()
