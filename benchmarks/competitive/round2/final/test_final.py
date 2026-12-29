"""Offline regression tests for witness scoring, identity types and paired decision rules."""
from collections import Counter
import copy
import csv
import io
import json
import unittest
from unittest.mock import patch

# Resolve this replay before archived scorers add their directories.
import replay
import controls
from controls import rec, read_json
import cases
import transfer_review as t
import speed_review as s
import schedule
import release_gate
from target import HERE, PREVIOUS, SHA

class Numerical(unittest.TestCase):
    def test_sloped_fraction(self):
        results=cases.expect()
        self.assertEqual(len(results),12)
        for key,rows in results.items():
            self.assertEqual(len(rows),60)
            self.assertEqual(len({r["key"] for r in rows}),60)
            for r in rows:
                _,step,_=r["key"].split("/")
                positive=int(step)>4
                if key.endswith("rank"):
                    self.assertEqual(r["median"],8192 if positive else 7)
                if key.endswith("mask"):
                    self.assertEqual(r["max"],8192 if positive else None)

    def test_no_dropped_step(self):
        _,data=rec.extra("round-step")
        changed=copy.deepcopy(data)
        changed["results"]["cases"].pop("north-mask")
        with patch.object(rec,"extra",return_value=({},changed)), self.assertRaises(ValueError):
            controls.step()

    def test_wrong_local_max(self):
        meta,data=rec.extra("round-step")
        call=data["results"]["cases"]["north-mask"]["trials"]["tif/1/fresh"]
        row,=[r for r in call if r["key"]=="far-5"]
        row["max"]=None
        with patch.object(rec,"extra",return_value=(meta,data)):
            self.assertEqual(controls.step()["wrong"],1)

    def test_exact_integer_view_needed(self):
        meta,data=rec.extra("round-identity")
        for path in ("records","columns"):
            data["results"]["node"]["fromPython"]["int64"][path][0]["type"]="number"
        with patch.object(rec,"extra",return_value=(meta,data)):
            self.assertIn("Node signed/unsigned key, type, sum or count",controls.keys()["issues"])

    def test_old_witness_is_checked(self):
        meta,data=rec.extra("round-identity")
        data["original_keys"]["stdout"][-1]="wrong key"
        with patch.object(rec,"extra",return_value=(meta,data)):
            self.assertTrue(controls.keys()["issues"])

    def test_broken_damage_control(self):
        meta,data=rec.extra("round-identity")
        data["results"]["damage"]["checksum"]["reason"]="version"
        with patch.object(rec,"extra",return_value=(meta,data)),self.assertRaises(ValueError):
            controls.keys()

class WideKeys(unittest.TestCase):
    def test_boundary_and_nested_values(self):
        for sign in (-1,1):
            value=sign*2**53
            self.assertEqual(t.js(value-sign),value-sign)
            self.assertEqual(t.js({"i":[value]}),{"i":[{"bigIntText":str(value)}]})
            self.assertFalse(t.same(float(value),value))
        self.assertFalse(t.same(1,True))
        self.assertEqual(len(set(cases.KEYS)),16)

    def test_csv(self):
        out=io.StringIO()
        rows=[]
        writer=csv.DictWriter(out,fieldnames=cases.NAMES+["sum","count"])
        writer.writeheader()
        for f in cases.mixed()["features"]:
            r=dict(**f["properties"],sum=42,count=1)
            rows.append(r)
            writer.writerow(dict(r,nest=json.dumps(r["nest"])))
        self.assertTrue(t.table_ok(t.exported(out.getvalue(),"csv"),rows))
        bad=out.getvalue().replace("9007199254740993","9007199254740992")
        self.assertFalse(t.table_ok(t.exported(bad,"csv"),rows))

    def test_typed_columns(self):
        a=dict(id=2**63+1,safe=42,nested=[False,{"x":2**64-1}],sum=10,count=1)
        self.assertTrue(t.table_ok([t.js(a)],[t.js(a)]))
        for bad in [dict(a,id=str(a["id"])),dict(a,safe="42"),
                    dict(a,nested=[False,{"x":float(2**64-1)}])]:
            self.assertFalse(t.table_ok([t.js(bad)],[t.js(a)]))

    def test_typed_array_index(self):
        want=[{"key":t.js(2**63),"sum":11},{"key":"ten","sum":10}]
        got={"key":[t.js(2**63),"ten"],"sum":{"0":11,"1":10}}
        self.assertTrue(t.columns_ok(got,want))
        for bad in [{"0":11,"2":10},{"0":10,"1":11},{"0":"11","1":10},
                    {"0":11},{"0":11,"1":10,"2":None}]:
            self.assertFalse(t.columns_ok(dict(got,sum=bad),want))
        self.assertFalse(t.columns_ok(dict(got,key=[float(2**63),"ten"]),want))

    def test_mixed_roundtrips(self):
        raw=read_json(rec.PUBLIC/"final-transfer/probes.json")["mixed"]
        for version,entry in raw.items():
            self.assertEqual(t.binding(version,entry)["issues"],[])
            view=entry["observed"]["views"]["pythonCopy"]
            view["columns"]["nest"][0]["id"]=float(-2**63)
            self.assertEqual(t.binding(version,entry)["issues"],["pythonCopy columns"])
            entry["observed"]["exports"]["native.json"]="[]"
            self.assertIn("native.json",t.binding(version,entry)["issues"])

    def test_failed_release_assignments(self):
        current=read_json(release_gate.FILE)
        attempts=read_json(HERE/"queue.json")
        self.assertTrue(release_gate.previous_attempts(current,attempts))
        attempts[0]["gaps"][0]["steps"]=1
        with self.assertRaises(ValueError):
            release_gate.previous_attempts(current,attempts)


    def test_single_install_retry(self):
        current=read_json(release_gate.FILE)
        attempts=read_json(HERE/"queue.json")
        prev,=[r for r in attempts if "successful" in r]
        self.assertEqual(len(prev["successful"]),12)
        self.assertEqual(prev["gaps"][0]["id"],162736456748)
        prev["successful"][0]["completed_at"]=None
        with self.assertRaises(ValueError):
            release_gate.previous_attempts(current,attempts)


class Design(unittest.TestCase):
    def test_complete_order(self):
        seq=list(schedule.schedule())
        self.assertEqual(len(seq),372)
        for r in range(62):
            block=seq[6*r:6*r+6]
            self.assertEqual([(i,j) for i,j,_,_ in block],[(r,j) for j in range(6)])
            self.assertEqual(set(x[2] for x in block),set(schedule.PATHS))
            for a,b in zip(block[::2],block[1::2],strict=True):
                self.assertEqual(a[2],b[2])
                self.assertEqual({a[3],b[3]},{SHA,PREVIOUS})
        first=Counter((k,v) for i,j,k,v in seq if i and not j%2)
        self.assertEqual(sorted(first.values()),[30,30,30,31,31,31])

    def test_limit(self):
        self.assertEqual(s.inference.index(61,s.ALPHA),21)
        self.assertTrue(s.endpoint([(1,1)]*61)["excludes_over_5"])
        self.assertFalse(s.endpoint([(20,21)]*61)["excludes_over_5"])
        self.assertEqual(s.endpoint([(20,22)]*61)["verdict"],"loss")
        self.assertEqual(s.endpoint([(22,20)]*61)["verdict"],"win")
        self.assertEqual(s.endpoint([(2,1)]*30+[(1,2)]*31)["verdict"],"inconclusive")
        with self.assertRaises(ValueError):
            s.endpoint([(1,1)]*60)

    def test_pairing(self):
        rows=[(10,9)]*21+[(5,20)]*20+[(15,17)]*20
        self.assertEqual(s.endpoint(rows)["ratio"],15/17)

    def test_guard_incomplete_distribution(self):
        data=read_json(release_gate.FILE)
        w,=[w for w in data["workflows"] if w["path"].endswith("build-wheels.yml")]
        w["jobs"]=[j for j in w["jobs"] if j["name"]!="macos-arm64"]
        w["conclusion"]="success"
        self.assertFalse(release_gate.status(data)["ready"])

    def test_guard_mixed_revision(self):
        data=read_json(release_gate.FILE)
        data["workflows"][0]["head_sha"]=PREVIOUS
        with self.assertRaises(ValueError):
            release_gate.status(data)


class PublicMeasurements(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.meta=rec.validated(s.ADMIN)
        cls.raw=read_json(rec.PUBLIC/s.ADMIN/"probes.json")

    def test_trial_rejection(self):
        raw=copy.deepcopy(self.raw)
        single,four=s.verify_input(raw,self.meta)
        t=raw["trials"][0]
        for field,bad in (("rep",1),("mapped","other"),("open_inputs_after",1),
                          ("observed_cpus",[0,1]),("ms",0.0),("ok",False)):
            with self.subTest(field=field),patch.dict(t,{field:bad}),self.assertRaises(ValueError):
                s.verify_trials(raw,self.meta,single,four)
        table=raw["tables"][t["check"]["answer_sha256"]]
        table["ids"][1]=table["ids"][0]
        with self.assertRaises(ValueError):
            s.verify_trials(raw,self.meta,single,four)

    def test_generation_and_logical_identity(self):
        sample=copy.deepcopy(self.raw["builds"])
        self.assertEqual(len(s.conversions(sample)["samples"][SHA]),3)
        sample[2]["fields"]["logical_digest"]="0"*64
        with self.assertRaises(ValueError):
            s.conversions(sample)

    def test_recompute_pairs(self):
        from fractions import Fraction
        from math import comb
        timing,pairs=s.calculate(self.meta,self.raw)
        self.assertEqual(len(pairs),186)
        csv_pairs=list(csv.DictReader(io.StringIO(replay.csv_text(pairs))))
        self.assertEqual(sum(r["warmup"]=="True" for r in csv_pairs),3)
        # Exact two-sided sign tail with Bonferroni correction across three paths.
        def family(i):
            return 6*Fraction(sum(comb(61,k) for k in range(i)),2**61)
        self.assertLessEqual(family(21),Fraction(1,20))
        self.assertGreater(family(22),Fraction(1,20))
        for key,row in timing["results"].items():
            ratios=sorted(Fraction(p["previous_ms"])/Fraction(p["candidate_ms"])
                          for p in csv_pairs if p["method"]==key and p["warmup"]=="False")
            self.assertEqual(len(ratios),61)
            self.assertEqual([float(ratios[k]) for k in (20,30,40)],
                             [row["lower"],row["ratio"],row["upper"]])

    def test_decision_is_conditional(self):
        timing,_=s.calculate(self.meta,self.raw)
        def verdict(ready=True):
            return replay.decide({"issues":[]},{"nodes":[],"geometry":{"issues":[]}},
                                 timing,{"ready":ready})["verdict"]
        self.assertEqual(verdict(False),"HOLD")
        for r in timing["results"].values():
            r.update(excludes_over_5=True,identical=62)
        timing["matches_archive"]=dict.fromkeys(schedule.PATHS,True)
        self.assertEqual(verdict(),"GO")
        with patch.dict(timing["results"]["plan"],excludes_over_5=False):
            self.assertEqual(verdict(),"HOLD")
        with patch.dict(timing["results"]["auto"],identical=61):
            self.assertEqual(verdict(),"HOLD")
        with patch.dict(timing["matches_archive"],direct=False):
            self.assertEqual(verdict(),"HOLD")


if __name__=="__main__":
    unittest.main()
