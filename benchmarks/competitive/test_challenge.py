import unittest

import challenge
from codec_cases import FILES, code_widths, windows, regions
import gpkg_cases as batch
from rank_offsets import plans, scenario, summarize


class FixtureChecks(unittest.TestCase):
    def test_rectangle_truth_and_orientation(self):
        zones=list(batch.zones())
        self.assertEqual(len(zones),416)
        expected=list(map(batch.stats,zones))
        self.assertEqual(sum(r[1]==0 for r in expected),1)
        self.assertEqual(batch.digest(expected),"0855c9c7b2d75dd4ea843726df51085db85a734488b98aafef1d8f96bb6b1c6c")
        self.assertEqual(batch.stats([(1,(0,0,4,4))]),[0.,0.,None,None,None])
        v=batch.value(1,0)
        self.assertEqual(batch.stats([(1,(4,0,6,2))]),[v*.25,.25,v,v,v])
        self.assertEqual(batch.stats([(1,(4,0,8,4)),(-1,(5,1,7,3))]),[v*.75,.75,v,v,v])
        self.assertRaises(ValueError,batch.stats,[(1,(4,0,8,4)),(1,(4,0,8,4))])

    def test_weight_and_geometry_directions(self):
        for kind in ("geometry","weights"):
            tests=plans(kind)
            self.assertEqual(len(tests),102)
            self.assertEqual(len({t["case"] for t in tests}),102)
            answers=[r["truth"] for r in tests]
            self.assertFalse(summarize(kind,{"a":answers})["a"])
            for index,p in enumerate((25,50,75)):
                for rev in (False,True):
                    for step in (0,-1,1):
                        truth=scenario(kind,rev,p,step)["truth"]
                        self.assertEqual(truth[index],8192 if step*(-1 if rev else 1)>0 else 1)
                        if p==50:
                            self.assertEqual(truth[1],truth[3])
                            self.assertEqual(truth[3],truth[4])
                            self.assertEqual(truth[5],8192 if truth[4]==1 and step else 1)
            answers[0][0]=8192
            self.assertEqual(summarize(kind,{"a":answers})["a"][0]["errors"],["p25"])

    def test_valid_windows_and_trials(self):
        self.assertEqual(len({key for key,*_ in challenge.plans()}),35)
        for _,dtype,predictor,bands,w,h,k,_ in FILES:
            seq=list(windows(w,h,k))
            self.assertEqual(len(seq),10)
            self.assertEqual(seq[-2],(0,0,w,h))
            self.assertEqual(seq[-1],seq[0])
            group=list(regions(w,h,k))
            self.assertEqual(len(group),66)
            self.assertTrue(all(0<=x<x+dx<=w and 0<=y<y+dy<=h for x,y,dx,dy in seq+group))

    def test_first_block_code_widths(self):
        # A long run, a dictionary reset and an end marker.
        tokens=[256,42,258,259,256,2,257]
        raw="".join(f"{i:09b}" for i in tokens)
        data=int(raw+"0",2).to_bytes(8,"big")
        self.assertEqual(code_widths(data),dict(counts=[7,0,0,0],clears=2,next_slot=2))
        self.assertRaises(ValueError,code_widths,data[:-1])
