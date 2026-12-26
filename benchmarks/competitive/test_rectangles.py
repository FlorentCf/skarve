"""Independent geometric and ledger checks for the fixed-grid box specialist."""
import json
from pathlib import Path
import tempfile
import unittest

import numpy as np
from rasterio import Affine
import shapely as sh

from evidence import crossovers, integral_builds
from rectangles import prefix, sums


class Integrals(unittest.TestCase):
    def test_row_tables_and_box_integrals_are_not_interchangeable(self):
        meta = dict(holdout="a",cpu_ids=[0],cpus=[1],scripts={"rectangles.py":"b","boundary_sum.py":"p"},
                    engines=["prefix-map"],cases=["boxes"],
                    prefixes={"1/night.tif":dict(sha256="c",meta_sha256="d")})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            host = dict(holdout="a",cpu_ids=[0],program="b",mode="build",prefix_program="p")
            (root/"host.json").write_text(json.dumps(host))
            with self.assertRaisesRegex(ValueError, "cumulative sum"):
                integral_builds(root,meta)
            host["mode"] = "rows"
            (root/"host.json").write_text(json.dumps(host))
            (root/"builds.jsonl").write_text("".join(json.dumps(dict(cpus=1,rep=i,ms=i,bytes=41,
                status="ok",raster="night.tif",sha256="c",meta_sha256="d"))+"\n" for i in [1,2,3]))
            self.assertEqual(integral_builds(root,meta)[1,"night.tif"]["costs"],[1,2,3])
            meta["prefixes"]["1/night.tif"]["meta_sha256"]="changed"
            with self.assertRaisesRegex(ValueError,"meta_sha256"):
                integral_builds(root,meta)

    def test_fractional_outside_mask_and_zero_mass(self):
        grid = np.ma.array([[4., 7., -3.], [1., 9., 5.]], mask=[[False, True, False], [False]*3])
        rects = np.array([[0, -1, 15, 20], [3, 5, 6, 8], [2, 1, 4, 8], [12, 8, 777, 888],
                          [3.125, 6.25, 5.25, 8], [4, 0, 6, 4], [1.01, .1, 4.892, 6.8]])
        affine = Affine(2, 0, 0, 0, -4, 8)
        result = sums(prefix(grid), affine, rects)
        expected = []
        for box in rects:
            shape = sh.box(*box)
            expected.append(sum(sh.box(2*x,4-4*y,2*x+2,8-4*y).intersection(shape).area*value/8
                                for (y,x),value in np.ndenumerate(grid.filled(0))))
        np.testing.assert_allclose(result, expected, rtol=1e-14, atol=1e-14)
        self.assertEqual(result[3], 0)
        self.assertEqual(result[1], -2.25)
        self.assertEqual(result[4], -1.25*1.75*3/8)
        self.assertEqual(result[0], 16)

    def test_no_silent_reprojection_or_nonfinite(self):
        with self.assertRaises(ValueError):
            prefix(np.array([[np.inf]]))
        with self.assertRaises(ValueError):
            sums(np.zeros((2,2)),Affine.rotation(.01),np.ones((1,4)))

    def test_index_is_never_the_direct_comparator(self):
        def cell(key, time, index):
            return key, (dict(ms=time,index=index),dict(enumerate([time]*13,1)))
        group = dict([cell("skarve",5,False),cell("skarve-skv",4,True),cell("other",7,False),
                      cell("numpy-direct",6,False),cell("numpy-integral",1,True)])
        builds = {k:{(1,"night.tif"):dict(costs=[10]*3,bytes=23,original=1)}
                  for k in ("skarve-skv","numpy-integral")}
        rows = list(crossovers(group,["numpy-direct","numpy-integral","other"],builds,Path("case"),
                               "boxes",1,dict(boundary="warm-files",stage="secondary")))
        self.assertEqual([r["alternative"] for r in rows],["skarve","numpy-direct"]*2)
        self.assertEqual([r["first"] for r in rows], [11,6,3,3])

    def test_affine_substitution_and_value_substitution(self):
        meta = dict(holdout="a", cpu_ids=[0], cpus=[1], scripts={"rectangles.py":"b"},
                    integrals={"1":dict(sha256="c",meta_sha256="d")})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root/"host.json").write_text(json.dumps(dict(holdout="a",cpu_ids=[0],program="b")))
            (root/"builds.jsonl").write_text("".join(json.dumps(dict(cpus=1,rep=i,ms=1,bytes=157,
                status="ok",raster="night.tif",sha256="c",meta_sha256="d"))+"\n" for i in [3,2,1]))
            self.assertEqual(integral_builds(root,meta)[1,"night.tif"]["bytes"],157)
            for key in meta["integrals"]["1"]:
                previous = meta["integrals"]["1"][key]
                meta["integrals"]["1"][key] = "*"
                with self.assertRaisesRegex(ValueError,"mismatch"):
                    integral_builds(root,meta)
                meta["integrals"]["1"][key] = previous
