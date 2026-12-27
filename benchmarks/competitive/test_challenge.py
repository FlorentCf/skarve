from copy import deepcopy
import unittest

import challenge
import challenge_review as review
from codec_cases import FILES, code_widths, windows, regions
import gpkg_cases as batch
from rank_offsets import plans, scenario, summarize


class FixtureChecks(unittest.TestCase):
    def test_baseline_reference(self):
        counts=review.analyze()
        self.assertEqual(counts["changes"],[])
        for obs in counts["passes"]:
            self.assertEqual(obs["exceptions"],{})
            self.assertEqual(obs["codec"],dict(images=32,windows=320,samples=34987546,rows=6336,
                all_widths=14,resets=15,special=11,readers={"skarve_native_geotiff":32},
                window_differences=0,table_differences=0))
            self.assertEqual(obs["vector"],dict(records=416,empty=1,trials=3,ordered=3,
                invalid_rejections=3,differences=0,exact_digests=3))
            for kind in ("geometry","weights"):
                self.assertEqual(obs["rank"][kind]["wrong_fields"],0)
                self.assertEqual(obs["rank"][kind]["rows"],408)

    def test_preserve_failures_and_reject_mislabelled_inputs(self):
        base=challenge.read(review.BASE,review.CANDIDATE)[0]
        rows=deepcopy(base)
        grid=review.quarter_grid()
        rows["LZW-byte"]=dict(error="EngineError",frames=[])
        rows["batch"]["trials"][2]["rejected"]=None
        rows["geometry"]["records"]["skv-1"][0][0]=42
        self.assertRaises(ValueError,review.summarize,rows,base,grid)
        rows["geometry"]["failures"]=summarize("geometry",rows["geometry"]["records"])
        ans=review.summarize(rows,base,grid)
        self.assertIn("LZW-byte",ans["exceptions"])
        self.assertEqual(ans["vector"]["invalid_rejections"],2)
        self.assertEqual(ans["rank"]["geometry"]["wrong_fields"],1)
        rows["LZW-age"]["image"]="d"*64
        self.assertRaises(ValueError,review.summarize,rows,base,grid)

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
