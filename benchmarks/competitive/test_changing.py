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


if __name__=="__main__":
    unittest.main()
