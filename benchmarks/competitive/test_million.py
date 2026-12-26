from pathlib import Path
import tempfile
import unittest

import numpy as np

from agreement import ROOT
from evidence import read_json
from million import GRID, ROSTER, SIZES, check_csv, launch
from million_oracle import compute, verify


class Batch(unittest.TestCase):
    def test_exact_on_concave_empty_and_unit_square(self):
        points = np.array([[[0.,0.],[2,0],[2,1],[1,1],[1,2],[0,2]],
                           [[2.,0.],[2.5,0],[3,0],[3,1],[2.5,1],[2,1]],
                           [[1.,1.],[1.5,1],[2,1],[2,2],[1.5,2],[1,2]],
                           [[0.,0.],[.5,0],[1,0],[1,1],[.5,1],[0,1]]])
        grid = np.array([[1.,4.,-9999.],[10.,8.,7.]])
        actual,smallest = compute(grid,points,-9999.)
        np.testing.assert_array_equal(actual,[[5.,1,10],[np.nan]*3,[8]*3,[1]*3])
        self.assertEqual(verify(grid,points,-9999.,actual,smallest)["geos_zones"],4)
        np.testing.assert_array_equal(compute(grid,points[:,::-1].copy(),-9999.)[0],actual)

    def test_independent_lattice_offsets(self):
        random = np.random.default_rng(42)
        angle = np.arange(9)*2*np.pi/9
        rays = np.column_stack((np.cos(angle),np.sin(angle)))
        points = random.uniform(-1,11,(128,1,2)) + random.uniform(.6,2.,(128,9,1))*rays
        grid = random.normal(0,40,(10,10)).astype(np.float32)
        grid[grid<0] = -9999.
        actual,smallest = compute(grid,points,-9999.)
        self.assertLess(verify(grid,points,-9999.,actual,smallest)["geos_max_scaled"],1e-10)

    def test_csv_ids_and_float32_round_trip(self):
        expected = np.array([[np.nan]*3,[7.1,1.01,8.42]])
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)/"rows.csv"
            def check(text):
                path.write_text("id,mean,min,max\n"+text)
                return check_csv(path,expected)
            self.assertTrue(check("1,7.1,1.01,8.42\n0,nan,,\n")["valid"])
            self.assertFalse(check("0,,,\n1,7.1,1.010001,8.42\n")["valid"])
            self.assertFalse(check("0,0,,\n1,7.1,1.01,8.42\n")["valid"])
            self.assertRaises(ValueError,check,"0,,,\n0,7.1,1.01,8.42\n")
            self.assertRaises(ValueError,check,"0,,,\n")
            self.assertRaises(ValueError,check,"0,,,\n1,7.1,inf,8.42\n")

    def test_reference_receipts(self):
        grids = set()
        for name, count in SIZES.items():
            row = read_json(ROOT/f"data/scale/{name}.json")
            self.assertEqual(row["count"],count)
            self.assertGreater(row["empty"],0)
            self.assertGreater(row["geos_zones"],1000)
            self.assertLess(row["geos_max_scaled"],1e-10)
            grids.add(row["identity"]["grid"])
        self.assertEqual(len(grids),1)

    def test_production_interfaces(self):
        from argparse import Namespace
        args = Namespace(work=Path("."),skv=Path("test.skv"),meter="meter",binary="skarve",
                         tbb=Path("tbb"),bench=Path("bench"),exact="exactextract")
        for key in ROSTER:
            command,env = launch(args,key,"million",4,"foo.csv")
            self.assertIn("million.gpkg",command)
            self.assertIn("test.skv" if key=="skarve-skv" else Path(GRID).name,command)
            self.assertIn("id", command)
            self.assertEqual(env["GDAL_CACHEMAX"],"512")
            for word in ["mean","min","max"]:
                self.assertIn(word, " ".join(command))
