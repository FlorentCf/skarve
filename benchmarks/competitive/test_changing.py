import json
import unittest

from agreement import ROOT
from changing import DESIGN, ENGINES, FILES, SCRIPTS, prefix_times, verify
from grid_api import run_series
from grid_reference import FIELDS


class ChangingInputs(unittest.TestCase):
    def test_partial_and_nonmonotone_clocks(self):
        for v in ([1,2], [1,3,2], [0,1,2], [1,2,4], [-1,0,1], [1,2,None], [float("nan"),1,2]):
            self.assertRaises(ValueError,prefix_times,{"ms":4,"query_ms":v})
        self.assertEqual(prefix_times({"ms":4,"query_ms":[1,2,3]}),[1,2,3,4])

    def test_setup_inside_and_order_checked(self):
        opened = []
        def prepare():
            opened.append("setup")
            def result(x):
                opened.append(x)
                return ["a","b"],[x,x+5]
            return result
        ids,rows,times = run_series(prepare,[1,2,3,4])
        self.assertEqual(opened,["setup",1,2,3,4])
        self.assertEqual(ids,["a","b"])
        self.assertEqual(rows,[[1,6],[2,7],[3,8],[4,9]])
        self.assertEqual(len(times),3)
        self.assertRaises(ValueError,run_series,lambda:lambda i:([str(i)],[i]),[1,2])
        self.assertRaises(ValueError,run_series,lambda:lambda i:(["a","b"],[i]),[1,2])

    def test_verifier_checks_each_input_and_answer_without_a_download(self):
        from unittest.mock import patch
        from verify_inputs import check_grid
        folder=ROOT/"changing"
        with patch("verify_inputs.check") as validate:
            check_grid(folder)
            self.assertEqual([x.args[0].name for x in validate.call_args_list],
                             ["count.tif","perimeter.tif","surface.tif","volume.tif",
                              "grid_admin.json","grid_boxes.json"])
        with patch("grid_reference.VALID",[]):
            self.assertRaises(ValueError,check_grid,folder)

    def test_plan_and_sources(self):
        receipt = json.loads((ROOT/"data/definitions/grid.json").read_bytes())
        meta = dict(category="grid",cases=list(DESIGN),engines=ENGINES,boundary="bundle",stage="secondary",
                    cpus=[1,4],cache_mib=128,files=FILES,operators=dict(geohalo="a"*64,extractrs="b"*64),
                    scripts=dict.fromkeys(SCRIPTS),reference={k:v["sha256"] for k,v in receipt["answers"].items()})
        verify(meta)
        verify(dict(meta,boundary="arrivals"))
        self.assertEqual(receipt["files"],list(FIELDS))
        for name,invalid in (("operators",{}),("files",{}),("scripts",{}),("reference",{}),
                             ("boundary","warm-files"),("stage","primary"),("cases",["grid_admin"])):
            self.assertRaises(ValueError,verify,dict(meta,**{name:invalid}))

    def test_changes_in_valid_support(self):
        import numpy as np
        import shapely as sh
        from affine import Affine
        from grid_reference import measure
        a = Affine(1,0,0,0,-1,1)
        grids = [np.ma.array([[2,4]],mask=[[0,m]]) for m in (1,0)]
        result = measure(grids,a,sh.box(.5,0,2,1))
        self.assertEqual(result,[{"sum":1.,"count":.5},{"sum":5.,"count":1.5}])
        empty = measure(grids,a,sh.box(-5,-5,-3,-3))
        self.assertEqual(empty,2*[{"sum":0.,"count":0.}])

    def test_supplement_cannot_replace_the_original_grid_plan(self):
        from changing import ZONAL, ZONAL_FILES, ZONAL_SOURCE
        from run import sha
        answers = json.loads((ROOT/"data/definitions/grid.json").read_bytes())["answers"]
        meta = dict(category="grid",cases=list(DESIGN),engines=ZONAL,boundary="bundle",stage="secondary",
                    cpus=[1,4],cache_mib=128,files=FILES,operators=dict(geohalo="a"*64,extractrs="b"*64),
                    scripts={k:sha(ROOT/k) for k in (*SCRIPTS,*ZONAL_FILES)},
                    reference={k:v["sha256"] for k,v in answers.items()},
                    zonal=dict(source=ZONAL_SOURCE,installed="c"*64))
        verify(meta)
        verify(dict(meta,boundary="arrivals"))
        for field,bad in (("engines",ENGINES),("cpus",[4]),("scripts",dict.fromkeys(SCRIPTS)),
                          ("zonal",{}),("zonal",dict(meta["zonal"],source="a"*64))):
            self.assertRaises(ValueError,verify,dict(meta,**{field:bad}))
        del meta["zonal"]
        self.assertRaises(ValueError,verify,meta)

    def test_missing_sum_limits_are_layer_specific(self):
        from changing import weight_receipt
        from evidence import access_issue
        row = dict(engine="zonal-r",workload="grid_boxes",coverage_rows=3177696,
                   missing_sums=[1970,1942,1943,1943],cpus=1,assigned_cpus=[0],observed_cpus=[0])
        meta = dict(boundary="arrivals",category="grid",cpu_ids=[0])
        self.assertTrue(weight_receipt(row))
        for bad in ([1970]*4,[0]*3,[0,0,0,True],[-1]*4):
            self.assertFalse(weight_receipt(dict(row,missing_sums=bad)))
        self.assertIn("coverage",access_issue(meta,dict(row,coverage_rows=None)))
        self.assertFalse(weight_receipt(dict(row,workload="grid_admin")))
        self.assertTrue(weight_receipt(dict(row,workload="grid_admin",missing_sums=[0]*4)))


if __name__=="__main__":
    unittest.main()
