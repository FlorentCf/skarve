from pathlib import Path
import sys
from types import SimpleNamespace
import unittest

from agreement import CASES, REG, ROOT
from evidence import access_issue, read_json, rows
from pip_readers import ENGINES, PIP, WORKLOADS, expected, inspect, launch, verify


class PythonReaders(unittest.TestCase):
    def test_isolate_each_installation(self):
        args = SimpleNamespace(bench=Path("/gdal"),fiona=Path("/isolated"),cache_mib=128)
        for key in ["exact-feature","exact-raster",*PIP]:
            cmd,env = launch(args,dict(engine=key,boundary="warm-files",cpus=4,cache_mib=128))
            self.assertEqual(env["GDAL_CACHEMAX"],"128")
            self.assertEqual(env["GDAL_NUM_THREADS"],"4")
            if key in PIP:
                self.assertEqual(cmd[0],sys.executable)
                self.assertEqual(cmd[2],"--worker")
                self.assertNotIn("LD_LIBRARY_PATH",env)
                self.assertEqual(env.get("PYTHONPATH"),"/isolated" if "fiona" in key else None)
            else:
                self.assertEqual(cmd[0],"/gdal/bin/python")
                self.assertIn("LD_LIBRARY_PATH",env)
                self.assertNotIn("PYTHONPATH",env)

    def test_untimed_adapter_receipts(self):
        folder = ROOT/"data/diagnostic/diag-pip"
        attempts = list(rows(folder/"trials.jsonl"))
        self.assertEqual(len(attempts),54)
        self.assertEqual({(r["workload"],r["engine"]) for r in attempts},
                         {(name,key) for name in WORKLOADS for key in PIP})
        meta = read_json(folder/"host.json")
        for r in attempts:
            self.assertEqual(r["status"],"ok")
            self.assertEqual(r["rep"],0)
            self.assertEqual(r["open_inputs_after"],0)
            self.assertTrue(r["check"]["valid"])
            self.assertIsNone(access_issue(meta,r))
            self.assertIsNotNone(access_issue(meta,dict(r,reader_versions={})))
            self.assertIsNotNone(access_issue(meta,dict(r,observed_cpus=[])))

    def test_refuse_a_different_reader(self):
        self.assertIsNotNone(inspect(dict(engine="rio-pyogrio-raster",reader_versions=expected("arrow"))))
        self.assertIsNone(inspect(dict(engine="exact-feature")))
        with self.assertRaises(ValueError):
            expected("missing")

    def test_full_design_keeps_both_strategies_and_both_targets(self):
        meta = read_json(ROOT/"data/diagnostic/diag-pip/host.json")
        files = {f"4/{CASES[c]['raster']}.skv":"a"*64 for c in WORKLOADS}
        meta.update(cpus=[4],engines=ENGINES,indexes=files,stage="secondary",pairs=REG["secondary"]["repetitions"])
        verify(meta)
        for override in (dict(cpus=[1]),dict(indexes={}),dict(engines=PIP),dict(cases=WORKLOADS[:-1])):
            with self.assertRaises(ValueError):
                verify(dict(meta,**override))
