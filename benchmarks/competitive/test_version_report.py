import copy
import unittest
from unittest.mock import patch

from reporting import page
from test_version_pairs import experiments
from version_pairs import recount
import version_report as vr


class Presentation(unittest.TestCase):
    def setUp(self):
        # The synthetic trials only exercise display and exclusion logic.
        trials=list(experiments())
        trials[0].update(status="invalid",ok=False)
        for t in trials:
            if t["cpus"]==1:
                t["ms"]=2.7 if t["version"]=="replacement" else 1.8
                if t["rep"]==5 and t["version"]=="original":
                    t["check"]["answer_sha256"]="f"*64
        self.summary=list(recount(trials,[0,1,2,3]))
        self.current="a"*40
        self.view=dict(candidate=self.current,recheck=True,
                       diagnostics={"versions":copy.deepcopy(self.summary)})
        for name,value in (("frozen",self.current),("version_pairs.analyze",self.summary),
                           ("read_json",dict(run=123,cpu_model="Example CPU"))):
            p=patch("version_report."+name,return_value=value)
            p.start()
            self.addCleanup(p.stop)

    def test_all_rows_work_in_both_directions(self):
        body=page(vr.comparison(self.view))
        self.assertIn("actions/runs/123",body)
        self.assertIn("Example CPU",body)
        self.assertEqual(body.count("Excluded"),1)
        self.assertEqual(body.count("1 invalid"),1)
        self.assertEqual(body.count("12/13"),6)
        self.assertIn("-0.900 [-0.900, -0.900]",body)
        self.assertIn("1.000 [1.000, 1.000]",body)
        items=vr.rows(self.view)
        self.assertEqual(len(items),12)
        self.assertEqual(sum(r["n"] for r in items),143)
        self.assertEqual({r["original_sha"] for r in items},{vr.CANDIDATE})
        self.assertEqual({r["replacement_sha"] for r in items},{self.current})
        self.assertEqual({r["run"] for r in items},{123})
        self.assertEqual({r["reps"] for r in items},{13})
        self.assertEqual(self.summary,self.view["diagnostics"]["versions"])

    def test_reject_unmatched_inputs(self):
        for other in ({"candidate":vr.CANDIDATE},{"candidate":"f"*40},{"recheck":False}):
            self.assertRaises(ValueError,vr.rows,{**self.view,**other})
        self.view["diagnostics"]["versions"].pop()
        self.assertRaises(ValueError,vr.rows,self.view)

    def test_reject_replaced_interval(self):
        self.view["diagnostics"]["versions"][-1]["pointwise"]=[5.,6.]
        self.assertRaises(ValueError,vr.rows,self.view)
