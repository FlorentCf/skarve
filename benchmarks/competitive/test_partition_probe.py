from collections import Counter
from fractions import Fraction as F
import unittest

from affine_oracle import area
import partition_probe as p


class PartitionChecks(unittest.TestCase):
    def test_exact_area_and_all_four_positive_parts(self):
        for _,spec in p.cases():
            poly,mass=p.fixture(spec)
            ring=[tuple(map(F,v)) for v in poly["coordinates"][0][:-1]]
            self.assertEqual(area(ring,0,0,p.SIDE,p.SIDE),sum(mass))
            for cut in p.CUTS:
                pieces=[area(ring,x,p.SIDE-y-h,w,h) for x,y,w,h in p.windows(cut)]
                self.assertTrue(all(v>0 for v in pieces))
                self.assertEqual(sum(pieces),sum(mass))
                if cut==p.MID:
                    self.assertEqual([pieces[i] for i in [2,3,1,0]],mass)
            expected=p.truth(spec)
            self.assertEqual(F(expected["count"]),sum(mass))
            self.assertEqual(F(expected["sum"]),sum(v*m for v,m in zip(p.LEVELS,mass)))

    def test_ties_tenths_and_perturbed_mass(self):
        for w,h in p.SIZES:
            def ref(shape):
                return p.truth((shape,w,h))
            self.assertEqual(ref("rectangle")["ranks"],[1,1,9,500,8192])
            self.assertEqual(ref("diamond")["ranks"],[1,1,9,500,8192])
            self.assertEqual(ref("tenths")["ranks"],[1,9,9,500,500])
            self.assertEqual(ref("tenths")["majority"],9)
            self.assertEqual((ref("short")["median"],ref("short")["majority"]),(9,1))
            self.assertEqual((ref("tall")["median"],ref("tall")["majority"]),(500,500))

    def test_merge_orders_and_negative_controls(self):
        self.assertEqual(len(set(p.ORDERS)),24)
        self.assertEqual(len(p.plan()["cases"]),15)
        orders=[]
        class Source:
            def carve(self,poly,**opts):
                return {"bands":[{"values":opts["metrics"]}]}

            def carve_partial(self,poly,shard_window,**opts):
                return shard_window

            def merge_partials(self,parts):
                orders.append(parts)
                if len({tuple(x) for x in parts})!=len(parts):
                    raise ValueError("Duplicate window")
                return dict(bands=[dict(value=1)],complete=len(parts)==4)

        src=Source()
        ref={}
        report=p.measure(src,src,{},ref)
        self.assertEqual(len(orders),52)
        self.assertEqual(len(report["splits"]),2)
        for group in report["splits"]:
            self.assertEqual(group["duplicate"]["error"],"ValueError")
            self.assertFalse(ref[group["omitted"]["answer"]]["complete"])
            self.assertEqual(len(group["ordered"]),24)
            self.assertTrue(all(ref[x["answer"]]["complete"] for x in group["ordered"]))
            self.assertEqual(len(set(x["answer"] for x in group["ordered"])),1)
        self.assertEqual(Counter(map(len,orders)),{4:48,3:2,5:2})

class ReviewTests(unittest.TestCase):
    def test_large_diamond_evidence_on_the_initial_build(self):
        import partition_review as reader
        raw=reader.read_json(reader.BASE/"probes.json")
        self.assertEqual(raw["candidate"],reader.CANDIDATE)
        key="diamond_225_215"
        ref=reader.exact(("diamond",225,215))
        self.assertEqual([ref[k] for k in ("sum","count","median","majority")],[210479625,96750,9,1])
        for batch in raw["passes"]:
            for trials in batch.values():
                whole=trials[key]["whole"]["answer"]
                result=reader.response(raw["answers"][whole],False)
                self.assertEqual([result[k] for k in reader.ADDITIVE],[210479625,96750]+[24187.5]*4)
                self.assertEqual([result[k] for k in reader.DISCRETE],[1,9,500,8192,8192,500,500])

    def fixture(self):
        import copy
        inputs={k:dict(sha256="0"*64) for k in p.FORMATS}
        for key,row in inputs.items():
            if key.startswith("skv"):
                row["edge"]=int(key[3:])
            else:
                row["block"]=[128,p.SIDE if key=="strips" else 128]
        answers={}
        def add(band,flag):
            info=dict(band=band,complete=flag)
            code=p.digest(info)
            answers[code]=info
            return dict(answer=code)
        cases={}
        for name,spec in p.cases():
            r=p.truth(spec)
            v=dict(covered_cell_equivalents=r["count"],fractional_sum=r["sum"],
                   median=r["median"],majority=r["majority"],
                   categories=dict(values=list(p.LEVELS),covered_cell_equivalents=r["masses"],
                                   tie_rule="smallest_numeric_value"),
                   quantiles=dict(values=r["ranks"],probabilities=p.Q,exact_rank=True,method="inverted_cdf"))
            whole=add(v,True)
            cases[name]=dict(whole=whole,ranks=whole,splits=[
                dict(cut=cut,parts=["ok"]*4,ordered=[whole]*24,
                     omitted=add(v,False),duplicate={"error":"EngineError"}) for cut in p.CUTS])
        return dict(plan=p.plan(),inputs=inputs,answers=answers,
                    passes=[{k:copy.deepcopy(cases) for k in p.FORMATS} for _ in range(p.REPEATS)])

    def test_scoring_all_orders(self):
        import partition_review as reader
        data=self.fixture()
        output=reader.review(data)
        self.assertTrue(output["identical"])
        for row in output["summary"]:
            self.assertEqual(row["merged"],2880)
            for k in ("splits","omitted_incomplete","duplicate_rejected"):
                self.assertEqual(row[k],120)
            for k in ("wrong","differs","failed","order_changes","bundle_changes","incomplete"):
                self.assertEqual(row[k],0)
        data["passes"][1]["tiles"]["diamond_2_5"]["splits"][0]["ordered"].pop()
        self.assertRaises(ValueError,reader.review,data)

    def test_order_changes_and_omissions_are_separate_from_accuracy(self):
        import partition_review as reader
        data=self.fixture()
        sample=data["passes"][0]["skv64"]["diamond_2_5"]
        sequence=sample["splits"][1]
        ref=data["answers"][sample["whole"]["answer"]]["band"]
        edited=dict(band=dict(ref,median=500),complete=False)
        key=p.digest(edited)
        data["answers"][key]=edited
        sequence["ordered"][-1]={"answer":key}
        sequence["omitted"]=sample["whole"]
        sequence["duplicate"]=sample["whole"]
        sequence["ordered"][0]={"error":"RuntimeError"}
        output=reader.review(data)
        self.assertFalse(output["identical"])
        row=output["summary"][0]
        self.assertEqual(row["merged"],2879)
        self.assertEqual(row["disagree"],{"median":1})
        self.assertEqual(row["fields"],{"median":1})
        self.assertEqual((row["order_changes"],row["incomplete"],row["failed"]),(1,1,1))
        self.assertEqual((row["omitted_incomplete"],row["duplicate_rejected"]),(119,119))
        data["answers"][key]["complete"]=True
        self.assertRaises(ValueError,reader.review,data)

    def test_small_roundoff_is_reported_as_a_change(self):
        import partition_review as reader
        ref=reader.exact(("diamond",2,5))
        new=dict(ref,count=ref["count"]+2**-40)
        self.assertEqual(reader.changes(ref,new),["count"])
        wrong,worst=reader.compare(new,ref)
        self.assertFalse(wrong)
        self.assertGreater(worst,0)
        self.assertEqual(reader.compare(dict(ref,p50=ref["p50"]+2**-40),ref)[0],["p50"])
