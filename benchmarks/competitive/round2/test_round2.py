"""Offline checks for the round-two arithmetic, identity controls and paired schedules."""
from collections import Counter
import contextlib
from fractions import Fraction
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parent))
import records as rec
import admin_review as admin
import check_keys
import check_step
import gate_audit
import gate_scores
import geometry_review
import identity_review
import inference
import ledger
import measurements as m
import plan_cases
import provenance2
import support_oracle


class Oracle(unittest.TestCase):
    def test_exact_support(self):
        self.assertEqual(support_oracle.evaluate(),432)

    def test_actual_raster(self):
        for axis in check_step.AXES:
            tif,zones=check_step.fixture(axis,"mask",[5])
            pixels=support_oracle.valid_pixels(tif)
            self.assertEqual(list(pixels.values()),[8192])
            for f in zones["features"]:
                ring=f["geometry"]["coordinates"][0]
                self.assertEqual(support_oracle.weights(ring,pixels),{8192:Fraction(5,2**31)})

    def test_lower_median(self):
        for mode in check_step.MODES:
            for k in (0,1,3,4,5,6,7,8,9,10,22,23):
                full=check_step.expected("rank",mode,k)
                self.assertEqual(full["median"],8192 if k>4 else 7)
                self.assertEqual(full["count"],2+(k>4)*Fraction(k,2**31))

    def test_one_projection_cannot_replace_another(self):
        rows=[{"key":"zone","sum":0,"max":8192,"count":1}]
        for bad in ([],[{"key":"zone","sum":0}],[dict(rows[0],max=None)],[dict(rows[0],key="other")]):
            self.assertTrue(geometry_review.compare(bad,rows,ulp=True))

    def test_all_step_failures(self):
        data=geometry_review.steps()
        bad=gate_audit.step_failures(data)
        self.assertEqual(len(bad),528)
        self.assertEqual(Counter(r["ulp"] for r in bad),{5:132,6:132,7:132,8:132})
        with self.assertRaises(ValueError):
            gate_audit.step_failures(dict(data,issues=data["issues"][:-1]))

    def test_exact_wide_ids(self):
        _,data=rec.extra("round-identity")
        witness=data["results"]["cases"]["int64"]
        payload=identity_review.bytes_of(witness)
        keys=identity_review.decode_integers(payload)
        self.assertEqual(keys,plan_cases.WIDE)
        self.assertEqual(len(set(keys)),6)
        self.assertEqual(len(set(map(float,keys))),4)
        with self.assertRaises(ValueError):
            identity_review.bytes_of(dict(witness,sha256="0"*64))

    def test_node_status(self):
        with tempfile.TemporaryDirectory() as working, contextlib.redirect_stdout(io.StringIO()):
            report=check_keys.inputs(Path(working))
            self.assertEqual(check_keys.check(report),1)
            report["fromPython"]["int64"]={"error":"RangeError"}
            self.assertEqual(check_keys.check(report),2)
            records=[dict(text=str(k)) for k in plan_cases.WIDE]
            report["fromPython"]["int64"]=dict(records=records,columns=records,unique=6,
                                                values=plan_cases.expected("decimal"))
            self.assertEqual(check_keys.check(report),0)

    def test_changed_budget(self):
        _,raw=rec.extra("round-identity")
        data=raw["results"]
        self.assertEqual(sum(identity_review.budgets(data).values()),40)
        self.assertEqual(sum(identity_review.budgets(data["node"],node=True).values()),14)
        data["limits"][0]["reply"]={"bytes":1}
        with self.assertRaises(ValueError):
            identity_review.budgets(data)

    def test_type_preservation(self):
        _,raw=rec.extra("round-identity")
        table=raw["results"]["cases"]["base"]["disk"]
        table["values"][1]["flag"]=1
        with self.assertRaises(ValueError):
            identity_review.verify_table(table,"base")


class Protocol(unittest.TestCase):
    def test_single_library_probes_do_not_change_either_rc_roster(self):
        from public_review import DIAGNOSTICS, EXPERIMENTS, PROBE_STUDIES
        self.assertEqual(len(PROBE_STUDIES),len(set(PROBE_STUDIES)))
        self.assertEqual(set(PROBE_STUDIES)-set(DIAGNOSTICS)-set(EXPERIMENTS),set(rec.NEW))
        for folder in ("rc","recheck"):
            directory=rec.ROOT/"data"/folder/"public"
            actual={p.name for p in directory.iterdir() if (p/"probes.json").is_file()}
            self.assertEqual(actual,set(DIAGNOSTICS)-({"versions"} if folder=="rc" else set()))

    def test_candidates(self):
        self.assertEqual(ledger.HEAD,rec.SHA)
        self.assertEqual(ledger.BASE,rec.RC)
        self.assertEqual(admin.PREVIOUS,rec.read_json(rec.ARCHIVED/"handoff.json")["engine"]["commit"])
        self.assertEqual(len({ledger.BASE,ledger.HEAD,admin.PREVIOUS}),3)
        self.assertEqual(ledger.audit_decisions.location(rec.SHA),rec.PUBLIC/"family")
        self.assertEqual(ledger.audit_decisions.location(admin.PREVIOUS),rec.ARCHIVED/"public/family")
        with self.assertRaises(ValueError):
            ledger.audit_decisions.location("1"*40)

    def test_schedules(self):
        before=m.previous()
        self.assertEqual(Counter(k[0] for k in before),{"registered":306,"fixed":42,"arrivals":12})
        self.assertEqual(Counter(record["kind"] for record in before.values()),{"internal":18,"external":342})
        self.assertEqual(sum(r["verdict"]=="loss" and r["kind"]=="external" for r in before.values()),3)
        self.assertEqual(len(provenance2.DRIVERS),17)
        self.assertEqual(set(provenance2.DRIVERS),set(rec.GATES+rec.TIMED))

    def test_admin_slots(self):
        order=list(admin.schedule())
        self.assertEqual(Counter(k[0] for k,r in order),{"primary":532,"fixed":528})
        self.assertEqual(len({(k,r[2]) for k,r in order}),1060)
        self.assertEqual(len({k for k,r in order}),62)
        self.assertEqual(sum(r[2]>0 for k,r in order),998)
        self.assertEqual(admin.label("rc-skv"),"prior-auto")

    def test_reject_mixed_builds(self):
        folder=rec.ARCHIVED/"public/next-fixed"
        source=rec.read_json(folder/"probes.json")
        prev=next(r for r in source["trials"] if r["workload"]=="admin" and r["engine"]=="plan")
        meta=rec.read_json(folder/"receipt.json")
        # A real, complete plan row measured on the previous build.
        self.assertIsNone(admin.validate(meta,"fixed",prev["cpus"],"rc-plan",prev))
        with self.assertRaises(ValueError):
            admin.validate(meta,"fixed",prev["cpus"],"plan",prev)
        for key,bad in (("open_inputs_after",1),("observed_cpus",[999]),("build_ms",prev["ms"]),
                        ("query_ms",[0]*3),("check",dict(prev["check"],slots=416))):
            with self.assertRaises(ValueError):
                admin.validate(meta,"fixed",prev["cpus"],"rc-plan",dict(prev,**{key:bad}))

    def test_admin_recount(self):
        rows=admin.score()["comparisons"]
        self.assertEqual(m.admin_recount.check(rows),1108)
        with self.assertRaises(ValueError):
            m.admin_recount.check(rows[1:])
        index=next(i for i,row in enumerate(rows) if row["clock"]=="all-in" and row["target"]=="auto")
        rows[index]["ratio"]=1e-8
        with self.assertRaises(ValueError):
            m.admin_recount.check(rows)

    def test_skv_build(self):
        meta,outer=rec.extra("round-admin")
        raw=outer["results"]
        origin=admin.verify_inputs(meta,raw)
        self.assertEqual(len(admin.conversions(raw["builds"],origin)),4)
        raw["builds"][0]["actual"]["predictor"]="none"
        with self.assertRaises(ValueError):
            admin.conversions(raw["builds"],origin)

    def test_sign_intervals(self):
        cases=[(21,Fraction(1,20*54),3),(21,Fraction(1,40*306),2),(31,Fraction(1,40*306),5),
               (13,Fraction(1,20),3),(21,Fraction(1,20),6)]
        for n,alpha,k in cases:
            self.assertEqual(inference.index(n,alpha),k)
            self.assertEqual(inference.bounds(list(range(1,n+1)),alpha),[k,n+1-k])

    def test_paid_query(self):
        a,b=[Fraction(n) for n in (10,12)]
        bills=list(map(Fraction,(5,6,7)))
        r=m.conversion.assess(bills,[a]*21,[b]*21)
        self.assertEqual(r["target_ms"],16)
        self.assertEqual(r["ratio"],.75)
        self.assertEqual(r["query_ms"],10)
        self.assertTrue(r["loss_over_5"])
        self.assertEqual((r["observed_first"],r["observed_sustained"],r["model_first"]),(4,4,4))
        self.assertLess(r["ratio_high_fee"],r["ratio"])
        self.assertGreater(r["ratio_low_fee"],r["ratio"])
        gap=m.conversion.assess(bills,[a]*21,[a]*21)
        self.assertIsNone(gap["model_first"])
        self.assertIsNone(gap["observed_first"])
        reverse=m.conversion.assess(bills,[a]*21,[a+7,a-5]+[a]*19)
        self.assertEqual(reverse["observed_first"],1)
        self.assertIsNone(reverse["observed_sustained"])

    def test_strict_margin(self):
        edge=ledger.pair([21]*21,[20]*21,family=True)
        self.assertFalse(edge["loss_over_5"])
        self.assertEqual(edge["verdict"],"equivalent")
        uncertain=ledger.pair([10]*21,[9]*18+[11]*3,family=True)
        self.assertTrue(uncertain["loss_over_5"])
        self.assertEqual(uncertain["verdict"],"inconclusive")
        self.assertEqual(uncertain["pointwise_direction"],"loss")
        win=ledger.pair([10]*21,[11]*21,family=True)
        self.assertEqual(win["verdict"],"win")

    def test_paired_not_marginal(self):
        # The marginal medians coincide. In 14 of 21 matched rounds the rival costs twice as much.
        r=admin.check_pair([1,2,4]*7,[2,4,1]*7)
        self.assertEqual(r["ratio"],2)
        self.assertEqual(r["target_ms"],r["rival_ms"])
        self.assertEqual(r["verdict"],"descriptive")
        with self.assertRaises(ValueError):
            ledger.pair([1]*21,[1]*20,family=True)

    def test_eligibility(self):
        for panel in m.PANELS:
            for case in m.d.CASES_BY_GROUP[panel]:
                for n in (1,2,3,4):
                    for rival in m.d.readers(panel):
                        self.assertEqual(m.d.family(panel,"plan",rival,n),
                                         n==4 and rival in ("terrio-reducer","geohalo-ram","extractrs-ram"))
                        self.assertFalse(m.d.family(panel,"plan-skv",rival,n))
                        self.assertFalse(m.d.family("bundle","plan",rival,n))


if __name__=="__main__":
    unittest.main()
