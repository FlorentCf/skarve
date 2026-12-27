"""Executable probes for controls that could otherwise manufacture a speedup."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from urllib.request import Request, urlopen

from access import BudgetExceeded, check_limit, measured_call, read_reply, serve
from evidence import access_issue
from worker import loopback_source, skarve_api


class CpuBudgets(unittest.TestCase):
    def test_select_from_full_allocation(self):
        from run import select_cpus
        with patch("run.os.sched_setaffinity") as set_mask, patch("run.os.sched_getaffinity") as read_mask:
            ids = [2,3,7,9,10]
            for n in (1,4,1):
                read_mask.return_value = set(ids[:n])
                select_cpus(ids,n)
                set_mask.assert_called_with(0,set(ids[:n]))
            with self.assertRaises(RuntimeError):
                select_cpus(ids,4)
            for n in (0,-1,len(ids)+1):
                with self.assertRaises(ValueError):
                    select_cpus(ids,n)

    def test_worker_must_use_only_assigned_cpus(self):
        for study in ("higher","grid","percentiles"):
            meta = dict(boundary="warm-files",category=study,cpu_ids=[2,3,7,9,10])
            row = dict(cpus=4,assigned_cpus=[2,3,7,9],observed_cpus=[7])
            self.assertIsNone(access_issue(meta,row))
            for changed in (dict(observed_cpus=[]),dict(observed_cpus=[2,3,7,9,10]),
                            dict(assigned_cpus=[3,7,9,10]),dict(cpus=1)):
                self.assertTrue(access_issue(meta,{**row,**changed}))

    @unittest.skipUnless(hasattr(os,"sched_getaffinity"),"Linux affinity")
    def test_child_mask_after_execution(self):
        from run import worker_cpus
        with subprocess.Popen([sys.executable,"-S","-c","input()"],stdin=subprocess.PIPE) as child:
            try:
                self.assertEqual(worker_cpus(child.pid),sorted(os.sched_getaffinity(0)))
            finally:
                child.communicate(b"\n")


class Imports(unittest.TestCase):
    def test_records_without_extra_packages(self):
        config=dict(boundary="cold", bands=1, fields=["sum"], zones="zones",
                    raster="input", cpus=4, engine="skarve")

        class Fake:
            @staticmethod
            def zonal_stats(zones,raster,fields,*,output,include,threads):
                if output!="records" or include!=["zone_id"]:
                    raise ValueError("Wrong result schema")
                return [{"zone_id":"a","sum":7.5}]

        with patch.dict(sys.modules,{"skarve":Fake,"pandas":None,"numpy":None}):
            for name in ("skarve","skarve-skv"):
                self.assertEqual(skarve_api(dict(config,engine=name))(),(["a"],[[7.5]],[]))
            for name in ("skarve-preload","skarve-preload-skv"):
                self.assertRaises(ImportError,skarve_api,dict(config,engine=name))
            self.assertRaises(ImportError,skarve_api,dict(config,boundary="default"))

    def test_require_the_planned_state(self):
        meta = dict(engines=["skarve","skarve-preload"],boundary="cold")
        for use in (False,True):
            row = dict(engine=meta["engines"][int(use)],pandas_loaded=use,setup_rss_mib=30)
            self.assertIsNone(access_issue(meta,row))
            self.assertTrue(access_issue(meta,dict(row,pandas_loaded=not use)))
            self.assertTrue(access_issue(meta,dict(row,setup_rss_mib=None)))
            self.assertTrue(access_issue(meta,dict(engine=row["engine"])))


class Limits(unittest.TestCase):
    def test_partial_line_does_not_defeat_limit(self):
        with subprocess.Popen([sys.executable, "-c", "import sys; print('x',end='',flush=True); input()"],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as p:
            try:
                self.assertRaises(TimeoutError, read_reply, p, None, .25)
            finally:
                p.kill()
                p.wait()

    def test_read_long_line(self):
        with subprocess.Popen([sys.executable, "-c", "print('x'*200000)"], stdout=subprocess.PIPE) as p:
            self.assertEqual(read_reply(p, None, 10), b"x"*200000 + b"\n")

    def test_peak_not_current(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root/"111").mkdir()
            (root/"111/status").write_text("VmRSS:\t100 kB\nVmHWM:\t524289 kB\n")
            check_limit(111, None, root)
            check_limit(111, 513, root)
            self.assertRaises(BudgetExceeded,check_limit,111,512,root)
        meta = dict(boundary="constrained",memory_mib=512)
        self.assertIsNone(access_issue(meta,{"rss_mib":512}))
        for invalid in [None,True,0,513,float("inf")]:
            self.assertTrue(access_issue(meta,{"rss_mib":invalid}))


class Transfer(unittest.TestCase):
    def test_indexed_shard_suffix(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/"chunk"
            path.write_bytes(b"0123456789")
            with serve({"a/data/c/1/1":path},0,suffixes=True) as server:
                for n in (1,4,10,12):
                    request = Request(server.url_for("a/data/c/1/1"),headers={"Range":f"bytes=-{n}"})
                    with urlopen(request,timeout=5) as response:
                        self.assertEqual(response.status,206)
                        self.assertEqual(response.read(),path.read_bytes()[-n:])
                self.assertEqual(server.snapshot_metrics()["body_bytes"],25)

    def test_http_options(self):
        c = dict(raster="http://127.0.0.1:8081/tiles.skv",boundary="http-tuned",engine="skarve-skv")
        self.assertIn("boundary_read_ahead",loopback_source(c)["http"])
        self.assertIn("max_range_bytes",loopback_source({**c,"engine":"skarve"})["http"])
        zarr=loopback_source({**c,"engine":"skarve","layout":"shard"})["http"]
        self.assertIn("coalesce_gap_bytes",zarr)
        self.assertNotIn("metadata_prefetch_bytes",zarr)
        self.assertNotIn("small_read_page_bytes",zarr)
        self.assertNotIn("max_concurrency",loopback_source({**c,"boundary":"http"})["http"])
        self.assertRaises(ValueError,loopback_source,{**c,"raster":"http://example.org/a"})

    def test_fresh_range_and_cache_hit(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "image"
            path.write_bytes(b"0123456789")
            with serve({"img.tif":path},0) as server:
                class Client:
                    active = True

                    def call(self):
                        if self.active:
                            req = Request(server.url_for("img.tif"),headers={"Range":"bytes=2-5"})
                            with urlopen(req, timeout=5) as r:
                                if r.status != 206 or r.read() != b"2345" or not r.headers.get("ETag"):
                                    raise ValueError("Unexpected HTTP semantics")
                            self.active = False
                        return dict(ok=True)

                client = Client()
                result = measured_call(client,server)
                self.assertEqual(result["http_bytes"],4)
                self.assertEqual(result["http_requests"],1)
                meta = dict(boundary="http",rtt_ms=0)
                self.assertIsNone(access_issue(meta,result))
                for bad in [dict(http_bytes=11), dict(http_requests=0), dict(network={})]:
                    self.assertTrue(access_issue(meta,{**result,**bad}))
                self.assertTrue(access_issue({**meta,"rtt_ms":20},result))
                hit = measured_call(client,server)
                self.assertFalse(hit["ok"])
                self.assertEqual(hit["http_requests"],0)
                self.assertTrue(access_issue(meta,hit))


if __name__ == "__main__":
    unittest.main()
