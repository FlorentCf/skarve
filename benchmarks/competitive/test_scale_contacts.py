from fractions import Fraction as F
from pathlib import Path
import tempfile
import unittest

from agreement import ROOT
from evidence import read_json
from scale_contacts import cells
from scale_replay import confirm


class ScaleContacts(unittest.TestCase):
    def test_exact_snapping_region_in_two_directions(self):
        for d in (F(0),F(1,2**17),F(1,2**16)):
            for points in [[(0,0),(1+d,0),(1+d,1),(0,1)],[(0,0),(1,0),(1,1+d),(0,1+d)]]:
                projected=[(float(500000+x*10),float(6000000-y*10)) for x,y in points]
                whole,crop,weights=cells(projected)
                self.assertEqual(sum(weights.values()),1+d)
                self.assertEqual(whole!=crop,0<d<F(1,10**5))
                self.assertEqual(cells(projected[::-1]),(whole,crop,weights))

    def test_counts_and_analytical_drops(self):
        audit = read_json(ROOT/"data/definitions/scale_contacts.json")
        for name,n in (("small",1),("million",35)):
            receipt = read_json(ROOT/f"data/scale/{name}.json")
            screen = audit[name]
            self.assertEqual(screen["polygons"],receipt["identity"]["polygons"])
            self.assertEqual(screen["reference"],receipt["reference"])
            self.assertEqual(screen["affected"],len(screen["cases"]))
            self.assertEqual(screen["affected"],n)
            for x in screen["cases"]:
                for sample in x["omitted"]:
                    self.assertGreater(F(sample["weight"]),0)
                    self.assertEqual(float(F(sample["weight"])),sample["fraction"])
                    i,j=sample["column"],sample["row"]
                    for key in ("whole","cropped"):
                        l,t,r,b=x[key]
                        self.assertEqual(l<=i<r and t<=j<b,key=="whole")
                self.assertEqual(x["changed"],["min"] if x["expected"][1]!=x["restricted"][1] else [])
                self.assertEqual(x["expected"][2],x["restricted"][2])
        self.assertFalse(any(x["changed"] for x in audit["small"]["cases"]))
        self.assertEqual([x["id"] for x in audit["million"]["cases"] if x["changed"]],
                         [84016,216685,425010,820518])

    def test_replay_needs_every_predicted_change_and_nothing_more(self):
        import numpy as np
        spec=dict(cases=[dict(id=1,changed=["min"],expected=[5.,3.,7.],restricted=[5.,4.,7.])])
        truth=np.array([[4.,4.,4.],[5.,3.,7.]])
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/"values.csv"
            for value,valid in ((3,False),(4,True),(5,False)):
                path.write_text(f"id,max,mean,min\n1,7,5,{value}\n0,4,4,4\n")
                if valid:
                    self.assertEqual(confirm(path,truth,spec)["mismatches"][0]["id"],1)
                else:
                    with self.assertRaises(ValueError):
                        confirm(path,truth,spec)
