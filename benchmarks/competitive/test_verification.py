"""Retain both passes, differences in byte sets and adverse numerical results."""
from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest

import verification as v


class Results(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base=v.load(dict(candidate=v.CANDIDATE))

    def test_denominators(self):
        report=self.base
        rows=list(v.findings(report))
        self.assertTrue(all(a==b for _,a,b in rows))
        self.assertEqual([x[1] for x in rows[:3]],[34,4,100])
        self.assertEqual([x[1] for x in rows[-4:]],[15,1,2,48])
        self.assertEqual(report["affine"]["distinct_inputs"],10)
        self.assertEqual(report["affine"]["distinct_grids"],42)
        self.assertEqual(report["affine"]["wrong"],696)
        self.assertEqual(sum(report["affine"]["fields"].values()),1716)

    def test_http_integral(self):
        records=self.base["passes"][1]["transfers"]
        groups=list(v.pairs(records))
        self.assertEqual(len(groups),25)
        case,=[p for p in groups if p["case"]=="fragments" and p["policy"]=="gap256"]
        self.assertTrue(case["same_bytes"])
        self.assertFalse(case["same_ranges"])
        self.assertEqual([case["table"][k] for k in ("body","twice","thrice","duplicate","peak")],
                         [12_095_797,3_781_150,148_392,3_929_542,3])
        self.assertEqual(case["carve"]["duplicate"],0)

    def test_partition_order_and_truth_are_independent(self):
        study=self.base["partitions"]
        self.assertTrue(study["identical"])
        self.assertEqual(len(study["passes"]),2)
        self.assertEqual(study["passes"][0],study["passes"][1])
        first=study["passes"][0]
        summary=first["all"]
        self.assertEqual(summary["merged"],summary["compared"])
        self.assertEqual((summary["merged"],summary["wrong"],summary["differs"]),(2880,1152,0))
        self.assertEqual((summary["order_changes"],summary["incomplete"],summary["failed"]),(0,0,0))
        self.assertEqual((summary["omitted_incomplete"],summary["duplicate_rejected"]),(120,120))
        self.assertEqual(summary["worst_merged"],0)
        self.assertEqual([x["wrong"] for x in first["by_format"].values()],[288]*4)
        large=first["by_case"]["diamond_225_215"]
        self.assertEqual((large["wrong"],large["ranks"]["wrong"]),(192,4))
        self.assertEqual(first["by_case"]["tenths_225_215"]["wrong"],0)
        view="\n".join(v.partition_section(self.base,self.base))
        self.assertIn("duplicate the southeastern window",view)
        self.assertIn("diamond_225_215",view)
        self.assertNotIn("Partition detail · pass 2",view)

    def test_small_windows_cover_first_rows_partial_strips_and_tiles(self):
        test=self.base["prefixes"]
        self.assertEqual(test["changed"],[])
        self.assertEqual(test["passes"],[dict(windows=216,samples=100382,tables=72,
                                             rows=9288,bands=15480)]*2)
        first=[entry["first_block"] for entry in test["inputs"].values()]
        self.assertEqual(len(first),9)
        self.assertEqual(sum(r["next_slot"]>0 for r in first),6)
        self.assertTrue(all(min(r["counts"])>0 and r["clears"]>=2 for r in first))
        self.assertTrue(all(not row["problems"] for item in test["details"].values() for row in item))
        view="\n".join(v.strip_section(self.base,self.base))
        self.assertIn("All nine compressed input files match",view)
        self.assertNotIn("Small window detail · pass 2",view)
        other=deepcopy(self.base)
        other["prefixes"]["changed"].append("seven")
        other["prefixes"]["inputs"]["seven"]["sha256"]="f"*64
        view="\n".join(v.strip_section(other,self.base))
        self.assertIn("Small window detail · pass 2",view)
        self.assertIn("Different input fingerprints for seven",view)

    def test_empty_second_pass_is_still_a_change(self):
        changes=dict(identical_raw=False,first=self.base["passes"][0],changed={"cli":[]})
        report=dict(self.base,passes=v.reopen(changes),changed=["cli"],identical_raw=False)
        self.assertEqual(next(v.findings(report))[1:],[34,0])
        body=v.output(report)
        self.assertIn("Diagnostic pass 2",body)
        self.assertIn("34 | 0 |",body)
        self.assertRaises(ValueError,v.reopen,dict(changes,identical_raw=True))

    def test_specific_links_and_replay(self):
        with tempfile.TemporaryDirectory() as work:
            v.save(self.base,Path(work))
            raw=json.loads((Path(work)/"verification.json").read_bytes())
            self.assertEqual(raw["candidate"],v.CANDIDATE)
            self.assertEqual(len(raw["passes"]),2)
        revised=deepcopy(self.base)
        revised.update(candidate="a"*40,base="data/recheck/public")
        revised["affine"]["fields"]={}
        revised["affine"]["decisions"]={}
        body=v.output(revised,self.base)
        self.assertNotIn("../data/export/",body)
        self.assertNotIn("affine_disagreements.csv",body)
        self.assertIn("../data/recheck/export/affine_checks.csv",body)
        self.assertIn("Initial 2",body)
        self.assertRaises(ValueError,v.output,self.base,self.base)
