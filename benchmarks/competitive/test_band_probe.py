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

class Review(unittest.TestCase):
    def test_exact_projection_covers_every_field_without_changing_the_gate(self):
        from band_review import consistency
        tables={}
        def capture(numbers):
            raw=json.dumps(dict(ids=["A"],columns=[[x] for x in numbers]),separators=(",",":"))
            digest=hashlib.sha256(raw.encode()).hexdigest()
            tables[digest]=raw
            return digest
        whole=capture(range(20))
        ordered=capture([*range(15,20),*range(5)])
        different=capture([*range(15,20),0,1,2,3,4.0])
        common=dict(case="landsat",method="direct",cpus=1,eligible=True)
        rows=[dict(**common,selection="all",answers=[whole]),
              dict(**common,selection="spread",answers=[ordered],bands=[4,1])]
        consistency(rows,tables)
        self.assertTrue(rows[1]["identical_projection"])
        rows[1]["answers"]=[different]
        consistency(rows,tables)
        self.assertFalse(rows[1]["identical_projection"])
        self.assertTrue(rows[1]["eligible"])
        self.assertEqual(rows[1]["from_full"],[ordered])
        missing=[dict(**common,selection="last",bands=[4],answers=[])]
        consistency(missing,tables)
        self.assertNotIn("identical_projection",missing[0])

    def test_summary_retains_all_cells_and_includes_exact_parity(self):
        import band_review as review
        pairs=[]
        for n in b.CASES:
            for c in b.CPUS:
                for s in b.SHAPES:
                    for other in ("default",b.REFERENCE,"direct"):
                        for k in ["direct",*b.settings(20)]:
                            if k!=other:
                                pairs.append(dict(case=n,cpus=c,selection=s,other=other,target=k,
                                                  n=b.REPS,ratio=1.1,pointwise=[1,1.3]))
        for v,r in enumerate(q for q in pairs if q["target"]=="direct" and q["other"]=="default"):
            if v==0:
                r.update(n=0)
            if v in (1,2):
                r.update(ratio=.8,pointwise=[.7,.9])
            if v==3:
                r.update(ratio=1.2,pointwise=[1.1,1.3])
        report=list(review.coverage(pairs))
        self.assertEqual(len(report),24)
        row=report[0]
        self.assertEqual([row[k] for k in ("above","below","eligible","excluded")],[1,2,47,1])
        self.assertEqual((row["least"]["ratio"],row["most"]["ratio"]),(.8,1.2))
        self.assertRaises(ValueError,list,review.coverage(pairs[:-1]))
        self.assertRaises(ValueError,list,review.coverage(pairs+pairs[:1]))
        self.assertRaises(ValueError,list,review.coverage([*pairs[:-1],dict(pairs[-1],n=3)]))

    def test_builds_must_be_complete_and_in_order(self):
        import band_review as review
        records=[]
        plans={f:b.settings(b.MANIFEST["rasters"][f]["bands"]) for f in b.GRIDS}
        for raster,plan in plans.items():
            n=b.MANIFEST["rasters"][raster]["bands"]
            for cpu in b.CPUS:
                for rep in range(1,4):
                    for i,key in enumerate(b.schedule(raster,cpu,rep)):
                        records.append(dict(raster=raster,cpus=cpu,rep=rep,order=i,key=key,
                           status="ok",sha256="b"*64,fields={"bands":n,"byte_length":111},
                           ms=rep,cpu_ms=2,logical_read=4,logical_write=2,physical_read=0,
                           bytes=111,rss_mib=2,actual=plan[key] or plan["band256"]))
        groups=review.build_groups(records,plans)
        self.assertEqual(len(groups),64)
        self.assertTrue(all(v["times"]==[1,2,3] for v in groups.values()))
        records[0]["status"]="failed"
        self.assertEqual(sum(v["valid"] for v in review.build_groups(records,plans).values()),63)
        self.assertRaises(ValueError,review.build_groups,records+records[:1],plans)
        self.assertRaises(ValueError,review.build_groups,records[1:],plans)
        records[1]["order"]=5
        self.assertRaises(ValueError,review.build_groups,records,plans)

    def test_no_pruning_slow_builds_or_bad_rounds(self):
        import band_review as review
        self.assertEqual(len(list(review.planned())),6048)
        builds={}
        batches={}
        stem=("stress.tif","stack","last",4)
        for key,ms in (("direct",4),("band256",2),("default",5)):
            if key!="direct":
                builds[stem[0],4,key]=dict(valid=True,ms=10,times=[9,10,11],bytes=300)
            batches[stem+(key,)]=[dict(rep=i,ms=ms if i else 150,status="ok",cpu_ms=15,client_ms=16,
                                        check={"answer_sha256":"a"*64,"max_scaled":0},rss_mib=20,
                                        logical_read=12,physical_read=0) for i in range(14)]
        cells,pairs=review.summarize(builds,batches)
        self.assertEqual([r["ms"] for r in cells],[4,2,5])
        def direct(pairs,key):
            return next(p for p in pairs if p["target"]==key and p["other"]=="direct")
        p=direct(pairs,"band256")
        self.assertEqual((p["ratio"],p["first_cheaper"],p["observed"]),(2,6,6))
        self.assertIsNone(direct(pairs,"default")["first_cheaper"])
        batches[stem+("band256",)][3]["status"]="invalid"
        rows,pairs=review.summarize(builds,batches)
        self.assertEqual([r["eligible"] for r in rows],[True,False,True])
        self.assertEqual(direct(pairs,"band256")["n"],0)
        builds[stem[0],4,"default"]["valid"]=False
        self.assertFalse(review.summarize(builds,batches)[0][-1]["eligible"])
        batches[stem+("direct",)].pop()
        self.assertRaises(ValueError,review.summarize,builds,batches)
