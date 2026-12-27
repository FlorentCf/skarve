import argparse
from itertools import product
from pathlib import Path
import tempfile
import unittest

from access import serve
from effects import (CASES, METHODS, STATES, REPS, POLICIES, auxiliary_order, order,
                     server_clock, config, runtime, POP)
from agreement import MANIFEST


class Diagnostics(unittest.TestCase):
    def test_interleaving_and_settings(self):
        for case in CASES:
            for cpu in (1,4):
                orders=[]
                for i in range(REPS+1):
                    methods=auxiliary_order(case,cpu,i)
                    self.assertEqual(sorted(methods),sorted(product(METHODS,STATES)))
                    self.assertEqual(methods,auxiliary_order(case,cpu,i))
                    orders.append(tuple(methods))
                self.assertEqual(len(set(orders)),14)
        for delay in (0,20):
            self.assertEqual({tuple(order(POLICIES,"http",delay,i)) for i in range(1,REPS+1)},
                             {POLICIES,POLICIES[::-1]})

    def test_same_input_across_conditions(self):
        args=argparse.Namespace(work=Path("/fixture"),cache_mib=128,library=Path("library"),
                                bindings=Path("bindings"),r=Path("r"),bench=Path("gdal"))
        for case,engine in product(CASES,METHODS):
            cfg=config(args,engine,case,4,"warm-files")
            self.assertEqual(cfg["raster"],str(args.work/MANIFEST["rasters"][POP]["path"]))
            self.assertEqual(runtime(args,cfg)[1]["OMP_NUM_THREADS"],"4")
        cfg=config(args,"skarve","http",4,"http")
        command,env=runtime(args,cfg)
        self.assertNotIn("SKARVE_HTTP_SHARED_POOL",env)
        self.assertTrue(command[1].endswith("/worker.py"))

    def test_loopback_clock_is_shared(self):
        import http.client
        import time
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/"file"
            path.write_bytes(b"0123456789")
            with serve({"file":path},0) as server:
                times=server_clock(server)
                client=http.client.HTTPConnection(*server.server_address,timeout=10)
                try:
                    start=time.perf_counter_ns()
                    client.request("GET","/file",headers={"Range":"bytes=0-4"})
                    self.assertEqual(client.getresponse().read(),b"01234")
                    end=time.perf_counter_ns()
                    self.assertEqual(len(times),1)
                    self.assertEqual(times[0][1],"GET")
                    self.assertTrue(start<=times[0][0]<=end)
                finally:
                    client.close()
