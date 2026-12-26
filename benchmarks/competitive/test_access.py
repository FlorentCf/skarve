"""Executable probes for controls that could otherwise manufacture a speedup."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from urllib.request import Request, urlopen

from access import BudgetExceeded, check_limit, measured_call, read_reply, serve
from evidence import access_issue
from worker import loopback_source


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
    def test_http_options(self):
        c = dict(raster="http://127.0.0.1:8081/tiles.skv",boundary="http-tuned",engine="skarve-skv")
        self.assertIn("boundary_read_ahead",loopback_source(c)["http"])
        self.assertIn("max_range_bytes",loopback_source({**c,"engine":"skarve"})["http"])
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
