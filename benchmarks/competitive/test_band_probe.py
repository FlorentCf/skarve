"""Lock the scope of the separate band transfer test without querying an engine."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import band_probe as b
import band_worker as w


class BandSelection(unittest.TestCase):
    def test_exact_roster(self):
        self.assertEqual(len(b.CASES),6)
        self.assertEqual(set(b.references()),set(b.CASES))
        self.assertEqual(sum(len(b.settings(20))*len(b.CPUS)*b.BUILDS for _ in b.GRIDS),192)
        self.assertEqual(len(b.CASES)*len(b.CPUS)*len(b.SHAPES)*9*(b.REPS+1),6048)
        for raster in b.GRIDS:
            n=b.MANIFEST["rasters"][raster]["bands"]
            self.assertEqual(b.settings(n)["row64"]["band_group"],n)
            for k,options in b.settings(n).items():
                if k!="default" and (n==20 or not k.startswith("row")):
                    self.assertIn(options,b.layouts.LAYOUTS.values())
            for cpu in b.CPUS:
                for rep in range(1,b.BUILDS+1):
                    self.assertCountEqual(b.schedule(raster,cpu,rep),b.settings(n))
            for shape in b.SHAPES:
                ids=b.selection(n,shape) or list(range(1,n+1))
                self.assertEqual(len(ids),len(set(ids)))
                self.assertTrue(all(1<=k<=n for k in ids))

    def test_order_and_original_column_names(self):
        for shape in b.SHAPES:
            chosen=b.selection(20,shape)
            ids=chosen or list(range(1,21))
            fields=["sum"]
            cfg=dict(selected=chosen,bands=20,fields=fields,cpus=1,zones="z",raster="r")
            def answer(z,r,f,**kwargs):
                self.assertEqual((z,r,f),("z","r",fields))
                self.assertEqual(kwargs.get("bands"),chosen)
                self.assertEqual(kwargs["threads"],1)
                self.assertEqual(kwargs["output"],"records")
                row={"zone_id":"z1"}
                for k in reversed(ids):
                    row["sum" if len(ids)==1 else f"band_{k}_sum"]=k
                return [row]
            with patch.dict("sys.modules",skarve=SimpleNamespace(zonal_stats=answer)):
                self.assertEqual(w.setup(cfg)(),(["z1"],[[n] for n in ids],[]))

    def test_oracle_has_to_be_projected_in_request_order(self):
        payload=json.dumps({"z1":[dict(count=1,sum=k) for k in range(1,21)]})
        tables={}
        with tempfile.TemporaryDirectory() as d:
            check=b.Record(b.gate(Path(d),"stack","spread",payload),tables)
            table=dict(ids=["z1"],columns=[[20],[1],[14],[7]])
            result=check.check(table)
            self.assertTrue(result["valid"])
            self.assertEqual(result["slots"],4)
            self.assertEqual(check.check(table),result)
            self.assertEqual(len(tables),1)
            key,raw=next(iter(tables.items()))
            self.assertEqual(hashlib.sha256(raw.encode()).hexdigest(),key)
            self.assertFalse(check.check(dict(table,columns=sorted(table["columns"])))["valid"])
            self.assertEqual(len(tables),2)
            self.assertRaises(ValueError,b.gate,Path(d),"stack","last",'{"z1":[]}')
        self.assertEqual(w.column_keys([4],["mean"]),["mean"])
        self.assertEqual(w.column_keys([4,1],["min","max"]),
                         ["band_4_min","band_4_max","band_1_min","band_1_max"])
