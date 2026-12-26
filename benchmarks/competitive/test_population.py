"""No network or model data needed to check the Belgian supplemental plan."""
from __future__ import annotations

from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest

from population import (CASES, DEFINITION, FILES, MANIFEST, RASTERS, ROOT,
                        checked_manifest, definition, digest, encode, geometry, stage, validate_info)
from replications import ENGINES, cell, parse_host, review


class Population(unittest.TestCase):
    def setUp(self):
        datasets=json.loads((ROOT.parent/"sota/results/summary.json").read_bytes())["datasets"]
        self.info=[datasets[Path(name).stem] for name in RASTERS]
        self.receipt=dict(rasters=validate_info(self.info),raw=[digest(n.encode()) for n in FILES])
        self.manifest=checked_manifest(self.receipt)

    def test_locked_plans_and_authentic_band_order(self):
        self.assertEqual(DEFINITION.read_bytes(),encode(definition()))
        self.assertEqual(len(geometry("stores")["features"]),256)
        self.assertEqual(len(FILES),21)
        self.assertEqual(FILES[4],"bel_f_1_2020.tif")
        for field in ("bands","nodata","bounds","source_urls","width"):
            bad=deepcopy(self.info)
            bad[1][field]=[]
            self.assertRaises(ValueError,validate_info,bad)
        self.assertRaises(ValueError,checked_manifest,dict(self.receipt,raw=[]))

    def test_scratch_does_not_change_the_primary(self):
        self.assertFalse(any(c in MANIFEST["workloads"] for c in CASES))
        with tempfile.TemporaryDirectory() as name:
            folder=Path(name)
            stage(folder,folder/"driver",self.manifest)
            self.assertEqual((folder/"driver/holdout.json").read_bytes(),encode(self.manifest))
            self.assertTrue((folder/"driver/worker.R").is_file())
            self.assertEqual(len(list((folder/"zones").glob("*.gpkg"))),6)

    def test_matching_locks_and_all_budget_pairs(self):
        identity="a"*40
        manifest=digest(encode(self.manifest))
        self.receipt["references"]={k:digest(k.encode()) for k in CASES}
        builds=[f"{r} {c} {name} 2 3 ok" for c in (1,4) for name in RASTERS for r in range(1,4)]
        host="\n".join([f"Engine {identity} • one","Library SHA-256 "+"d"*64,"Holdout SHA-256 "+manifest,
                        "Trials SHA-256 "+"e"*64,"Index build",*builds])
        rows=[f"{c} | {k} | 1 | 2 | 3 | 0 | "+" ".join(["1"]*13) for c in (4,1) for k in ENGINES]
        entries=[dict(title="Replication host and build costs",message=host),
                 dict(title="Belgian source files and answer keys",message=json.dumps(self.receipt))]
        entries.extend(dict(title="Holdout replication · "+name,message="\n".join(
                      ["CPUs | configuration",*rows])) for name in CASES)
        job=dict(id=1,conclusion="success",notices=entries)
        report=review(job,1,identity,CASES)
        self.assertEqual(len(report["cells"]),84)
        self.assertEqual(len(report["costs"]),24)
        self.assertEqual([x["bands"] for x in report["cells"] if x["case"]=="brussels_20_stores"],[20]*14)
        self.assertEqual(report["cells"][-1]["throughput"],256000)
        self.assertRaises(ValueError,parse_host,host,identity,CASES)
        self.assertRaises(ValueError,review,dict(job,notices=entries[:3]),1,identity,CASES)
        self.assertRaises(ValueError,cell,"one",CASES[0],rows[0][:-2],ENGINES,self.manifest)
