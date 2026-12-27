"""Audit clocks directly against the unaggregated trials and public answer receipts."""
from copy import deepcopy
from statistics import median
import unittest

from agreement import ROOT
from evidence import read_json
import live_review
from paired_clocks import compare, contrasts
from reproduce import CANDIDATE


def sample(boundary="http"):
    x,y = [{"case":"file","cpus":1,"engine":name,"eligible":True,"planned":13,
            "compute_ms":ms,"client_ms":total,"boundary":boundary,"status":"ok"}
           for name,ms,total in [("a",2,12),("b",4,6)]]
    q = 0.5 if boundary=="cold" else 2
    pair = dict(case="file",cpus=1,series="fake",target="a",rival="b",n=13,
                boundary=boundary,ratio=q,pointwise=[q,q])
    calls = [dict(workload="file",engine=cell["engine"],cpus=1,rep=i,ok=True,status="ok",
                  boundary=boundary,ms=cell["compute_ms"] if i else 1,client_ms=cell["client_ms"])
             for i in range(14) for cell in (x,y)]
    return dict(name="fake",cells=[x,y],pairs=[pair]),calls


class ClockPair(unittest.TestCase):
    def test_keep_both_clocks_and_ignore_warmup_for_speed(self):
        for boundary, main in [("cold","process"),("http","query")]:
            report, attempts = sample(boundary)
            result, = contrasts(report,reversed(attempts))
            self.assertTrue(result["opposite_directions"])
            self.assertEqual(result["main_clock"],main)
            self.assertEqual((result["query_ratio"],result["process_ratio"]),(2,.5))
            self.assertEqual(result["process_pointwise"],[.5,.5])
            self.assertEqual(result["target_outside_query_ms"],10)
            self.assertEqual(result["query_lower_time_pairs"],13)

    def test_require_the_original_schedule_and_clocks(self):
        report, attempts = sample()
        for bad in (attempts[1:],attempts+[attempts[-1]],
                    [*attempts[:-1],dict(attempts[-1],client_ms=3)],
                    [dict(r,client_ms=42) for r in attempts]):
            self.assertRaises(ValueError,list,contrasts(report,bad))
        report["pairs"][0]["ratio"] = .9
        self.assertRaises(ValueError,list,contrasts(report,attempts))

    def test_no_second_chance_on_an_invalid_result(self):
        report, attempts = sample()
        report["cells"][0].update(eligible=False,status="invalid")
        report["pairs"][0].update(n=0)
        attempts[2].update(ok=False,status="invalid")
        record, = contrasts(report,attempts)
        self.assertFalse(record["eligible"])
        self.assertEqual(record["target_status"],"invalid")
        self.assertNotIn("process_ratio",record)

    def test_both_live_hosts_replayed_and_matched(self):
        run = read_json(ROOT/"data/rc/runs.json")["live"]
        data = dict(series=live_review.load(ROOT/f"data/actions/{run}.json",CANDIDATE))
        for report in data["series"]:
            report.update(study="live",run=run)
        calls,results = compare(data)
        self.assertEqual((len(calls),len(results)),(448,52))
        self.assertEqual(len({(r["series"],r["workload"],r["rep"],r["order"]) for r in calls}),448)
        self.assertTrue(all(r["answer"]["ids"]==[r["workload"]] and r["mismatches"]==0 for r in calls))
        for row in results:
            ms = {(r["engine"],r["rep"]):r["client_ms"] for r in calls
                  if r["workload"]==row["case"] and r["series"]==row["series"] and r["rep"]}
            self.assertEqual(row["process_ratio"],median(
                ms[row["rival"],i]/ms[row["target"],i] for i in range(1,14)))
        bad = deepcopy(data)
        bad["series"][0]["cells"][1]["ms"] = 1
        self.assertRaises(ValueError,compare,bad)
