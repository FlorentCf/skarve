from pathlib import Path
from tempfile import TemporaryDirectory
import json
import shlex
import unittest

from evidence import expected_order
from reopens import arguments, BLOCKS, BUDGET, METHODS, REPS, order, config, runtime
from reproduce import SERIES


class SessionPlan(unittest.TestCase):
    def test_registered_http_orders(self):
        for delay,boundary in BLOCKS:
            step,=SERIES[f"{boundary}-{delay}"]["steps"]
            words=shlex.split(step)
            engines=words[words.index("--engines")+1:words.index("--r-extra")]
            self.assertEqual(METHODS,tuple(engines))
            self.assertEqual(BUDGET,int(words[words.index("--cpus")+1]))
            self.assertEqual(delay,int(words[words.index("--rtt-ms")+1]))
            meta=dict(engines=engines,boundary=boundary,stage="secondary")
            for rep in range(1+REPS):
                self.assertEqual(order(boundary,rep),expected_order(meta,"http",BUDGET,rep))

    def test_launch(self):
        with TemporaryDirectory() as temp:
            args=arguments(Path(temp),"e"*40)
            (args.r_extra/"terra").mkdir(parents=True)
            (args.r_extra/"terra/DESCRIPTION").touch()
            for boundary in ("http","http-tuned"):
                tuned=boundary=="http-tuned"
                for engine in METHODS:
                    cfg=config(args,engine,"http",4,boundary)
                    self.assertEqual(cfg["fields"],["sum"])
                    self.assertEqual(cfg["cache_mib"],128)
                    self.assertEqual(cfg["raster"].endswith(".skv"),engine=="skarve-skv")
                    cmd,env=runtime(args,cfg)
                    self.assertEqual(json.loads(cmd[-1]),cfg)
                    self.assertEqual(env.get("SKARVE_THREADS"),"4" if tuned else None)
                    self.assertEqual(env.get("GDAL_DISABLE_READDIR_ON_OPEN"),"EMPTY_DIR" if tuned else None)
                    self.assertNotIn("SKARVE_HTTP_SHARED_POOL",env)
                    self.assertEqual("SKARVE_LIBRARY" in env,engine.startswith("skarve"))
                    self.assertEqual(cmd[-2].endswith(".R"),engine in ("terra-latest-grid","exactextractr"))

class SessionValidation(unittest.TestCase):
    @staticmethod
    def network(delay,requests):
        return dict(total_requests=requests,head_requests=0,get_requests=requests,
                    status_counts={"206":requests},body_bytes=requests*11,emulated_rtt_ms=delay)

    @staticmethod
    def good():
        return dict(valid=True,slots=1,mismatches=0,null_mismatches=0,
                    answer_sha256="7"*64,max_scaled=1e-14)

    def test_no_laundering_of_missing_sessions_or_unread_inputs(self):
        from reopens_review import compare, schedule
        records=[]
        for ms,b,i,j,e in schedule():
            ratio=2 if e=="skarve" else 3
            entries=[dict(position=k,status="ok",ms=ratio*k,cpu_ms=1,rss_mib=2*k,
                          physical_read=0,logical_read=1,open_inputs_after=0,check=self.good(),
                          network=self.network(ms,2 if k==1 else 0)) for k in (1,2,3)]
            records.append(dict(delay=ms,boundary=b,rep=i,order=j,engine=e,process_ms=25.,
                                calls=entries,failed=None,exit=0))
        cells,pairs=compare(records)
        self.assertEqual(len(cells),40)
        self.assertEqual(len(pairs),340)
        a=cells[0]
        self.assertEqual((a["queries_ms"],a["total_requests"],a["open_2_zero_requests"]),(12,2,13))
        self.assertEqual((a["logical_read"],a["cpu_ms"],a["rss_mib"]),(3,3,6))
        self.assertEqual([r["ratio"] for r in pairs[:5]],[1,1.5,1.5,1.5,1.5])
        records[-1]["exit"]=7
        cells,pairs=compare(records)
        self.assertEqual(sum(not c["eligible"] for c in cells),1)
        self.assertTrue(any(r["verdict"]=="excluded" for r in pairs))
        records[0]["calls"][0]["network"]=self.network(0,0)
        self.assertRaises(ValueError,compare,records)
        records[0]["calls"][0].update(status="invalid")
        self.assertEqual(sum(not c["eligible"] for c in compare(records)[0]),2)
        self.assertRaises(ValueError,compare,records[:-1])

    def test_startup_order_and_clock(self):
        from reopens_review import controls
        rows=[dict(rep=i,order=j,state=s,network=self.network(0,2),method="HEAD",preparation_ns=20,
                   envelope_ns=1500000,to_first_ns=400000,remaining_ns=1100000,ms=1,cpu_ms=.9,
                   check=self.good(),local=self.good() if s=="local" else None)
              for i in range(1+REPS) for j,s in enumerate(order("prelude",i))]
        self.assertEqual([a["to_first_ms"] for a in controls(rows)],[.4]*3)
        next(r for r in rows if r["local"])["local"]["valid"]=False
        self.assertEqual(list(controls(rows))[-1]["passed"],13)
        rows[-1]["remaining_ns"]=0
        self.assertRaises(ValueError,list,controls(rows))
