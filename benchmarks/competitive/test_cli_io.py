import copy
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

import cli_io
from agreement import ROOT
from evidence import read_json


class ReplayTests(unittest.TestCase):
    def test_silent_absence_and_impossible_readings_are_rejected(self):
        for text in ("", "1 2 3 4 5 6", "5 2 10 1 0 -1 5", "1 ok 5 0 0 0 0"):
            with self.assertRaises(ValueError):
                cli_io.counters(text)
        self.assertEqual(cli_io.counters("77 5 4 3 2 1 0")["physical_read"],2)

    def test_replay_preserves_exclusions_and_reports_unmatched_hashes(self):
        bad = dict(valid=False,answer_sha256="b"*64)
        rows = [dict(rep=i,check=bad,csv_bytes=55,ok=True) for i in range(14)]
        compare = lambda expected:cli_io.matches(rows,expected,55,"csv_bytes")
        self.assertEqual(compare(bad),14)
        rows[0]["csv_bytes"] = 54
        self.assertEqual(compare(bad),13)
        self.assertEqual(compare(dict(bad,answer_sha256="a"*64)),0)
        with self.assertRaises(ValueError):
            compare(dict(bad,valid=True))
        rows.pop()
        with self.assertRaises(ValueError):
            compare(bad)

    def test_every_configuration_twice(self):
        from test_scale_report import fixture
        scale,_ = fixture()
        for meta in (scale,*(read_json(ROOT/"data/measured"/p/"host.json")
                             for p in ("native-cli","features-cli"))):
            order = list(cli_io.schedule(meta))
            cases = [(w,n,e)for w in meta["cases"] for n in meta["cpus"] for e in meta["engines"]]
            self.assertEqual(len(order),2*len(cases))
            for rep in (1,2):
                self.assertCountEqual([(w,n,e) for w,n,t,e in order if t==rep],cases)

    @unittest.skipUnless(sys.platform=="linux" and shutil.which("cc") and shutil.which("dd"),
                         "Needs Linux accounting, a C compiler and dd")
    def test_measures_a_waited_command_without_including_the_counter_read(self):
        with tempfile.TemporaryDirectory() as work:
            exe = Path(work)/"meter"
            subprocess.run(["cc","-Wall","-Wextra","-Werror","-O2","-std=c11",
                            str(ROOT/"cli_io.c"),"-o",str(exe)],check=True)
            def read(*args):
                return cli_io.counters(subprocess.check_output([exe,*args],text=True))
            self.assertEqual(tuple(read("--control").values()),cli_io.CONTROL)
            def dd(n):
                return read(shutil.which("dd"),"if=/dev/zero","of=/dev/null",
                            "bs=4096",f"count={n}","status=none")
            # Executable loader reads are included on both sides.
            baseline,full = dd(0),dd(4)
            self.assertEqual([full[k]-baseline[k] for k in cli_io.FIELDS[:4]],[16384,16384,4,4])
            with self.assertRaises(subprocess.CalledProcessError):
                read(shutil.which("false"))

    def test_offline_links(self):
        for tag in cli_io.TAGS:
            path = ROOT/"data/definitions"/f"io_{tag}.json"
            if not path.exists():
                continue
            receipt = read_json(path)
            folder = ROOT/"data/rc/measured"/receipt["series"]
            self.assertEqual(receipt["study"],tag)
            cli_io.verify(receipt,folder)
            for field in ("replay","matches","logical_read"):
                changed = copy.deepcopy(receipt)
                changed["calls"][0][field] = -1
                with self.assertRaises(ValueError):
                    cli_io.verify(changed,folder)
