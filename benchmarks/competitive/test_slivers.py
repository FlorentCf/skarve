import unittest

import numpy as np

from slivers import blank, inspect
from oracle import aggregate
from agreement import CASES, ROOT
from evidence import read_json, rows
from extrema_probe import NAMES, METHODS


class Slivers(unittest.TestCase):
    def run_one(self,case,v,w):
        r=blank(case)
        w=np.array(w)
        inspect(r,"zone",1,v,w,aggregate(v,w,False),r["fields"])
        return r["omit_at_most"]

    def test_min_and_max_are_discrete(self):
        for case,failed in (("three",0),("landsat",1),("cover",1)):
            rows=self.run_one(case,np.array([1,0,2]),[1,1e-7,1e-8])
            self.assertEqual(rows["1e-10"]["rows"],0)
            self.assertEqual(rows["1e-08"]["changed_min"],0)
            self.assertEqual(rows["1e-08"]["changed_max"],1)
            self.assertEqual(rows["1e-06"]["changed_min"],1)
            self.assertEqual(rows["1e-06"]["incompatible"],failed)

    def test_missing_and_cancellation(self):
        r=self.run_one("three",np.ma.array([1,2],mask=[True,False]),[1e-8,1])
        self.assertEqual(r["1e-05"]["observations"],0)
        r=self.run_one("coast",np.array([3]),[1e-8])
        self.assertEqual(r["1e-08"]["emptied"],1)
        self.assertEqual(r["1e-08"]["incompatible"],1)

    def test_locked_support_checks(self):
        examples=read_json(ROOT/"data/definitions/extrema.json")
        simulated=read_json(ROOT/"data/definitions/slivers.json")
        directory=ROOT/"data/rc/build/build-63efb72"
        self.assertEqual(examples["library"],read_json(directory/"host.json")["library_sha256"])
        indexes={r["raster"]:r["sha256"] for r in rows(directory/"builds.jsonl")
                 if r["rep"]==3 and r["cpus"]==1}
        for key,digest in examples["indexes"].items():
            self.assertEqual(digest,indexes[key])
        self.assertEqual(set(examples["cases"]),set(NAMES))
        for name,group in examples["cases"].items():
            self.assertEqual(set(group),set(METHODS))
            for engine,result in group.items():
                self.assertEqual(result["check"]["slots"],CASES[name]["count"]*5)
                self.assertEqual(result["check"]["mismatches"],sum(result["differences"].values()))
                self.assertEqual(result["check"]["valid"],not result["differences"])
                if engine=="cogzilla":
                    model=simulated[name]["omit_at_most"]["1e-06"]["changes"]
                    self.assertEqual(sorted(result["examples"]),sorted(model))
        for case in simulated.values():
            for row in case["omit_at_most"].values():
                self.assertEqual(row["changed_min"]+row["changed_max"],len(row["changes"]))
                self.assertLessEqual(row["rows"],case["band_rows"]-case["empty"])
        r=self.run_one("three",np.array([-1,1e8]),[1,1e-8])
        self.assertEqual(r["1e-08"]["incompatible"],1)
