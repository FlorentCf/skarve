from pathlib import Path
import hashlib
import json
import os
import tempfile
import unittest

from agreement import MANIFEST
from evidence import database_builds
from postgis import backend, sql_for
from worker import once


class Database(unittest.TestCase):
    def test_only_a_derived_table_name_can_enter_the_build_receipt(self):
        from collect import check_fields
        key = MANIFEST["rasters"]["pop.tif"]["sha256"]
        row = dict(raster="pop.tif",tile=64,rep=3,sha256=key,table=f"bs_{key[:12]}_t64_r3")
        check_fields(row,"build")
        self.assertRaises(ValueError,check_fields,row,"measured")
        for change in (dict(table={"values":[4]}),dict(table="unrelated"),dict(rep=1),
                       dict(tile=128),dict(sha256="0"*64),dict(geometry=[1,2]),dict(rows=[])):
            self.assertRaises(ValueError,check_fields,{**row,**change},"build")

    def test_strict_names(self):
        for table in ('bs_0123456789ab_t64_r1;--', 'other', 'bs_0123456789ab_t64_r4'):
            self.assertRaises(ValueError,sql_for,table)
        q = sql_for("bs_0123456789ab_t128_r3")
        self.assertIn("ST_IntersectionFractions",q)
        self.assertIn("ST_Expand",q)
        self.assertEqual(q.count("%s"),2)

    @unittest.skipUnless(Path("/proc/self/stat").is_file(),"Linux server snapshots")
    def test_backend(self):
        stats = backend(os.getpid())
        self.assertGreater(stats["rss_mib"],0)
        self.assertGreaterEqual(stats["cpu_ms"],0)

    def test_separate_peaks_and_total_cpu(self):
        def run():
            return ["a"],[[12]],[]
        states = iter([dict(cpu_ms=10,rss_mib=1,logical_read=0,physical_read=None),
                       dict(cpu_ms=30,rss_mib=2,logical_read=42,physical_read=None)])
        run.server_counters = lambda:next(states)
        result = once(run)
        self.assertEqual(result["cpu_ms"],result["client_cpu_ms"]+20)
        self.assertEqual(result["server_rss_mib"],2)
        self.assertEqual(result["server_logical_read"],42)
        self.assertIsNone(result["server_physical_read"])

    def test_every_build_must_match_retained_table(self):
        data = MANIFEST["rasters"]["pop.tif"]
        records = [dict(table=f"table{i}",raster="pop.tif",sha256=data["sha256"],cpus=1,
                        tile=64,status="ok",rep=i,ms=1,bytes=23,fingerprint=[12,"aa"]) for i in [3,1,2]]
        meta = dict(cpu_ids=[0,1],holdout="h",scripts={"postgis.py":"p"},
                    tables={"postgis-64":{"pop.tif":dict(table="table3",fingerprint=[12,"aa"])}})
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            (path/"host.json").write_text(json.dumps(dict(program="p",holdout="h",cpu_ids=[0,1])))
            def samples():
                raw = "".join(json.dumps(r)+"\n" for r in records).encode()
                (path/"builds.jsonl").write_bytes(raw)
                meta["db_build"] = hashlib.sha256(raw).hexdigest()
                return database_builds(path,meta)
            self.assertEqual(samples()["postgis-64"][1,"pop.tif"]["costs"],[1,1,1])
            records[2]["fingerprint"] = [15,"bad"]
            with self.assertRaises(ValueError):
                samples()
