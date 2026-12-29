"""Offline regression tests of the scoring rules. No engines or input downloads."""
from fractions import Fraction
from collections import Counter
from pathlib import Path
import sys
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parent))
import audit
import blocks
import block_subsets
import changes
from contract import BASE, HEAD, TYPES, select, resolved
import depth_review
import extent_review
import horizon_review
import metadata_review
import design as d
import gate_review
import inference
import frontier
import ledger
import targets
import mask_review
import indexes
import positions
import positional_worker
import retention_review
import readers
import smoke_review
import tables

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

    def test_recheck_schedule(self):
        src={name:dict(bands=9) for name in positions.CASES}
        slots=list(audit.expected_rows("positions",src))
        self.assertEqual(len(slots),2016)
        self.assertEqual(len({(k,row[2]) for k,row in slots}),len(slots))
        self.assertEqual({k[-1] for k,row in slots},set(positions.READERS))
        self.assertTrue(all(k[2]=="spread" and row[0]==k[1]+"-spread" for k,row in slots))

    def test_partition_schedule(self):
        src={"landsat":dict(source="L",bands=4),"stack":dict(source="S",bands=20)}
        slots=list(audit.expected_rows("blocks",src))
        self.assertEqual(len(slots),1568)
        self.assertEqual(len({(k,row[2]) for k,row in slots}),1568)
        self.assertEqual({k[-1] for k,row in slots},set(blocks.READERS))
        self.assertEqual(len(list(audit.expected_builds("blocks",src))),24)
        self.assertTrue(all(row[0]==k[1]+"-"+k[2] for k,row in slots))

    def test_partition_checks(self):
        row={"b1_sum":123,"b2_sum":42,"b1_count":5,"b2_count":7}
        self.assertEqual(list(block_subsets.values(row,[4,1],["count","sum"])),
                         [(4,dict(count=5,sum=123)),(1,dict(count=7,sum=42))])
        audit.check_partition("stack",20,"all",dict(zonal_calls=2,source_windows=1))
        entry=dict(zonal_calls=3,source_windows=3,source_groups=[[4,1]]*3)
        audit.check_partition("landsat",4,"spread",entry)
        with self.assertRaises(ValueError):
            audit.check_partition("landsat",4,"first",entry)

    def test_columns(self):
        bands=[5,1,4,2]
        stats=["sum","count","mean"]
        for numbers,mode in [(bands,"source"),([1,2,3,4],"position")]:
            row={"id":7,**{f"b{i}_{field}":v for i in numbers for field,v in [("count",2),("sum",2*i)]}}
            ids,cols,how,fields=positional_worker.evaluate([row],bands,stats)
            self.assertEqual(ids,["7"])
            self.assertEqual([x[0] for x in cols[2::3]],numbers)
            self.assertEqual(how,mode)
            self.assertEqual(fields,sorted(row))
            audit.validate_schema("cogzilla-columns",dict(bands=5,fields=stats),"spread",
                                  dict(output_names=fields,column_mode=how,api_calls=1))
        with self.assertRaises(KeyError):
            positional_worker.evaluate([{"id":"a","b1_sum":3}],bands,stats)
        self.assertEqual(positional_worker.evaluate([{"id":"a","sum":0,"count":0}],[7],stats)[:3],
                         (["a"],[[0],[0],[None]],"single"))

    def test_mask_scalar(self):
        bands=list(mask_review.values())
        self.assertEqual([b["masked"] for b in bands],[-2410415084,1976963252])
        self.assertEqual([b["unmasked"] for b in bands],[-2561065886.5,2100523595.5])
        self.assertEqual([b["float32"] for b in bands],[-2561065984,2100523648])

    def test_derived_sources(self):
        src={name:dict(source=d.CASES[name]["raster"],bands=1) for name in d.PRIMARY}
        slots=list(audit.expected_rows("indexes",src))
        self.assertEqual(len(slots),6720)
        self.assertEqual(len({(k,row[2]) for k,row in slots}),len(slots))
        jobs=list(audit.expected_builds("indexes",src))
        self.assertEqual(len(jobs),102)
        for key,row in slots:
            group,name,shape,cpu,method=key
            if method.endswith("-cog"):
                self.assertIn(name,d.SUMS)
                self.assertEqual(audit.build_key(src[name],name,cpu,method),(src[name]["source"],cpu,"cog"))
            if method.startswith("numpy-"):
                self.assertEqual(name,"boxes")
        self.assertEqual([ledger.mark(k) for k in ("plan-cog","rc-direct-cog","gdal-raster-cog")],
                         ["internal","previous","external"])

    def test_price_windows(self):
        cost=frontier.price
        choices={"fast":cost(20,1),"medium":cost(8,3),"immediate":cost(0,7),
                 "dominated":cost(1,8),"also-dominated":cost(30,1)}
        self.assertEqual(frontier.ranges(choices),dict(fast=(7,None),medium=(3,5),immediate=(1,1),
                         dominated=(None,None),**{"also-dominated":(None,None)}))
        self.assertEqual(frontier.window(cost(0,.3),[cost(1,.2)]),(1,9))
        self.assertEqual(frontier.window(cost(1,.2),[cost(0,.3)]),(11,None))
        self.assertEqual(frontier.window(cost(1,1),[cost(1,1)]),(None,None))
        self.assertEqual(frontier.ranges({"only":cost(1,1)}),{"only":(1,None)})

    def test_windows_brute(self):
        import random
        rng=random.Random(741)
        for _ in range(45):
            pool={i:frontier.price(rng.randint(0,22),rng.randint(1,10)) for i in range(7)}
            actual=frontier.ranges(pool)
            for i,(fee,unit) in pool.items():
                points=[n for n in range(1,26) if all(fee+n*unit < a+n*b for j,(a,b) in pool.items() if j!=i)]
                want=((points[0],None if 25 in points else points[-1]) if points else (None,None))
                self.assertEqual(actual[i],want)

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

    def test_explicit_control_excludes_aliases(self):
        fixed=dict(panel="known",case="stack",selection="all",cpus=1,run=1234,bands=[1,2,3],eligible=True,
                   logical_digest="abc",bytes=300,query_ms=2,build_ms=7,**resolved("float32",{}))
        def candidate(engine,edge,query,paid):
            return dict(fixed,engine=engine,chunk_edge=edge,auto_over_query=query,auto_over_paid=paid)
        settings=[candidate("auto",256,1,1),candidate("default",256,1.3,1.3),
                  candidate("delta256",256,1.2,1.2),candidate("rc-skv",256,1.7,1.7),
                  candidate("delta128",128,1.1,.8),candidate("band64",64,1.05,1.5)]
        query,paid=targets.layout_choices({"layouts":settings})
        self.assertEqual(query["faster_controls"],["delta128"])
        self.assertEqual(paid["faster_controls"],["band64"])
        self.assertAlmostEqual(query["control_over_auto"],1/1.1)
        self.assertEqual(paid["auto_ms"],9)
        settings[1]["bytes"]+=1
        with self.assertRaises(ValueError):
            list(targets.layout_choices({"layouts":settings}))

    def test_loss_flags_do_not_mix_clocks(self):
        base=dict(panel="coverage",case="admin",cpus=1,selection="all",target="auto",
                  rival="burnscars",horizon=1,kind="external",scope="pointwise")
        query=dict(**base,clock="query",**ledger.pair([100.]*13,[95.1]*13))
        priced=dict(**base,clock="all-in",**ledger.pair([140.]*13,[95.1]*13))
        self.assertTrue(query["loss_over_5"])
        self.assertNotEqual(targets.cell_key(query),targets.cell_key(priced))
        a,b=targets.labels([query,priced])
        self.assertFalse(a["elapsed_reduction_over_5"])
        self.assertTrue(b["elapsed_reduction_over_5"])
        report=dict(primary=None,comparisons=[query,priced])
        self.assertEqual([r["losses_over_5"] for r in targets.outcomes(report)],[1,1])
        self.assertEqual(a["project"],"burnscars")
        overview=list(readers.decisions([query,priced]))
        self.assertEqual(len(overview),2)
        self.assertTrue(all(r["over_5"]==1 and r["loss"]==1 for r in overview))

    def test_endpoint_loss_tables(self):
        baseline=dict(panel="primary",target="direct",rival="prefix-direct",kind="external",clock="total",horizon=1)
        change=lambda **kwargs:dict(baseline,**kwargs)
        rows=[baseline,change(panel="arrivals",horizon=2),change(panel="bundle",horizon=4),
              change(panel="indexes",rival="prefix-map",clock="query"),change(kind="previous"),
              change(panel="sparse",rival="burn-parquet-index",clock="query"),
              change(panel="startup",clock="all-in"),change(panel="known",rival="terrio"),
              change(panel="fixed",clock="reuse",horizon=0,target="plan-disk")]
        self.assertEqual(list(tables.endpoint_signals(rows)),[
            ("main",rows[0]),("main",rows[2]),("prepared",rows[3]),("prepared",rows[5]),
            ("stacks",rows[7]),("main",rows[8])])

    def test_external_readers(self):
        codes=set(d.REG["primary"]["comparators"])
        for panel in (*d.CASES_BY_GROUP,"bundle","blocks","indexes","positions"):
            for name in audit.cases("arrivals" if panel=="bundle" else panel):
                for code in audit.roster(panel,name,5):
                    if ledger.mark(code)=="external":
                        codes.add(code)
        self.assertEqual(len(codes),55)
        self.assertTrue(codes<=readers.guide().keys())
        self.assertEqual(readers.project("terra-grid-cog"),"terra")
        self.assertEqual(readers.project("exact-feature"),"exactextract Python")
        self.assertEqual(readers.project("terrio-reducer"),"Terrio")
        self.assertEqual(readers.project("plan-skv"),"Skarve")

    def test_registered_counts(self):
        study=ledger.registered()
        self.assertEqual(study["blocks"],[])
        self.assertEqual(len(study["stages"]),306)
        self.assertEqual(len(study["decisions"]),306)
        self.assertEqual(len(study["claims"]),36)
        self.assertEqual(Counter(c["target"] for c in study["claims"] if c["all_eligible"]),
                         {"skarve":17,"skarve-skv":17})
        rows=study["decisions"]
        self.assertEqual(tables.counts([r for r in rows if r["kind"]=="internal"]),[12,0,1,5,0,2])
        for key in ("skarve","skarve-skv"):
            external=[r for r in rows if r["target"]==key and r["kind"]=="external"]
            self.assertEqual(tables.counts(external),[122,1,0,1,20,1])
            self.assertEqual({(r["case"],r["cpus"],r["rival"],r["verdict"]) for r in external
                              if r["n"] and r["verdict"]!="win"},
                             {("admin",1,"gdal-raster","loss"),("admin",1,"gdal-feature","inconclusive")})
        delta=changes.transitions(ledger.registered(BASE),study)
        self.assertEqual(Counter(r["current_verdict"] for r in delta if r["kind"]=="external"
                                 and r["prior_verdict"]=="loss"),{"win":22,"loss":2,"inconclusive":2})

    def test_trajectory_results(self):
        groups,rows=horizon_review.score()
        self.assertEqual(len(rows),10240)
        self.assertEqual(sum(r["loss_over_5"] for r in rows),1711)
        lookup={(r["cpus"],r["rival"]):r for r in groups}
        self.assertEqual(lookup[1,"extractrs-ram"]["observed_sustained"],20)
        for cpu,end,first in [(1,213,278),(4,59,74)]:
            trial=lookup[cpu,"terrio-reducer"]
            self.assertEqual(trial["lower_ranges"],[[1,end]])
            self.assertEqual(trial["loss_ranges"],[[first,1024]])
            self.assertIsNone(trial["observed_sustained"])

    def test_retention_sources(self):
        rows=retention_review.score()
        self.assertEqual(len(rows),108)
        self.assertTrue(all(r["eligible"] for r in rows))
        for r in rows:
            if r["engine"] in ("plan","plan-disk"):
                self.assertEqual(r["live_retained_bytes"],r["retained_bytes"])
            if r["engine"] in ("plan-disk","geohalo-npz"):
                self.assertGreater(r["side_bytes"],0)
                self.assertGreater(r["file_bytes"],0)
            self.assertGreaterEqual(r["fourth_peak"],r["before_peak"])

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

    def test_band64_tradeoff(self):
        study=ledger.analyze(("belgium","unseen"),include_registered=False)
        for panel,faster,slower in (("belgium","21 (21)","2 (1)"),("unseen","0 (0)","24 (24)")):
            results={r[1]:r[2:] for r in tables.recipe_counts(study,panel)}
            self.assertEqual(results["band64"][:3],[24,faster,slower])
            self.assertEqual(results["Auto aliases"][0],48)
            self.assertEqual(sum(r[0] for r in results.values()),192)
            explicit=[r for r in targets.layout_choices(study)
                      if r["panel"]==panel and r["clock"]=="query" and "band64" in r["faster_controls"]]
            self.assertEqual(len(explicit),int(faster.split()[0]))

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

    def test_isolated_far_endpoint(self):
        data=extent_review.score()
        for key in ("east","south"):
            obs=data[key]
            self.assertEqual(obs["rows"],1800)
            self.assertEqual(len(obs["issues"]),12)
            self.assertEqual(sum(r["wrong"] for r in obs["issues"].values()),144)
            for name,onset in obs["onsets"].items():
                long=name.startswith("10/")
                self.assertEqual(onset,9 if long else 5)
                self.assertEqual(obs["missed_above_four"][name],[5,6,7,8] if long else [])
        for key in extent_review.KINDS:
            self.assertFalse(data[key]["issues"])
            self.assertEqual(data[key]["verified"],9)
            self.assertEqual(data[key]["scalars"],500050)

    def test_band_identity_and_limits(self):
        s=metadata_review.score()
        self.assertFalse(s["issues"])
        self.assertEqual((s["verified"],s["legacy"],s["windows"],s["bands"]),(65,10,224,630))
        self.assertEqual((s["limits"],s["scalars"]),(145,22855602))
        self.assertEqual(s["peaks"]["read_predictor"],288768)
        self.assertEqual(s["peaks"]["write_predictor"],288768)
        self.assertEqual(s["peaks"]["write_memory_bound"],32<<20)

    def test_ranges(self):
        cases=[([],[]),([True],[[1,1]]),([False],[]),([True,False,True,True],[[1,1],[3,4]]),
               ([False,True,True,False],[[2,3]])]
        for flag,expected in cases:
            self.assertEqual(horizon_review.runs(flag),expected)

    def test_standalone(self):
        trial=smoke_review.review()
        self.assertEqual(trial["exit"],1)
        checks={r["origin"]:r for r in trial["results"]}
        self.assertEqual([checks[k]["numerical"] for k in (4000002,4194294)],[0,64])
        self.assertTrue(all(r["rows"]==288 and r["missing"]==108 for r in checks.values()))
        self.assertNotEqual(checks[4000002]["sha256"],checks[4194294]["sha256"])
        spot=smoke_review.spot
        self.assertEqual(len(spot.fixture(4194294)[0]),804)
        self.assertEqual(spot.expected("mask-10-5")["count"],Fraction(5,2**32))
        self.assertEqual(spot.expected("rank-10-4")["median"],7)
        self.assertEqual(spot.expected("rank-10-5")["median"],8192)

    def test_locked_controls(self):
        locked=gate_review.legacy()
        p=locked["probes"]
        self.assertTrue(p["identical"])
        for record in p["passes"]:
            self.assertEqual(record["ranks"]["table_rows"],2352)
            self.assertEqual(record["ranks"]["observed_rows"],392)
            self.assertFalse(any(v for k,v in record["ranks"].items() if k.endswith("_wrong")))
            self.assertTrue(all(not info["misses_over_4_ulp"] and not info["losses"]
                                for info in record["edges"].values()))
            self.assertTrue(all(not v["missing_above_4_ulp"] and not v["loses"]
                                for info in record["contacts"].values() for v in info["first"].values()))
            self.assertEqual(record["shards"]["verified_operations"],48)
            self.assertTrue(all(t["gets"]==[8,0] for t in record["shards"]["trials"]
                                if t["reader"] in ("carve","zonal_stats")))
            self.assertEqual(len(record["pairs"]),25)
            self.assertTrue(all(t["same_answer"] and t["same_bytes"] for t in record["pairs"]))
        self.assertEqual([r[1] for r in p["findings"]],[0,0,32]+[0]*15+[13,0,0,48])
        a=locked["affine"]
        self.assertEqual((a["rows"],a["wrong"],a["orientation"],a["failed"]),(18144,0,0,0))
        for r in locked["challenge"]["passes"]:
            self.assertFalse(r["exceptions"])
            self.assertEqual((r["codec"]["window_differences"],r["codec"]["table_differences"]),(0,0))
            self.assertEqual(r["codec"]["samples"],34987546)
            self.assertTrue(all(t["wrong_fields"]==0 for t in r["rank"].values()))
        for r in locked["partitions"]["summary"]:
            self.assertEqual((r["compared"],r["merged"]),(2880,2880))
            self.assertEqual((r["wrong"],r["failed"],r["whole"]["wrong"],r["ranks"]["wrong"]),(0,0,0,0))
        p=locked["prefixes"]
        self.assertFalse(p["changed"])
        self.assertTrue(p["identical_image_bytes"])
        self.assertTrue(all(r["windows"]==216 and r["tables"]==72 for r in p["passes"]))

if __name__=="__main__":
    unittest.main()
