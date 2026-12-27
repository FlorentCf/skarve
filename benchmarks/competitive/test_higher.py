import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from agreement import Check
from higher import CODES, COLUMNS, DESIGN, RECEIPT, ROSTER, verify
from higher_api import expand


class ExtendedGate(unittest.TestCase):
    def gate(self,kind,value):
        with TemporaryDirectory() as folder:
            f = Path(folder)/"answer.json"
            f.write_text(json.dumps({"a":[value]}))
            return Check(f,COLUMNS[kind])

    def test_only_empty_weighted_support_allows_missing_sum(self):
        for count in (0,1):
            mean = None if not count else 0
            gate = self.gate("weighted",dict(count=count,weighted_mean=mean,weighted_sum=0))
            for total in (None,0):
                result = gate.check(dict(ids=["a"],columns=[[total],[mean]]))
                self.assertEqual(result["valid"],count==0 or total==0)
            self.assertFalse(gate.check(dict(ids=["a"],columns=[[0],[0 if count==0 else None]]))["valid"])

    def test_exact_class_fields(self):
        gate = self.gate("classes",dict(count=.9,majority=21,minority=13,variety=2))
        for i in range(3):
            values = [[21],[13],[2]]
            self.assertTrue(gate.check(dict(ids=["a"],columns=values))["valid"])
            values[i][0] += 1e-10
            self.assertFalse(gate.check(dict(ids=["a"],columns=values))["valid"])

    def test_variable_length_shares_identified_by_code(self):
        expected = [.7,0.,.1]+[0.]*(len(CODES)-4)+[.2]
        self.assertEqual(expand([44,1,3],[.2,.7,.1]),expected)
        for codes,shares in (([44,1,44],[.2,.7,.1]),([0],[1]),([1],[])):
            self.assertRaises(ValueError,expand,codes,shares)

    def test_weight_build_and_key_checks(self):
        receipt = json.loads(RECEIPT.read_bytes())
        meta = dict(stage="secondary",category="higher",cases=list(DESIGN),engines=ROSTER,cpus=[1,4],
                    cache_mib=128,boundary="warm-files",
                    reference={k:v["sha256"] for k,v in receipt["cases"].items()},
                    weights=[dict(rep=i,cpus=1,file=receipt["weight"],ms=i,cpu_ms=i+.1) for i in (1,2,3)])
        self.assertEqual(verify(meta),2)
        self.assertRaises(ValueError,verify,dict(meta,weights=meta["weights"][1:]))
        self.assertRaises(ValueError,verify,dict(meta,reference={}))
        self.assertRaises(ValueError,verify,dict(meta,stage="primary"))
        self.assertRaises(ValueError,verify,dict(meta,engines=ROSTER[:-1]))
        self.assertEqual(DESIGN["moments_landsat"]["width"],12)
        self.assertEqual(DESIGN["weighted_admin"]["raster"],"night.tif")


class AdditionalOracle(unittest.TestCase):
    def test_arithmetic(self):
        import numpy as np
        from higher_oracle import aggregate
        x = np.ma.array([1.,3.,5.,8.],mask=[False,False,True,False])
        areas = np.array([.25,.75,.3,0.])
        m = aggregate(x,areas,"moments")
        self.assertEqual((m["count"],m["mean"],m["variance"]),(1,2.5,.75))
        self.assertAlmostEqual(m["stdev"],.75**.5)
        z = aggregate(x,areas,"weighted",np.array([3.,1.,1.,1.]))
        self.assertEqual((z["count"],z["weighted_mean"],z["weighted_sum"]),(1.5,2.,3.))
        no = aggregate(x,areas,"weighted",np.zeros(4))
        self.assertIsNone(no["weighted_mean"])
        self.assertEqual(no["weighted_sum"],0)
        self.assertRaises(ValueError,aggregate,x,areas,"weighted",-np.ones(4))
        self.assertEqual(aggregate(x,areas,"classes"),dict(count=1.,majority=3,minority=1,variety=2))
        shares = aggregate(x,areas,"shares")
        self.assertEqual(shares["frac_3"],.75)
        self.assertEqual(shares["frac_5"],0)
        self.assertEqual(sum(v for k,v in shares.items() if k.startswith("frac_")),1)
        self.assertRaises(ValueError,aggregate,x,np.array([.25,.25,0.,0.]),"classes")


if __name__=="__main__":
    unittest.main()
