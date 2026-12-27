import copy
from hashlib import sha256
from pathlib import Path
import tempfile
import unittest

import strip_windows as sw
import strip_review as review


class Prefixes(unittest.TestCase):
    def test_orders_dimensions_and_tail(self):
        for _,mode in sw.ORDERS:
            self.assertEqual(sorted(sw.order(mode)),list(range(129)))
        self.assertEqual(len(sw.IMAGES),9)
        for s in sw.IMAGES:
            self.assertEqual(s.height,s.rows+17)
            windows=list(sw.windows(s))
            self.assertEqual(len(windows),24)
            for (x,y,w,h),bands in windows:
                self.assertLessEqual(x+w,s.width)
                self.assertLessEqual(y+h,s.height)
                self.assertLess(h,s.rows)
                self.assertLess(max(bands),s.bands)
                self.assertGreaterEqual(min(bands),0)
                self.assertEqual(len(set(bands)),len(bands))
            self.assertEqual(windows[0][0],windows[-1][0])
            for case in sw.CASES:
                zones=list(sw.regions(s,case))
                self.assertEqual(len(zones),129)
                deepest=max(y+h for _,y,_,h in zones)
                self.assertLessEqual(deepest,s.height)
                if case=="shallow":
                    self.assertLessEqual(deepest,64)
                else:
                    self.assertEqual(deepest,s.height)
                    self.assertTrue(any(y<s.rows<y+h for _,y,_,h in zones))

    def test_vector_fixture_agrees_with_scalar_reference(self):
        try:
            import numpy as np
        except ModuleNotFoundError:
            self.skipTest("The optional array check requires NumPy")
        for s in sw.IMAGES:
            a,m=sw.arrays(s)
            self.assertEqual(a.shape,(s.bands,s.height,s.width))
            for (x,y,w,h),bands in sw.windows(s):
                for b in bands:
                    part=review.plane(s,b,(x,y,w,h))
                    self.assertEqual(sha256(a[b,y:y+h,x:x+w].astype(
                        a.dtype.newbyteorder("<"),copy=False).tobytes()).hexdigest(),part["samples"])
                    self.assertEqual(sha256(m[b,y:y+h,x:x+w].tobytes()).hexdigest(),part["mask"])
            for case in sw.CASES:
                for box,expected in zip(sw.regions(s,case),review.answers(s,case),strict=True):
                    x,y,w,h=box
                    for b,values in enumerate(reversed(expected)):
                        source=a[b,y:y+h,x:x+w][m[b,y:y+h,x:x+w]>0]
                        wanted=[source.sum(dtype=np.float64),source.size,
                                source.min() if source.size else None,source.max() if source.size else None]
                        self.assertEqual(wanted,values,(s.name,b,box))

    def test_reference_mutations_and_preserved_failures(self):
        s=sw.IMAGES[-1]
        tables=[]
        archive={}
        for case in sw.CASES:
            rows=copy.deepcopy(review.answers(s,case))
            key=sw.signature(rows)
            archive[key]=rows
            for threads,mode in sw.ORDERS:
                tables.append(dict(case=case,threads=threads,order=mode,reader=review.NATIVE,answer=key))
        raw=copy.deepcopy(review.raw_reference(s))
        case=dict(raw=dict(reader=review.NATIVE,values=raw),tables=tables)
        self.assertEqual(review.summarize(s,case,archive,set())["problems"],[])
        raw[6]["parts"][0]["mask"]="0"*64
        raw[3]={"error":"EngineError"}
        bad=copy.deepcopy(archive[tables[1]["answer"]])
        bad[12][0][2]="changed"
        tables[1]["answer"]=sw.signature(bad)
        archive[tables[1]["answer"]]=bad
        del tables[-1]["answer"]
        tables[-1]["error"]="RuntimeError"
        result=review.summarize(s,case,archive,set())
        for key in ("failed_windows","wrong_windows","wrong_tables","changed_order","failed_tables","wrong_bands"):
            self.assertEqual(result["counts"][key],1)
        self.assertIn(["window",6,0,["mask"]],result["problems"])
        self.assertIn(["shallow",4,"forward",[[12,1]]],result["problems"])
        tables.pop()
        self.assertRaises(ValueError,review.summarize,s,case,archive,set())

    def test_empty_and_mismatched_results(self):
        empty=[[[0,0,None,None]]]
        self.assertEqual(review.compare_rows([[[None,0,None,None]]],empty),[])
        for bad in ([None,1,None,None],[None,0,1,None],[1,0,None,None]):
            self.assertEqual(review.compare_rows([[bad]],empty),[[0,1]])
        self.assertRaises(ValueError,review.compare_rows,[],empty)
        self.assertRaises(ValueError,review.compare_rows,[[]],empty)

    def test_native_tiff_round_trip(self):
        # Optional fixture validation alone. No measured backend or engine is imported.
        try:
            import rasterio
        except ModuleNotFoundError:
            self.skipTest("The TIFF writer requires the optional fixture environment")
        with tempfile.TemporaryDirectory() as d:
            for s in sw.IMAGES:
                path=Path(d)/(s.name+".tif")
                result=sw.encode(s,path)
                self.assertGreaterEqual(result["first_block"]["clears"],1)
