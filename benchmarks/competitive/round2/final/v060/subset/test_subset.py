"""Independent checks for strict cutoffs, recorded cases and the public verdict."""
from collections import Counter, defaultdict
import csv
from fractions import Fraction
from statistics import median
import unittest

from candidate516 import HERE, OLD, SHA, BASE
from review516 import local, read_json
from query_review import bindings
from select516 import REPLICAS, store_rows, key
from repeats516 import primary, LIMIT
from replay516 import decide


def table(name,folder=HERE):
    with (folder/(name+".csv")).open(newline="") as src:
        return list(csv.DictReader(src))


def cell(r):
    return r["case"],r["shape"],int(r["cpus"]),r.get("reference","rc-direct")


class Rules(unittest.TestCase):
    def trial(self,values):
        # Synthetic ratios only for boundary tests. No input to any report.
        groups = {}
        for i,(tag,ratios) in enumerate(zip(("fresh-belgium",*REPLICAS),values,strict=True)):
            rows = [dict(**entry,run=i,current_ms=1,reference_ms=1) for entry in store_rows()]
            groups[tag] = rows,[],{key(r):ratios for r in rows}
        return primary(groups)

    def test_strict_primary_rule(self):
        normal = [Fraction(1)]*21
        at = [LIMIT]*21
        above = [LIMIT+Fraction(1,10**9)]*21
        below = [LIMIT-Fraction(1,10**9)]*21
        for draws,k in [([at,at,at],0),([above,above,above],4),([normal]*3,4),
                        ([normal,normal,below],0),([normal,normal,at],0)]:
            s = self.trial(draws)
            self.assertEqual((s["cleared"],s["n"],s["rank"]),(k,63,22))
            self.assertEqual(bool(s["issues"]),k<4)
        one_bad = self.trial([normal,normal,below])["rows"][0]
        self.assertEqual(one_bad["lower"],1.)
        self.assertFalse(one_bad["cleared"])
        # Medians pass on all workers. The combined lower bound still fails.
        s = self.trial([below[:8]+normal[:13]]*3)
        self.assertEqual(s["cleared"],0)
        self.assertTrue(all(w["passes"] for w in s["rows"][0]["workers"]))
        self.assertLess(s["rows"][0]["lower"],20/21)

    def test_each_gate_can_hold(self):
        # Keep each blocker independent of what was observed on 516d5cc.
        admin = read_json(OLD/"summary.json")["admin"]
        results = admin["results"]
        admin["results"] = {k:results[k] for k in ("direct","auto","plan")}
        args = [dict(issues=[]),dict(geometry=dict(issues=[]),nodes=[]),admin,dict(errors=[]),
                dict(errors=[],wire_comparison=True),dict(errors=[]),dict(errors=[]),
                dict(matched=dict(simultaneous={}),byte=dict(simultaneous={})),
                dict(issues=[]),dict(cleared=4,issues=[]),dict(passed=[4,13]),dict(issues=[])]
        self.assertEqual(decide(*args)["verdict"],"GO")
        for group,name,value in [
            (args[0],"issues",["support"]), (args[1]["geometry"],"issues",["shape"]),
            (results["plan"],"identical",61), (results["auto"],"excludes_over_5",False),
            (args[3],"errors",["interop"]),(args[4],"errors",["HTTP"]),
            (args[5],"errors",["local mutation"]),(args[6],"errors",["late result"]),
            (args[7]["matched"],"simultaneous",dict(loss=1)),
            (args[7]["byte"],"simultaneous",dict(loss=1)),
            (args[8],"issues",["persistent loss"]),(args[9],"cleared",3),
            (args[9],"issues",["failed worker"]),(args[10],"passed",[4,12]),(args[11],"issues",["Direct"])]:
            with self.subTest(name=name,value=value):
                old = group[name]
                group[name] = value
                state = decide(*args)
                self.assertEqual(state["verdict"],"HOLD")
                self.assertTrue(state["issues"])
                group[name] = old

    def test_local_controls(self):
        results = local()
        self.assertEqual(results["errors"],[])
        for side in ["current","previous"]:
            row = results[side]
            self.assertEqual((row["mutations"],row["visits"],row["samples"],row["callbacks"]),
                             (98,384,7393,8))
            self.assertEqual(row["late_cache"],4 if side=="current" else 0)
        r = results["numeric"]
        self.assertEqual((r["calls_per_version"],r["slots_per_version"]),(320,236640))
        self.assertEqual((r["worst_absolute"],r["different_from_oracle"]),(0.,0))


class Evidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.s = read_json(HERE/"summary.json")

    def test_records(self):
        self.assertEqual((self.s["candidate"],self.s["baseline"]),(SHA,BASE))
        self.assertEqual(self.s["verdict"],"HOLD" if self.s["issues"] else "GO")
        records = read_json(HERE/"runs.json")
        self.assertEqual(len(records),self.s["study_count"])
        self.assertEqual(len({r[k] for r in records for k in ("source","review")}),62)
        self.assertEqual(self.s["release"]["passed"],[4,13])
        self.assertEqual(self.s["local"],local())
        self.assertEqual(self.s["bindings"],bindings())
        self.assertEqual(len(table("http")),65)
        self.assertEqual(len(table("cold")),12)
        self.assertEqual(len(table("builds")),84)
        self.assertEqual(len(table("readers")),576)
        self.assertEqual(len(table("edge256")),72)

    def test_all_selections(self):
        first = table("layouts")+table("direct")
        prior = {cell(r) for r in table("signals",OLD)}
        triggered = {cell(r) for r in first if float(r["ratio"])<20/21}
        approved = {cell(r) for r in first if r.get("reference")=="rc-skv"}
        self.assertEqual((len(first),len(prior),len(approved)),(432,25,72))
        selected = table("signals")
        self.assertEqual(len(selected),self.s["fresh"]["signals"])
        self.assertEqual(Counter(cell(r) for r in selected),Counter(prior|triggered|approved))
        self.assertEqual(sum(r["result"]=="loss" for r in selected),
                         self.s["fresh"]["result"].get("loss",0))
        for estimates,launches in [("signals","launches"),("supplemental","extra-launches"),
                                   ("direct-repeats","direct-launches"),("portability","portability-launches")]:
            groups = defaultdict(list)
            for row in table(launches):
                groups[cell(row),row["run"]].append(row)
            for rec in table(estimates):
                rows = groups.pop((cell(rec),rec["run"]))
                self.assertEqual(sorted(int(r["launch"]) for r in rows),list(range(21)))
                for side in ("current","reference"):
                    self.assertTrue(all(float(r[side+"_cpu_ms"])>0 and
                                        int(r[side+"_logical_read"])>=0 and int(r[side+"_physical_read"])>=0
                                        for r in rows))
                ratios = [float(r["ratio"]) for r in rows]
                self.assertAlmostEqual(float(rec["change_pct"]),(1/median(ratios)-1)*100,places=10)
                self.assertEqual(int(rec["launches_over_5"]),sum(x<20/21 for x in ratios))
                self.assertEqual(rec["result"]=="loss",float(rec["upper"])<20/21)
                for k,order in [("current_first_pct","method"),("reference_first_pct","reference")]:
                    part = [float(r["ratio"]) for r in rows if r["first"]==rec[order]]
                    self.assertIn(len(part),(10,11))
                    self.assertAlmostEqual(float(rec[k]),(1/median(part)-1)*100,places=10)
            self.assertEqual(dict(groups),{})

    def test_direct_and_gate_coverage(self):
        additional = table("direct-repeats")
        runs = {r["study"]:r["source"] for r in read_json(HERE/"runs.json")}
        losses = []
        required = {cell(r) for r in table("direct") if r["panel"]=="unseen"}
        self.assertEqual(len(required),24)
        for tag in ("fresh-direct-a","fresh-direct-b"):
            rows = [r for r in additional if int(r["run"])==runs[tag]]
            self.assertEqual(Counter(map(cell,rows)),Counter(required))
            losses.append({cell(r) for r in rows if float(r["upper"])<20/21})
        screen = self.s["direct_screen"]
        self.assertEqual(screen["workers"],[len(d) for d in losses])
        self.assertEqual(screen["both"],len(losses[0]&losses[1]))
        self.assertEqual(screen["one"],len(losses[0]^losses[1]))
        self.assertEqual(len(screen["issues"]),screen["both"])
        selected = table("signals")
        self.assertEqual(len(selected),101)
        main = {cell(r) for r in selected if float(r["upper"])<20/21 and
                (r["previous"]=="True" or r["same_layout"]=="True")}
        self.assertEqual(len(main),len(self.s["fresh"]["issues"]))
        for group in (screen,self.s["primary"],self.s["fresh"]):
            self.assertLessEqual(set(group["issues"]),set(self.s["issues"]))
        if main or screen["both"]:
            self.assertEqual(self.s["verdict"],"HOLD")
        prior = table("parent-direct")
        self.assertEqual(Counter(map(cell,prior)),Counter(required))
        original = {cell(r):r for r in table("direct",OLD)}
        for r in prior:
            self.assertEqual(r["change_pct"],original[cell(r)]["change_pct"])
            self.assertEqual(r["current_ms"],original[cell(r)]["default_ms"])
            self.assertEqual(r["reference_ms"],original[cell(r)]["reference_ms"])
        details = table("direct-costs")
        costs = {(cell(r),int(r["run"])):r for r in details}
        self.assertEqual(len(costs),len(details))
        for r in additional+[r for r in selected if r["panel"]=="unseen" and r["method"]=="direct"]:
            c = costs[cell(r),int(r["run"])]
            for k in ("current_ms","reference_ms","change_pct","result"):
                self.assertEqual(r[k],c[k])
            for side in ("current","reference"):
                self.assertGreater(float(c[side+"_logical_read"]),0)

    def test_unique_losses(self):
        ledger = table("ledger")
        first = table("layouts")+table("direct")
        all_keys = {cell(r) for r in first}
        self.assertEqual(len(all_keys),432)
        self.assertEqual(Counter(map(cell,ledger)),Counter(all_keys))
        main = {cell(r) for r in table("signals") if float(r["upper"])<20/21}
        other = Counter(cell(r) for r in table("direct-repeats") if float(r["upper"])<20/21)
        both = {k for k,n in other.items() if n==2}
        confirmed = main|both
        previous = {k for k in confirmed if k[-1] in ("rc-skv","rc-direct")}
        self.assertEqual(confirmed,{cell(r) for r in ledger if r["confirmed_by"]})
        self.assertEqual(previous,{cell(r) for r in ledger if r["regression"]=="True"})
        self.assertEqual(set(map(cell,table("direct")))&previous,
                         {k for k in previous if k[-1]=="rc-direct"})
        totals = self.s["losses"]
        self.assertEqual((len(confirmed),len(previous),len(main&both),len(both-main)),
                         tuple(totals[k] for k in ("confirmed","regressions","overlap","extra_only")))
        for tag,group in [("main","signals"),("a","direct-repeats"),("b","direct-repeats"),
                          ("c","portability"),("d","portability")]:
            source = {(cell(r),r["run"]):r for r in table(group)}
            for row in ledger:
                if not row[tag+"_run"]:
                    self.assertFalse(row[tag+"_result"])
                    continue
                entry = source[cell(row),row[tag+"_run"]]
                for field in ("current_ms","reference_ms","lower","upper","result","change_pct"):
                    self.assertEqual(entry[field],row[tag+"_"+field])

    def test_portability(self):
        main = [r for r in table("signals") if r["panel"]=="unseen"]
        tests = table("portability")
        checks = self.s["portability"]
        idx = {cell(r) for r in main}
        self.assertEqual((len(idx),len(tests),len(table("portability-costs"))),(36,72,108))
        lost = {cell(r) for r in main if float(r["upper"])<20/21}
        outcomes = []
        for run in (52736928251,52736936626):
            records = [r for r in tests if int(r["run"])==run]
            self.assertEqual(Counter(map(cell,records)),Counter(idx))
            outcomes.append({cell(r) for r in records if r["result"]=="loss"})
        self.assertEqual(len(lost),checks["main"])
        self.assertEqual(len(lost&outcomes[0]&outcomes[1]),checks["repeated_on_both"])
        self.assertEqual(len(lost&(outcomes[0]^outcomes[1])),checks["repeated_on_one"])
        self.assertEqual(len(lost-(outcomes[0]|outcomes[1])),checks["only_main"])
        self.assertEqual(len((outcomes[0]&outcomes[1])-lost),checks["other_both"])

    def test_gate_from_exported_launches(self):
        rows = table("launches")+table("extra-launches")
        checks = self.s["primary"]
        previous = {cell(r) for r in table("signals",OLD)
                    if r["result"]=="loss" and r["reference"]=="rc-skv"}
        self.assertEqual({cell(r) for r in checks["rows"] if r["primary"]},previous)
        self.assertEqual(len(previous),4)
        for rec in checks["rows"]:
            selected = [r for r in rows if cell(r)==cell(rec)]
            ratios = sorted(float(r["ratio"]) for r in selected)
            self.assertEqual((len(ratios),len({r["run"] for r in selected})),(63,3))
            self.assertEqual([ratios[i-1] for i in [22,32,42]],
                             [rec[k] for k in ("lower","ratio","upper")])
            worker_ok = all(median(float(r["ratio"]) for r in selected if int(r["run"])==w["run"])>20/21
                            for w in rec["workers"])
            self.assertEqual(rec["cleared"],worker_ok and ratios[21]>20/21)

    def test_store_read_volume(self):
        launches = table("launches")+table("extra-launches")
        last = [r for r in launches if cell(r)==("brussels_20_stores","last",1,"rc-skv")]
        self.assertEqual(len(last),63)
        self.assertEqual({(int(r["current_logical_read"]),int(r["reference_logical_read"]))
                          for r in last},{(2853023,2821773)})
        self.assertTrue(all(r["current_physical_read"]==r["reference_physical_read"]=="0" for r in last))

    def test_admin(self):
        rows = table("pairs")
        self.assertEqual(len(rows),186)
        for method,stats in self.s["admin"]["results"].items():
            group = [r for r in rows if r["method"]==method]
            self.assertTrue(all(r["identical"]=="True" for r in group))
            ratios = sorted(Fraction(r["previous_ms"])/Fraction(r["candidate_ms"])
                            for r in group if r["warmup"]=="False")
            self.assertEqual(len(ratios),61)
            self.assertEqual([float(ratios[i-1]) for i in (21,31,41)],
                             [stats[k] for k in ("lower","ratio","upper")])
        self.assertEqual(self.s["admin"]["conversions"]["actual"]["chunk_edge"],256)


if __name__=="__main__":
    unittest.main()
