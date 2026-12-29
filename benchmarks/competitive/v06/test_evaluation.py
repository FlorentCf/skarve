"""Offline regression tests of the scoring rules. No engines or input downloads."""
from fractions import Fraction
from pathlib import Path
import sys
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parent))
import audit
from contract import BASE, HEAD, TYPES, select, resolved
import depth_review
import design as d
import gate_review
import inference
import ledger

class Scoring(unittest.TestCase):
    def test_denominators(self):
        slots={}
        for panel,names in d.CASES_BY_GROUP.items():
            sources={name:dict(bands=4) for name in names}
            keys=list(audit.expected_rows(panel,sources))
            slots[panel]=len(keys)
            self.assertEqual(len(keys),len({(k,row[2]) for k,row in keys}))
            self.assertTrue(all(0<=row[2]<=row[6] for _,row in keys))
        self.assertEqual(slots,dict(primary=4032,fixed=4312,arrivals=2160,coverage=2940,sparse=2744,
                                    startup=756,belgium=7392,known=7392,unseen=7392))
        self.assertEqual(sum(slots.values()),39120)

    def test_schedules(self):
        for k,n in [(k,d.REUSE) for k in ("bundle","arrivals","fixed")]:
            self.assertTrue(set(n)<=set(d.readers(k)))
        self.assertEqual(3,inference.index(21,ledger.ALPHA))
        self.assertEqual(2,inference.index(21,Fraction(1,40*306)))
        self.assertEqual(len({(p,c,n,r) for p in ("fixed","arrivals") for c in [1,4]
                              for n in d.CASES_BY_GROUP[p] for r in d.readers(p)
                              if d.family(p,"plan",r,4)}),54)

    def test_active_exclusions(self):
        cells=[]
        clocks={}
        for method in d.readers("fixed"):
            cells.append(dict(engine=method,case="three",cpus=1,selection="all",panel="fixed",
                              run=123,first_failure="unavailable",eligible=method!="geohalo-ram"))
            if method!="geohalo-ram":
                clocks["fixed","three","all",1,method]=([[5.,6.,8.,9.]]*21,0.)
        rows,breaks=ledger.compare(dict(sources={"three":{"bands":1}},cells=cells,clocks=clocks))
        family=[r for r in rows if r["scope"]=="specialist"]
        self.assertEqual(len(family),3)
        self.assertEqual([r["verdict"] for r in family].count("excluded"),1)
        self.assertTrue(all(r["horizon"]==4 for r in family))
        self.assertFalse(any(r["loss_over_5"] for r in rows))
        self.assertTrue(all(r["observed_sustained"] is None for r in breaks))

    def test_pairing_not_ratio_of_medians(self):
        stat=ledger.pair([1.,10.,100.]*4+[10.],[1.,1.,100.]*4+[10.])
        self.assertEqual(stat["ratio"],1.)
        self.assertNotEqual(stat["rival_ms"]/stat["target_ms"],stat["ratio"])
        with self.assertRaises(ValueError):
            ledger.pair([1.]*12,[1.]*13)
        with self.assertRaises(ValueError):
            ledger.pair([1.]*12+[0.],[1.]*13)

    def test_thresholds(self):
        eq=ledger.pair([21.]*21,[20.]*21,family=True)
        self.assertFalse(eq["loss_over_5"])
        self.assertEqual("equivalent",eq["verdict"])
        for x,y,verdict in [(22.,20.,"loss"),(19.,20.,"win"),(30.,30.,"equivalent")]:
            r=ledger.pair([x]*21,[y]*21,family=True)
            self.assertEqual(r["verdict"],verdict)
            self.assertEqual(r["loss_over_5"],verdict=="loss")
        inconclusive=ledger.pair([10.]*21,[8.]*12+[12.]*9,family=True)
        self.assertEqual(inconclusive["verdict"],"inconclusive")
        self.assertTrue(inconclusive["loss_over_5"])

    def test_strict_costs(self):
        for a,b,p,q,first,last in [(12,2,1,2,12,12),(5,5,3,2,None,None),
                                    (4,5,3,2,1,None),(3,3,2,2,None,None),
                                    (4,4,2,3,2,2),(4,5,2,3,1,1)]:
            self.assertEqual(ledger.strict_crossing(a,b,p,q),(first,last))
        self.assertEqual(ledger.crossings([False,True,False,True]),(2,4))
        self.assertEqual(ledger.crossings([True,False,False,False]),(1,None))
        self.assertEqual(ledger.later([[19,21,24,28]]),[3])

    def test_layouts(self):
        for dtype,n in TYPES.values():
            self.assertEqual(resolved(dtype,{}),resolved(dtype,{"predictor":"auto"}))
            self.assertEqual(resolved(dtype,{"codec":"none"})["predictor"],"none")
            self.assertEqual(resolved(dtype,{"predictor":"none"})["predictor"],"none")
            self.assertEqual(resolved(dtype,{},previous=True)["predictor"],"none")
            for shape in ("all","first","last","spread"):
                ids=select(n,shape)
                self.assertEqual(len(ids),len(set(ids)))
                self.assertTrue(all(0<i<=n for i in ids))
        self.assertEqual(select(20,"spread"),[20,1,14,7])

    def test_layout_costs(self):
        readings={k:0 for k in (*audit.METER,"logical_write")}
        prefix=("known","stack","last",4)
        build=dict(source="A",method="auto",cpus=4,valid=True,bytes=1000,logical_digest="A",
                   ms=10,samples_ms=[9,11,10],**readings,**resolved("float32",{}))
        cell=dict(panel="known",case="stack",selection="last",cpus=4,run=1234,engine="auto",
                  eligible=True,first_failure=None,bands=[3],features=5,ms=3,**readings)
        series=dict(builds=[build],cells=[cell],sources={"stack":dict(source="A",bands=3)},
                    clocks={(*prefix,"auto"):([[3.]]*13,10.),(*prefix,"direct"):([[5.]]*13,0.)})
        row,=ledger.layout_costs(series)
        self.assertEqual(row["first"],6)
        self.assertEqual(row["first_observed"],row["sustained_observed"])
        self.assertEqual(row["first_observed"],6)
        self.assertEqual(row["by_build"],[5,6,6])
        self.assertEqual(row["auto_over_query"],1.)
        self.assertEqual(row["direct_over_paid"],5/13)
        series["clocks"][*prefix,"direct"]=([[2.]]*13,0.)
        row,=ledger.layout_costs(series)
        self.assertIsNone(row["first"])
        self.assertIsNone(row["paired_first"])
        self.assertIsNone(row["sustained_observed"])

    def test_charge(self):
        row=dict(status="ok",ok=True,check=dict(valid=True,mismatches=0,null_mismatches=0,slots=1,
                 max_scaled=0,answer_sha256="b"*64),time_ms=2,ms=2,client_ms=3,rss_mib=40,
                 cpu_ms=2,logical_read=0,physical_read=0,open_inputs_after=0,assigned_cpus=[1],
                 observed_cpus=[1],mapped=HEAD,build_ms=.5,native_build_ms=.1,retained_bytes=9,
                 query_ms=[],through_ms=[1.99])
        args=[dict(cpu_ids=[1,2,3,4]),"primary","three","all",1,"plan",dict(count=1,fields=["sum"],bands=1)]
        self.assertIsNone(audit.validation(*args,row))
        for override in [dict(mapped=BASE),dict(build_ms=4),dict(open_inputs_after=1),dict(observed_cpus=[1,2])]:
            with self.assertRaises(ValueError):
                audit.validation(*args,{**row,**override})

    def test_gate_findings(self):
        v=gate_review.score()
        for key in ("ties","contacts","layers","stacks"):
            self.assertFalse(v[key]["issues"])
        self.assertEqual(v["contacts"]["rows"],26100)
        self.assertTrue(v["identity"]["file_matches_renamed"])
        self.assertFalse(v["identity"]["file_matches_reordered"])
        self.assertEqual(len(v["identity"]["issues"]),3)
        self.assertFalse(v["identity"]["has_budget_parameter"])
        self.assertEqual(v["stacks"]["legacy"],8)
        self.assertEqual(v["stacks"]["verified"],52)

    def test_depth(self):
        v=depth_review.score()
        for key in ("multi","projection","area"):
            self.assertFalse(v[key]["issues"])
        self.assertEqual(v["multi"]["rows"],3240)
        self.assertFalse(v["multi"]["fresh_differences"])
        self.assertIn("error",v["projection"]["reject"])
        self.assertEqual(*v["projection"]["binding"])
        for direction in ("north","west"):
            rows=v[direction]
            self.assertEqual(rows["rows"],2100)
            self.assertEqual(len(rows["issues"]),14)
            self.assertEqual(sum(r["wrong"] for r in rows["issues"].values()),168)
            for name,obs in rows["onsets"].items():
                padded=name.startswith("16/")
                self.assertEqual(set(obs.values()),{9 if padded else 5})
                for missed in rows["missed_above_four"][name].values():
                    self.assertEqual(missed,[5,6,7,8] if padded else [])
                for k,raw in rows["controls"][name].items():
                    should=int(k)>4 and (int(k)>8 or not padded)
                    self.assertEqual(raw["max"],8192 if should else None)
                    self.assertEqual(raw["sum"],8192*int(k)*2**-32 if should else 0)
                    if "count" in raw:
                        self.assertEqual(raw["count"],int(k)*2**-32 if should else 0)

if __name__=="__main__":
    unittest.main()
