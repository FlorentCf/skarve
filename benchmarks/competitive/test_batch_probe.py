from collections import Counter
import unittest

import batch_probe as probe


class Design(unittest.TestCase):
    def test_rounds_and_reuse(self):
        plan=list(probe.schedule())
        self.assertEqual(len(plan),5376)
        self.assertEqual(probe.indices("single",64),[0]*64)
        self.assertEqual(probe.indices("cycle",6),[1,6,0,10,1,6])
        self.assertEqual(probe.indices("prefix",256),list(range(256)))
        self.assertRaises(ValueError,probe.indices,"unknown",12)
        for rep in range(14):
            rows=[r for r in plan if r[0]==rep]
            self.assertEqual(len(set((p,n,f,c) for i,j,p,n,k,f,c in rows)),384)
            self.assertEqual(set(Counter(r[1] for r in rows).values()),{4})
            self.assertEqual([r[4] for r in rows],list(range(4))*96)
        self.assertNotEqual(plan[0][2:],plan[384][2:])

    def test_reference(self):
        receipt=probe.read_json(probe.ROOT/"data/definitions/footprint.json")
        self.assertEqual(len(receipt),96)
        for item in receipt:
            n=item["count"]
            kind=item["pattern"]
            self.assertEqual(item["assignment"],probe.assignment(kind,n))
            if kind=="prefix" and n in (16,32,64,128,256):
                self.assertEqual(item["reference"],probe.REFERENCE["sizes"][f"stores_{n}"]["answers"])

class Review(unittest.TestCase):
    def test_trace_and_failed_attempts(self):
        import batch_review
        batch_review.inputs([dict(r,zones="f"*64) for r in batch_review.PLAN])
        keys=("rep","block","pattern","count","order","raster","cpus")
        rows=[dict(zip(keys,key),observed=[0],status="ok",open_inputs_after=0,
                   logical_read=17,physical_read=0,ms=4/key[-1],cpu_ms=4,rss_mib=2,
                   error=1e-10,slots=key[3],digest="a"*64) for key in probe.schedule()]
        cells,pairs=batch_review.curve(rows,[0,1,2,3])
        self.assertEqual(len(cells),384)
        self.assertEqual(len(pairs),756)
        for r in pairs:
            self.assertEqual(r["ratio"],.25 if r["comparison"]=="four_over_one" else 1.)
        rows[0]["status"]="invalid"
        cells,pairs=batch_review.curve(rows,[0,1,2,3])
        self.assertEqual(sum(not c["eligible"] for c in cells),1)
        self.assertGreaterEqual(sum(p["n"]==0 for p in pairs),3)
        rows[-1]["observed"]=[9]
        self.assertRaises(ValueError,batch_review.curve,rows,[0,1,2,3])
        self.assertRaises(ValueError,batch_review.curve,rows[:-1],[0,1,2,3])
