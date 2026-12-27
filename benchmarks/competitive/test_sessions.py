from copy import deepcopy
import math
import unittest

from sessions import group_answers, assess, HORIZON, DESIGNS, TO_COG, SETTINGS, COG_SHA, POP
from agreement import MANIFEST
from session_review import chart_groups, check_cost, crossings, compare, curves, design, trajectory


class WholeSessions(unittest.TestCase):
    def test_original_and_owned_cannot_share_a_starting_point(self):
        for tag,(horizon,engines,cpus) in DESIGNS.items():
            m=dict(design=tag,category="sessions",boundary="reuse",stage="secondary",cache_mib=128,
                   engines=engines,horizon=horizon,cases=list(horizon),cpus=cpus,
                   conversion=SETTINGS if tag=="repeat-tiles" else None,
                   source=COG_SHA if tag=="repeat-owned" else MANIFEST["rasters"][POP]["sha256"])
            self.assertEqual(design(m),(horizon,engines))
            self.assertEqual(set(TO_COG).issubset(engines),tag=="repeat-tiles")
            for change in (dict(source="bad"),dict(horizon={}),dict(design="ad hoc"),dict(cpus=[1]),
                           dict(conversion={}),dict(engines=engines[:-1])):
                self.assertRaises(ValueError,design,dict(m,**change))

    def test_each_prefix_compares_one_plan_and_charges_the_conversion(self):
        from pathlib import Path
        from unittest.mock import patch
        from reporting import page, session_table
        ledger={k:[a]*13 for k,a in {"skarve":[4,8],"skarve-skv":[5,6],"terrio":[3,9],
                                    "gdal-feature":[5,8],"terrio-cog":[6,7],"skarve-cog":[4,5]}.items()}
        with patch("session_review.eligible_sessions",return_value=[("three",4,None,ledger)]):
            samples=list(curves(Path("repeat-tiles"),{"horizon":{"three":2}}))
        target=[r for r in samples if r["target"]=="skarve-skv"]
        rows={r["rival"]:r for r in target if r["calls"]==2}
        self.assertEqual(rows["best-per-round"]["rival_ms"],8)
        self.assertEqual(rows["best-paid-per-round"]["rival_ms"],7)
        self.assertEqual(rows["best-per-round"]["best_direct"],"gdal-feature")
        self.assertEqual(rows["best-per-round"]["sustained"],2)
        self.assertIsNone(rows["skarve-cog"]["first"])
        self.assertIn("best-paid-per-round",page(session_table(list(rows.values()))))
        batch, = chart_groups(samples)
        # If Terrio's repacked file is the target, it cannot also be its own
        # best paid competitor. Each target has its own hindsight trajectory.
        self.assertEqual(batch["totals"]["best-paid-per-round@skarve-skv"],[3,7])
        self.assertEqual(batch["totals"]["best-paid-per-round@terrio-cog"],[3,8])
        for r in samples:
            path = batch["plans"][r["target"]][r["rival"]]
            i = r["calls"]-1
            self.assertEqual(batch["totals"][path["total"]][i],r["rival_ms"])
            self.assertEqual(batch["totals"][r["target"]][i],r["target_ms"])
            self.assertEqual([path["lo"][i],path["hi"][i]],r["pointwise"])
            for k in ("ratio","cheaper"):
                self.assertEqual(path[k][i],r[k])
            for k in ("first","sustained"):
                self.assertEqual(path[k],r[k])
        for bad in (samples[:-1], samples+samples, samples[1::-1]+samples[2:],
                    [dict(samples[0],target_ms=-1),*samples[1:]]):
            self.assertRaises(ValueError,chart_groups,bad)

    def test_strict_crossing_and_reversal(self):
        for hits, expected in (([],(None,None)), ([False]*7,(None,None)), ([True]*9,(1,1)),
                               ([False,True,True,False],(2,None)), ([True,False,True,False,True,True],(1,5))):
            self.assertEqual(crossings(hits),expected)
        target = [[3,4,8,9]]*13
        rival = [[3,5,7,10]]*7+[[2,3,4,5]]*6
        records = compare(target,rival)
        self.assertEqual([r["cheaper"] for r in records],[0,7,0,7])
        self.assertEqual(records[0]["ratio"],1)
        self.assertEqual(records[0]["first"],2)
        self.assertEqual(records[0]["sustained"],4)
        self.assertAlmostEqual(records[-1]["ratio"],10/9)
        self.assertRaises(ValueError,compare,target,rival[1:])
        self.assertRaises(ValueError,compare,target,rival[1:]+[[10]])

    def test_all_visits_count(self):
        entries = [dict(ids=[str(i)],columns=[[i]]) for i in range(25)]
        joined = group_answers("visit",entries*3)
        self.assertEqual(len(joined),3)
        self.assertEqual(joined[1]["columns"],[list(range(25))])
        self.assertRaises(ValueError,group_answers,"visit",entries[:-1])
        self.assertRaises(ValueError,group_answers,"visit",entries[:-1]+[joined[0]])
        class Gate:
            def check(self, table):
                return {"valid":False, "reason":"Known mismatch"}
        x = dict(case="visit",tables=entries,query_ms=[1]*25,open_inputs_after=0,ok=True)
        result = assess(x,"visit",25,Gate())
        self.assertEqual(result["status"],"invalid")
        self.assertNotIn("tables", result)

    def test_bill_exactly_one_build_and_all_queries(self):
        calls = HORIZON["thirty"]
        row = dict(status="ok",workload="thirty",engine="skarve-skv",open_inputs_after=0,
                   query_ms=[0.1]*calls, check=dict(groups=calls,checked=calls,different_answers=1),
                   preparation=dict(ms=2,verification_ms=5,bytes=42,sha256="0"*64))
        row["ms"] = row["time_ms"] = math.fsum([2,*row["query_ms"]])
        check_cost(row)
        charged=dict(row,engine="terrio-cog")
        self.assertRaises(ValueError,check_cost,charged)
        check_cost(dict(charged,preparation=dict(row["preparation"],sha256=COG_SHA)))
        path = trajectory(row)
        self.assertEqual(path[0],2.1)
        self.assertEqual(path[-1],row["time_ms"])
        for bad in [dict(ms=2),dict(time_ms=row["ms"]+5),dict(engine="skarve"),dict(preparation=None),
                    dict(query_ms=[1]*calls),dict(query_ms=[1]*2),dict(open_inputs_after=1)]:
            self.assertRaises(ValueError,check_cost,{**row,**bad})
        partial = deepcopy(row)
        partial["check"]["groups"] -= 1
        self.assertRaises(ValueError,check_cost,partial)
        visits = dict(row,workload="visit",query_ms=[1]*75,
                      check=dict(groups=3,checked=75,different_answers=1),ms=77,time_ms=77)
        check_cost(visits)
        visits["query_ms"][30] = math.nan
        self.assertRaises(ValueError,check_cost,visits)


if __name__ == "__main__":
    unittest.main()
