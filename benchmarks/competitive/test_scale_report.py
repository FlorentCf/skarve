"""Exercise the scaling path from trial records to the report without timing."""
import json
from pathlib import Path
import tempfile
import unittest

from agreement import REG, ROOT
from evidence import analyze, expected_order, read_json
from million import CACHE, CORES, LIMIT, ROSTER, SIZES
from run import sha


def fixture():
    n = REG["secondary"]["repetitions"]
    meta = dict(commit="a"*40, cpus=[CORES], cpu_ids=list(range(CORES)), stage="scale",
                category="many-zones", cases=list(SIZES), pairs=n, boundary="cli", engines=ROSTER,
                cache_mib=CACHE, timeout=LIMIT, registration=sha(ROOT/"registration.json"),
                inputs={name:read_json(ROOT/f"data/scale/{name}.json") for name in SIZES},
                index_sha256="b"*64,
                builds=[dict(rep=i, cpus=CORES, bytes=12345, sha256="b"*64, status="ok", ms=99+i)
                        for i in range(1, REG["secondary"]["compile_reps"]+1)])
    records = []
    for name, count in SIZES.items():
        for rep in range(n+1):
            for j, engine in enumerate(expected_order(meta,name,CORES,rep)):
                ms = 100.123456 + rep + j
                check = dict(valid=True, slots=count*3, max_abs=1.234567890123456e-8,
                             max_scaled=1.234567890123456e-9, tighter=5, mismatches=0,
                             null_mismatches=0, answer_sha256="c"*64)
                records.append(dict(workload=name, engine=engine, cpus=CORES, stage="scale",
                                    boundary="cli", planned=n, rep=rep, order=j, ok=True, status="ok",
                                    ms=ms, client_ms=ms, time_ms=ms, cpu_ms=151.797, rss_mib=100.25,
                                    logical_read=1618033988, physical_read=0, csv_bytes=75262157,
                                    check=check))
    return meta,records


def process(meta,records):
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        (folder/"host.json").write_text(json.dumps(meta))
        (folder/"trials.jsonl").write_text("".join(json.dumps(r)+"\n" for r in records))
        return analyze(folder)


class ScaleReport(unittest.TestCase):
    def test_scale_is_a_three_statistic_batch(self):
        report = process(*fixture())
        self.assertEqual(len(report["cells"]),16)
        self.assertEqual(len(report["pairs"]),26)
        self.assertEqual(len(report["costs"]),4)
        for cell in report["cells"]:
            self.assertTrue(cell["eligible"])
            self.assertEqual(cell["slots"],3*SIZES[cell["case"]])
            self.assertEqual(cell["semantics"],"Planar fractional")
            self.assertAlmostEqual(cell["throughput"],1000*SIZES[cell["case"]]/cell["ms"])

    def test_bad_field_disqualifies_only_its_reader_and_case(self):
        meta,records = fixture()
        records[-1]["check"]["slots"] -= 1
        cells = process(meta,records)["cells"]
        self.assertEqual([(c["case"],c["engine"],c["status"]) for c in cells if not c["eligible"]],
                         [("million",records[-1]["engine"],"invalid")])

    def test_scaling_uses_the_frozen_answer_keys(self):
        meta,records = fixture()
        meta["inputs"]["million"]["reference"] = "0"*64
        with self.assertRaisesRegex(ValueError,"Mismatched dataset"):
            process(meta,records)
