import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from agreement import CASES, MANIFEST, ROOT
import page_cache as page


def example_host(state):
    files,indexes = {},{}
    for case in page.CASES_SUM:
        for reader in page.GEOMETRY_ROSTER:
            zone,grid = page.names(case,reader)
            digest = MANIFEST["rasters"][CASES[case]["raster"]]["sha256"]
            if reader=="skarve-skv":
                digest = indexes[grid] = "1"*64
            files[zone] = dict(bytes=4097,sha256="2"*64)
            files[grid] = dict(bytes=8192,sha256=digest)
    return dict(category="page-cache",boundary="cli-geojson",cpus=[4],engines=page.GEOMETRY_ROSTER,
                cases=page.CASES_SUM,cache_mib=128,terrio_sha256=page.TERRIO_DIGEST,input_cache=state,
                control=page.CONTROL,page_bytes=4096,pairs=13,stage="secondary",files=files,indexes=indexes)


def sample(state,case,rep,engine,order):
    cold = state=="cold"
    return dict(workload=case,rep=rep,engine=engine,order=order,input_cache=state,cpus=4,
                before=[0,0] if cold else [2,2],after=[2,2],status="ok",ok=True,
                within_pair=page.paired_order(case,engine,rep).index(state),
                logical_read=7676,physical_read=8192 if cold else 0,
                time_ms=(11 if cold else 10) if rep else 900,
                check={"valid":True,"answer_sha256":"a"*64})


class CacheTests(unittest.TestCase):
    def test_strict_state_and_completeness(self):
        for state in page.STATES:
            meta = example_host(state)
            r = sample(state,"three",1,"skarve",1)
            page.verify(meta)
            page.verify_pages(meta,r)
            for x in (dict(before=[1,2]),dict(after=[3,0]),dict(physical_read=-1),
                      dict(within_pair=1-r["within_pair"]),dict(input_cache="none")):
                with self.assertRaises(ValueError):
                    page.verify_pages(meta,{**r,**x})
            with self.assertRaises(ValueError):
                page.verify(dict(meta,files={}))

    def test_same_cpu_engine_and_round_required_for_every_change(self):
        with tempfile.TemporaryDirectory() as work:
            for state in page.STATES:
                d = Path(work)/state
                d.mkdir()
                m = example_host(state)
                (d/"host.json").write_text(json.dumps(m))
                ledger = d/"trials.jsonl"
                with ledger.open("w") as f:
                    for case in m["cases"]:
                        for rep in range(14):
                            for i,e in enumerate(page.expected_order(m,case,4,rep)):
                                page.emit(f,sample(state,case,rep,e,i))
            folders = [Path(work)/name for name in page.STATES]
            result = list(page.changes(*folders))
            self.assertEqual(len(result),63)
            for r in result:
                self.assertEqual(r["identical"],13)
                self.assertEqual(sorted([r["cold_first"],r["warm_first"]]),[6,7])
                self.assertEqual(r["pointwise"],[1.1,1.1])
            with self.assertRaises(ValueError):
                list(page.changes(*folders[::-1]))
            data = ledger.read_text().splitlines()
            ledger.write_text("\n".join(data[:-1])+"\n")
            with self.assertRaises(ValueError):
                list(page.changes(*folders))

    @unittest.skipUnless(sys.platform=="linux" and shutil.which("cc") and shutil.which("dd"),
                         "Requires Linux and a compiler")
    def test_meter_control_and_exec(self):
        with tempfile.TemporaryDirectory() as work:
            exe = Path(work)/"meter"
            subprocess.run(["cc","-Wall","-Wextra","-Werror","-O2","-std=c11","-DCLI_CLOCK",
                            str(ROOT/"cli_io.c"),"-o",str(exe)],check=True)
            def run(*args):
                return list(map(int,subprocess.check_output([exe,*args],text=True).split()))
            self.assertEqual(run("--control"),list(page.CONTROL))
            first,last = [run(shutil.which("dd"),"if=/dev/zero","of=/dev/null","bs=4096",
                              "status=none",f"count={count}") for count in (0,4)]
            for row in (first,last):
                self.assertEqual(row[0],0)
                self.assertEqual(len(row),6)
                self.assertGreater(row[1],0)
            self.assertEqual(last[4]-first[4],16384)
            self.assertEqual(run(shutil.which("false"))[0],1)

    @unittest.skipUnless(sys.platform=="linux","Requires Linux page residency")
    def test_no_global_eviction_and_private_copy_states(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            inputs = [root/"zones",root/"raster"]
            for p in inputs:
                p.write_bytes(b"X"*(page.mmap.PAGESIZE*4+113))
            with self.assertRaises(ValueError):
                page.prepare(inputs,"cold",root/"elsewhere")
            try:
                self.assertEqual(page.prepare(inputs,"cold",root),[0,0])
            except RuntimeError as err:
                self.skipTest(f"Filesystem cannot evict pages: {err}")
            self.assertEqual(page.prepare(inputs,"warm",root),[5,5])
            (root/"shared").hardlink_to(inputs[0])
            with self.assertRaises(ValueError):
                page.prepare(inputs,"cold",root)
