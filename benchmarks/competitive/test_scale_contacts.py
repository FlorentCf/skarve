from fractions import Fraction as F
import json
from pathlib import Path
import tempfile
import unittest

from agreement import ROOT
from evidence import read_json
from scale_contacts import cells
from run import sha
from scale_replay import confirm, verify


class ScaleContacts(unittest.TestCase):
    def test_exact_errors_in_all_original_command_outputs(self):
        replay = read_json(ROOT/"data/definitions/scale_replay.json")
        verify(replay,ROOT/"data/rc/measured/million-63efb72")
        self.assertEqual(replay["runs"]["gdal-raster"],replay["runs"]["gdal-feature"])
        self.assertEqual(sum(r["matches"] for r in replay["runs"].values()),28)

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

    def test_digest_alone_cannot_validate_an_incorrect_explanation(self):
        screen = ROOT/"data/definitions/scale_contacts.json"
        control = read_json(screen)["million"]
        rows = [dict(id=x["id"],field="min",reported=x["restricted"][1],
                     cropped=x["restricted"][1],reference=x["expected"][1])
                for x in control["cases"] if x["changed"]]
        errors = [abs(r["reported"]-r["reference"]) for r in rows]
        scaled = max(e/abs(r["reference"]) for r,e in zip(rows,errors))
        answer = "a"*64
        lead = rows[0]
        c = dict(answer_sha256=answer,valid=False,max_scaled=scaled,max_abs=max(errors),slots=3_000_000,
                 null_mismatches=0,mismatches=4,
                 first=[lead["id"],"min",lead["reported"],lead["reference"]])
        r = dict(matches=14,answer=answer,max_scaled=dict(min=scaled),mismatches=rows)
        runs = {"gdal-feature":r,"gdal-raster":r}
        replay = dict(gdal="b",meter="c",screen=sha(screen),runs=runs)
        host = dict(gdal_sha256="b",meter_sha256="c",inputs=dict(million=control))
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder/"host.json").write_text(json.dumps(host))
            (folder/"trials.jsonl").write_text("".join(
                json.dumps(dict(workload="million",engine=e,rep=i,status="invalid",check=c))+"\n"
                for e in runs for i in range(14)))
            verify(replay,folder)
            rows[-1]["reported"] += 1
            with self.assertRaises(ValueError):
                verify(replay,folder)
