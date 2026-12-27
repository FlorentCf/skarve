import argparse
from itertools import product
from pathlib import Path
import tempfile
import unittest

from access import serve
from effects import (CASES, METHODS, STATES, REPS, POLICIES, auxiliary_order, order,
                     server_clock, config, runtime, POP)
from agreement import MANIFEST
import effects_review as review


class Diagnostics(unittest.TestCase):
    def test_metadata_pairs_preserve_misses(self):
        names="case cpus rep order engine state path".split()
        rows=[dict(zip(names,key),ms=2 if key[5]=="statistics" else 1,cpu_ms=.2,
                   error=0,digest="a"*64,status="ok",logical_read=11*int(key[5]=="statistics"),
                   physical_read=None) for key in review.schedule()]
        self.assertEqual(len(rows),2240)
        ans=list(review.sidecars(rows))
        self.assertEqual(len(ans),80)
        for r in ans:
            self.assertEqual((r["paired"]["ratio"],r["identical"]),(2.,13))
            self.assertEqual(r["logical_read_difference"],11)
            self.assertIsNone(r["physical_read_difference"])
        rows[0]["status"]="invalid"
        self.assertEqual(sum(r["paired"] is None for r in review.sidecars(rows)),1)
        rows[0]["path"]^=1
        self.assertRaises(ValueError,list,review.sidecars(rows))

    def test_clock_split_and_process_pairing(self):
        names="delay rep order policy call".split()
        rows=[dict(zip(names,key),ms=1 if key[3]=="default" else 2,cpu_ms=.5,digest="f"*64,
                   error=0,logical_read=65,valid=True,first_method="HEAD",to_first_ns=2100000,
                   remaining_ns=400000,envelope_ns=2500000,gets=5,heads=1,body=400)
              for key in review.sequence()]
        self.assertEqual(len(rows),168)
        data=review.lifecycle(rows)
        self.assertEqual(len(data["calls"]),12)
        self.assertEqual(len(data["new_over_default"]),6)
        self.assertEqual(data["calls"][0]["to_first_ms"],2.1)
        self.assertEqual(data["new_over_default"][-1]["ratio"],2.)
        rows[-1]["valid"]=False
        self.assertEqual(review.lifecycle(rows)["new_over_default"][-1]["verdict"],"excluded")
        self.assertRaises(ValueError,review.lifecycle,rows[:-1])
        rows[1]["to_first_ns"]+=1
        self.assertRaises(ValueError,review.lifecycle,rows)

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
