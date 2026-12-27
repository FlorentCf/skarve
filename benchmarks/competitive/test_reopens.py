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
