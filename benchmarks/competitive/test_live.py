"""Verify the live protocol and its independent replay with no cloud requests."""
from copy import deepcopy
import json
from unittest import TestCase

from evidence import expected_order, read_json
import live
from live_call import adapter
from live_review import (COUNTERS, INPUTS, PROGRAM, WORLD_DIGEST, pack, title, validate)
from reproduce import CANDIDATE


class PublicObjects(TestCase):
    def setUp(self):
        tables = {INPUTS:{}}
        locked = read_json(live.DEFINITION)
        root = live.ROOT
        meta = dict(commit=CANDIDATE,cases=list(live.DESIGN),engines=list(live.ENGINES),boundary=live.BOUNDARY,
                    stage="secondary",cpus=[1],cpu_ids=[3],pairs=13,python="3.12.0",cpu_model="test",
                    library_sha256="b"*64,trials="c"*64,cache_mib=128,reference={},
                    module="1"*64,cogzilla="0.18.0",source=read_json(root/"env/sources.json")["cogzilla"]["sha256"],
                    gdal_lock=live.sha(root/"env/gdal-linux-64.lock"),registration=live.sha(root/"registration.json"),
                    scripts={k:live.sha(root/k) for k in live.SOURCE})
        tables[PROGRAM]=meta
        for name in live.DESIGN:
            ref={name:[dict(sum=30,count=10,mean=3,min=0,max=6)]}
            tables[INPUTS][name]=dict(source=dict(etag='"'+"d"*32+'-3"',bytes=12345),reference=ref,
                sha256=WORLD_DIGEST if name=="live_cover" else "0"*64,geometry=locked[name]["geometry"])
            meta["reference"][name]=live.digest(live.encode(ref))
            answer=dict(ids=[name],columns=[[30],[10],[3],[0],[6]])
            for i,key in enumerate(live.ENGINES):
                group=[]
                for j in range(14):
                    row = dict(rep=j,order=expected_order(meta,name,1,j).index(key),ok=True,status="ok",
                               affinity=[3],aggregate=answer)
                    row.update(dict(zip(COUNTERS,(56.482001456,146.0412488,43.976552,35.2788,172041864,0))))
                    group.append(row)
                tables.setdefault(title(name,i//2),{})[key]=pack(group,[3])
        self.tables=tables

    def test_receipt(self):
        self.assertEqual(len(self.tables),10)
        self.assertLess(max(len(json.dumps(v).encode()) for v in self.tables.values()),4060)
        data = validate(self.tables,CANDIDATE)
        self.assertEqual(len(data["cells"]),16)
        self.assertEqual(len(data["pairs"]),26)
        self.assertTrue(all(c["eligible"] and c["completed"]==13 and c["requests"] is None
                            and c["transferred"] is None for c in data["cells"]))
        self.assertTrue(all(p["ratio"]==1 for p in data["pairs"]))

    def test_errors_remain_visible(self):
        data=deepcopy(self.tables)
        entry=data[title("live_dem",3)]["cogzilla"]
        entry.update(errors=["No answer"])
        entry["runs"][2][2:]=["timeout",0]
        results=validate(data,CANDIDATE)
        excluded,=[c for c in results["cells"] if not c["eligible"]]
        self.assertEqual((excluded["completed"],excluded["status"]),(12,"timeout"))
        self.assertEqual(sum(p["verdict"]=="excluded" for p in results["pairs"]),2)

    def test_reject_changed_answers_order_or_identity(self):
        for k in ("commit","engines","cpus","source","registration","scripts","trials"):
            data=deepcopy(self.tables)
            data[PROGRAM][k]=""
            self.assertRaises(ValueError,validate,data,CANDIDATE)
        for k in ("values","runs"):
            data=deepcopy(self.tables)
            entry=data[title("live_cover",1)]["exact-feature"]
            if k=="values":
                entry["values"][0]["columns"][0]=[29]
            else:
                entry["runs"][-1][1]=100
            self.assertRaises(ValueError,validate,data,CANDIDATE)

    def test_immutable_origins_and_readers(self):
        self.assertRaises(ValueError,live.head,"https://example.org")
        self.assertRaises(ValueError,adapter,dict(engine="terrio",raster="http://example.org"))
        for key in live.ENGINES:
            cfg=adapter(dict(engine=key,raster=live.DEM))
            if key.startswith("skarve"):
                self.assertEqual(cfg["raster"]["location"],live.DEM)
                self.assertNotIn("allow_http",cfg["raster"]["http"])
                self.assertEqual("fused_open" in cfg["raster"]["http"],key.endswith("tuned"))
            elif key.startswith(("gdal","exact")):
                self.assertEqual(cfg["raster"],"/vsicurl/"+live.DEM)
            else:
                self.assertEqual(cfg["raster"],live.DEM)
