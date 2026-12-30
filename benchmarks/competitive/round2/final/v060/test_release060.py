"""Sanity checks for the decision boundary and the exported comparisons."""
import csv
from fractions import Fraction
from statistics import median
import unittest

from candidate060 import HERE
from layout_score060 import compare, ROUNDS
from replay060 import decide, read_json
from review060 import automatic


def table(name):
    with (HERE/(name+".csv")).open(newline="") as stream:
        return list(csv.DictReader(stream))


class Review(unittest.TestCase):
    def test_public_http_reader_and_writer(self):
        import contextlib
        import io
        import os
        from pathlib import Path
        import tempfile
        from unittest.mock import patch
        import public_record
        import public_review as review
        import record060 as release

        self.assertTrue(set(review.RELEASE_HTTP).isdisjoint(review.PROBE_STUDIES))
        self.assertEqual(len(review.ALL_PROBES),len(set(review.ALL_PROBES)))
        for tag in review.RELEASE_HTTP:
            folder = HERE/"public"/tag
            actual = read_json(folder/"receipt.json")
            retained = review.read_artifact(folder,actual["run"],release.SHA)
            self.assertEqual(set(retained),{"receipt.json","probes.json"})
            # Exercise the recorder with disposable marker files. No engine is run.
            env = dict(STUDY=tag,ENGINE_SHA=release.SHA,GITHUB_SHA="a"*40,
                       GITHUB_RUN_ID="1",GITHUB_RUN_ATTEMPT="1")
            with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ,env):
                work = Path(tmp)
                binary = work/"engine/target/release"
                binary.mkdir(parents=True)
                for name in ("libraster_engine.so","skarve"):
                    (binary/name).write_text("test marker")
                (work/"engine.sha").write_text(release.SHA)
                (work/"probes.json").write_text('{"sample":true}')
                with patch.object(public_record.subprocess,"check_output",
                                  side_effect=["a"*40,"rustc test"]), contextlib.redirect_stdout(io.StringIO()):
                    release.record(work,work/"output")
                copy = review.read_artifact(work/"output",1,release.SHA)
                self.assertEqual(copy["probes.json"],(work/"probes.json").read_text())
                self.assertEqual(public_record.PROBE_STUDIES,review.PROBE_STUDIES)
                with patch.dict(os.environ,STUDY="round-step"), self.assertRaises(ValueError):
                    release.record(work,work/"other")

    def test_strict_margin(self):
        for elapsed, slower, result in ((1.05,False,"equivalent"),(1.05001,True,"loss"),
                                        (1.04999,False,"equivalent")):
            comparison = compare([elapsed]*ROUNDS,[1.0]*ROUNDS,360)
            self.assertEqual((comparison["slower_5"],comparison["result"]),(slower,result))

    def test_dimension_rule(self):
        for old in (True,False):
            for w,h in ((256,257),(257,256),(257,257)):
                for n,t in ((1,"float32"),(2,"uint8"),(2,"int8"),(2,"float32")):
                    small = (w,h,n,t)==(257,257,2,"float32") and not old
                    self.assertEqual(automatic(w,h,n,t,old=old),
                        (128 if small else 256,"byte_delta_v1" if t=="float32" else "none"))

    def test_gates_are_independent(self):
        s = read_json(HERE/"summary.json")
        # Use the measured admin distribution, but isolate each potential blocker.
        results = s["admin"]["results"]
        s["admin"]["results"] = {name:results[name] for name in ("direct","auto","plan")}
        args = [dict(issues=[]),dict(geometry=dict(issues=[]),nodes=[]),s["admin"],dict(errors=[]),
                [dict(errors=[],wire_comparison=True)],dict(matched=dict(simultaneous={}),
                byte=dict(simultaneous={})),dict(issues=[]),s["release"]]
        self.assertEqual(decide(*args)["verdict"],"GO")
        for group,key,value in [
                (args[0],"issues",["geometry"]), (results["plan"],"identical",61),
                (results["auto"],"excludes_over_5",False),
                (args[3],"errors",["interop"]), (args[4][0],"errors",["source changed"]),
                (args[5]["matched"],"simultaneous",dict(loss=1)),
                (args[5]["byte"],"simultaneous",dict(loss=1)),
                (args[6],"issues",["confirmed previous"]), (args[7],"passed",[4,12])]:
            with self.subTest(key=key):
                previous = group[key]
                group[key] = value
                state = decide(*args)
                self.assertEqual(state["verdict"],"HOLD")
                self.assertTrue(state["issues"])
                group[key] = previous

    def test_all_signals_retained(self):
        rows = table("layouts")+table("direct")
        def key(r):
            return r["panel"],r["case"],r["shape"],r["cpus"],r.get("reference","rc-direct")
        selected = {key(r):r for r in rows if float(r["ratio"])<20/21}
        signals = {key(r):r for r in table("signals")}
        launches = table("launches")
        self.assertEqual((len(rows),len(selected),len(launches)),(432,25,525))
        self.assertEqual(set(selected),set(signals))
        for k,r in signals.items():
            blocks = [b for b in launches if key(b)==k]
            self.assertEqual(sorted(int(b["launch"]) for b in blocks),list(range(21)))
            self.assertEqual(float(r["ratio"]),median(float(b["ratio"]) for b in blocks))
            for order,method in [("current_first_pct","method"),("reference_first_pct","reference")]:
                part = [float(b["ratio"]) for b in blocks if b["first"]==r[method]]
                self.assertIn(len(part),(10,11))
                self.assertAlmostEqual(float(r[order]),(1/median(part)-1)*100,places=10)
            self.assertEqual(r["initial_change"],selected[k]["change_pct"])
            self.assertEqual(r["initial_result"],selected[k]["result"])
            self.assertEqual(int(r["launches_over_5"]),sum(float(b["ratio"])<20/21 for b in blocks))

    def test_admin_pairs(self):
        for method in ("direct","auto","plan"):
            rows = [r for r in table("pairs") if r["method"]==method]
            self.assertEqual([int(r["rep"]) for r in rows],list(range(62)))
            ratio = median(Fraction(r["previous_ms"])/Fraction(r["candidate_ms"]) for r in rows[1:])
            a = read_json(HERE/"summary.json")["admin"]["results"][method]
            self.assertAlmostEqual(float(ratio),a["ratio"],places=12)


if __name__=="__main__":
    unittest.main()
