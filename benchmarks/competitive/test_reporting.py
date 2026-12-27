"""Keep both stages, all settings and separate definitions in published tables."""
from pathlib import Path
import tempfile
import unittest

from audit_decisions import recalculate, verify
from costs import format_choices
from export_study import csv_bytes, pack
from method_index import counted
from reporting import compare_time, oriented_pair, page, render, table, write
from study import ROOT, gather
from reproduce import PRELIMINARY
from stability import diagnostics, replication_checks, within_direction


class Reporting(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # A fixed regression fixture, including the incomplete public rosters.
        cls.data=gather(True,candidate=PRELIMINARY)
        cls.files=render(cls.data)

    def test_decisions_are_not_double_counted(self):
        rows=self.data["decisions"]
        self.assertEqual(len(rows),306)
        supported=sum(r["verdict"]=="loss" and not r["rival"].startswith("skarve") for r in rows)
        self.assertIn(f"**{supported} supported losses**",self.files["LOSSES.md"])
        self.assertIn("| Direct | External settings |",self.files["tables/PRIMARY.md"])
        self.assertIn("| SKV | Direct Skarve |",self.files["tables/PRIMARY.md"])

    def test_independent_recalculation_on_exported_decisions(self):
        rows = self.data["decisions"]
        second = list(recalculate(PRELIMINARY))
        self.assertEqual(len(second),306)
        i = next(i for i,r in enumerate(rows) if r["triggered"])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/"decisions.csv"
            path.write_bytes(csv_bytes(pack(rows)))
            verify(second,path)
            for alteration in ({"ratio":1e20},{"pointwise":[0,1e20]},{"simultaneous":0},
                               {"triggered":False},{"stage":"primary"},{"n":21},{"series":"other"},
                               {"repeat_verdict":"undocumented"},{"conflict":not rows[i]["conflict"]}):
                bad = rows.copy()
                bad[i] = dict(rows[i],**alteration)
                path.write_bytes(csv_bytes(pack(bad)))
                self.assertRaises(ValueError,verify,second,path)
            for bad in (rows[:-1],rows+[rows[0]]):
                path.write_bytes(csv_bytes(pack(bad)))
                self.assertRaises(ValueError,verify,second,path)

    def test_every_secondary_has_a_section(self):
        parts=page(self.files[k] for k in self.files if k.startswith("tables/"))
        for report in self.data["series"]:
            if report["study"] not in ("primary","confirm"):
                self.assertEqual(parts.count(f"[{report['name']}]("),1)
        self.assertNotIn(" (loss)",self.files["tables/DEFINITIONS.md"])

    def test_completion_counts_each_implementation_once_per_execution(self):
        rows = list(counted(self.data))
        total = sum(len(s["cells"]) for s in self.data["series"])
        self.assertEqual(len(rows),total-297)
        self.assertEqual(sum(r["study"]=="belgium" for r in rows),297)
        self.assertTrue(all(r["project"] and r["recipe"] for r in rows))
        cog = [r for r in rows if r["study"]=="primary" and r["failed"]]
        self.assertEqual(len(cog),2)
        self.assertTrue(all(r["warmup_issue"] and r["unavailable"]==21 for r in cog))
        self.assertIn("cogzilla",self.files["METHODS.md"])
        missing = dict(self.data,series=[s for s in self.data["series"] if not s["name"].endswith("-process")])
        self.assertRaises(ValueError,list,counted(missing))

    def test_price_both_storage_paths(self):
        choices = list(format_choices(self.data))
        initial = [x for x in choices if x["study"]=="cog"]
        self.assertEqual(len(initial),7)
        replicated = [x for x in choices if x["study"]=="retiled"]
        self.assertEqual(len(replicated),28)
        self.assertTrue(all(r["n"]==13 and len(r["eligible"])==15 and not r["excluded"] for r in replicated))
        for r in initial:
            self.assertTrue(r["skv_build_ms"]>0 and r["cog_build_ms"]>0)
            self.assertIn("eider",r["excluded"])
        for r in choices:
            self.assertEqual(r["cog_build_ms"]==0,r["study"]=="owned")
            self.assertIn(r["series"],self.files["tables/FORMATS.md"])
            self.assertEqual(len(r["scenarios"]),4)

    def test_baseline_and_retrospective_selection_on_each_belgian_clock(self):
        from belgium import direct_checks
        rows=list(direct_checks(self.data["series"]))
        self.assertEqual(len(rows),200)
        for clock in ("belgium-compute","belgium-process"):
            for policy in ("baseline","lowest-observed"):
                group=[r for r in rows if r["boundary"]==clock and r["policy"]==policy]
                self.assertEqual(len(group),50)
                self.assertEqual(sum(r["cpus"]==4 for r in group),6)
                missing,=[r for r in group if not r["rivals"]]
                self.assertEqual(missing["case"],"catH_adv_median_quantile")
                self.assertIsNone(missing["lower_median"])
                self.assertIsNone(missing["all_beyond_margin"])
                baseline=45 if clock=="belgium-compute" else 46
                expected=baseline if policy=="baseline" else 49
                for column in ("lower_median","all_beyond_margin"):
                    self.assertEqual(sum(r[column] is True for r in group),expected)
                if policy=="baseline":
                    self.assertFalse(any(r["target"].endswith("-tuned") for r in group))

    def test_sensitivity_uses_exactly_one_stage(self):
        samples=diagnostics(self.data)
        self.assertEqual(len(samples["pairs"]),sum(p["n"]>0 for p in self.data["decisions"]))
        for s in samples["pairs"]:
            self.assertEqual(s["n"],s["target_first_n"]+s["rival_first_n"])
            self.assertEqual(s["n"]-1,s["early_n"]+s["late_n"])
        self.assertIsNone(within_direction([],"win"))
        self.assertIsNone(within_direction([.5],"inconclusive"))
        self.assertFalse(within_direction([1.05],"win"))
        self.assertTrue(within_direction([.8],"loss"))

    def test_denominators_of_replications(self):
        controls=list(replication_checks(self.data))
        public=[r for r in controls if r["study"] in ("replica","remaining")]
        self.assertEqual(len(public),612)
        firm=[r for r in public if r["verdict"] in ("win","loss")]
        self.assertEqual(len(firm),410)
        self.assertEqual(sum(r["status"]=="not in roster" for r in firm),116)
        self.assertTrue(all(r["n"]==13 and r["status"]=="same margin" and r["interval_kept_margin"]
                            for r in firm if r["n"]))
        self.assertEqual(sum(r["verdict"]=="loss" and r["n"]>0 for r in firm),32)
        full = [r for r in controls if r["study"]=="full"]
        self.assertEqual(len(full),612)
        self.assertTrue(all(r["status"]!="not in roster" for r in full))
        self.assertIn(len(controls)-len(public)-len(full),(0,306))

    def test_equivalent_replication_is_distinct_from_an_unresolved_original(self):
        pair = dict(case="three",cpus=1,target="skarve",rival="exact-feature")
        original = dict(pair,verdict="equivalent",ratio=1.01,series="first",stage="primary")
        for value, interval, status, contained in (
                (1, [.97, 1.04], "inside margins", True),
                (1, [.89, 1.08], "inside margins", False),
                (1.2, [1.1, 1.4], "outside margins", False)):
            repeated = dict(pair,n=13,ratio=value,pointwise=interval)
            sample = dict(name="repeat",study="full",cells=[pair],pairs=[repeated])
            row, = replication_checks(dict(decisions=[original],series=[sample]))
            self.assertEqual((row["status"],row["interval_kept_margin"]), (status,contained))

    def test_no_ratio_for_excluded_results(self):
        self.assertEqual(compare_time({"n":0}),"—")
        self.assertEqual(compare_time(None),"—")

    def test_reverse_ratios_on_odd_schedules(self):
        pairs={("skv","direct"):dict(ratio=2.,pointwise=[1.25,4.],n=13)}
        self.assertEqual(oriented_pair(pairs,"direct","skv"),dict(ratio=.5,pointwise=[.25,.8],n=13))
        pairs["skv","direct"]["n"]=12
        self.assertIsNone(oriented_pair(pairs,"direct","skv"))

    def test_safe_output_and_rerun(self):
        self.assertRaises(ValueError,write,dict(self.data,pending=["x"]),ROOT)
        with tempfile.TemporaryDirectory() as work:
            self.assertEqual(write(self.data,Path(work)),len(self.files))
            for path,text in self.files.items():
                self.assertTrue((Path(work)/path).read_text().endswith(text))
        self.assertRaises(ValueError,table,["x"],[["one","extra"]])
        self.assertIn(r"&lt;x&gt;\|two",table(["x"],[["<x>|two"]]))
