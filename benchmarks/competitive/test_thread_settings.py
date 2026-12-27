"""Separate CPU affinity, thread configuration, process pools and network tuning."""
from pathlib import Path
from types import SimpleNamespace
import unittest

from run import runtime
from thread_settings import columns


def settings(engine, boundary="warm-files", cpus=4, study="primary"):
    return columns(study,dict(engine=engine,boundary=boundary,cpus=cpus))


class ThreadControls(unittest.TestCase):
    def test_worker_launch_and_defaults(self):
        args = SimpleNamespace(cache_mib=128,bench=Path("."),library=Path("lib"),bindings=Path("."))
        for engine,variable in [("skarve","SKARVE_THREADS"),("exact-feature","GDAL_NUM_THREADS"),
                                ("terrio","RAYON_NUM_THREADS")]:
            for n in (1,2,4):
                for clock in ("default","warm-files","http-tuned","cold"):
                    cell = dict(engine=engine,cpus=n,boundary=clock)
                    _,env = runtime(args,cell)
                    val = columns("primary",cell)["configured_threads"]
                    if clock=="default":
                        self.assertIsNone(val)
                        self.assertNotIn(variable,env)
                    else:
                        self.assertEqual(str(val),env[variable])

    def test_network_concurrency_is_separate(self):
        self.assertEqual(settings("skarve-https-tuned","live-s3",1,"live")["configured_threads"],1)
        self.assertIsNone(settings("gdal-feature","http")["configured_threads"])
        self.assertEqual(settings("skarve","http")["configured_threads"],4)
        self.assertEqual(settings("skarve-skv-mt","belgium-process")["configured_threads"],4)
        self.assertEqual(settings("skarve-skv-http","belgium-process",1)["configured_threads"],1)

    def test_nonuniform_controls(self):
        for kind,n in [("processes",1),("threads",4)]:
            s = settings("exact-feature-"+kind,study="batch-readers")
            self.assertEqual(s["configured_threads"],n)
            self.assertIn("four",s["thread_note"].lower())
        self.assertIsNone(settings("postgis-64","database",1)["configured_threads"])
        self.assertIsNone(settings("sedona-spark","discrete-touch")["configured_threads"])
        self.assertEqual(settings("cpp-parallel","cli")["thread_control"],"CLI")
        self.assertEqual(settings("dask-feature","http")["thread_control"],"Scheduler")
        with self.assertRaises(ValueError):
            settings("skarve","warm-files",0)
