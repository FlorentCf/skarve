from __future__ import annotations

import csv
import gzip
import io
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from export_study import compact, csv_bytes, html, label, pack, write_exports


def example():
    row = dict(engine="terrio", series="a", case="retail", cpus=4, raster="pop.tif", boundary="warm-files",
               planned=13,completed=0,failed=13,status="failed",counts={"unavailable":13},
               ms=None, answer_count=0, eligible=False, reason="</script><script>unexpected()</script>")
    report = dict(name="a", study="test", source="data/measured/a", location="Local",
                  cells=[row], pairs=[], costs=[], all_in=[])
    return dict(candidate="a"*40, pending=[], series=[report], decisions=[])


class Export(unittest.TestCase):
    def test_packed_rows_preserve_numbers_and_nulls(self):
        rows = [dict(engine="first", ms=1.5, max_abs=0), dict(engine="second", ms=None, extras=[2, 1])]
        table = pack(rows)
        self.assertEqual(table["columns"], ["engine", "ms", "extras", "max_abs"])
        self.assertEqual(table["rows"], [["first", 1.5, None, 0], ["second", None, [2, 1], None]])
        self.assertRaises(ValueError, compact, {"bad":float("inf")})

    def test_csv_quotes_newlines_and_defends_against_formula_interpretation(self):
        table = pack([dict(engine='a,"b"\nc', ms=-2.2, reason="\t=2+2", extra=["a","b"])])
        row, = csv.DictReader(io.StringIO(csv_bytes(table).decode(), newline=""))
        self.assertEqual(row, {"engine":'a,"b"\nc', "ms":"-2.2", "reason":"'\t=2+2", "extra":'["a","b"]'})

    def test_html_does_not_execute_error_messages(self):
        data = example()
        page = html(data)
        self.assertNotIn("<script>unexpected()",page)
        raw = page.split('id="observations">', 1)[1].split("</script>", 1)[0]
        self.assertIn(data["series"][0]["cells"][0]["reason"], json.loads(raw)["cells"]["rows"][0])
        self.assertIn("connect-src 'none'",page)
        self.assertNotIn("<script src=",page)

    def test_workloads_and_missing_metadata(self):
        self.assertEqual(label({"case":"million"})["zones"],1_000_000)
        self.assertEqual(label({"case":"retail"})["zones"],256)
        data = example()
        data["series"][0]["cells"][0]["raster"]="unknown"
        self.assertRaises(ValueError,html,data)

    def test_final_exports_are_repeatable_and_refuse_incomplete_inputs(self):
        with TemporaryDirectory() as tmp:
            out = Path(tmp)/"exports"
            data = example()
            self.assertRaises(ValueError,write_exports,dict(data,pending=["primary"]),out)
            self.assertFalse(out.exists())
            write_exports(data,out)
            first = (out/"study.json.gz").read_bytes()
            self.assertEqual(json.loads(gzip.decompress(first)),data)
            self.assertEqual({p.name for p in out.glob("*.csv")}, {
                "cells.csv","pairs.csv","costs.csv","all_in.csv","decisions.csv",
                "strongest.csv","status.csv","tradeoffs.csv"})
            with (out/"cells.csv").open(newline="") as stream:
                cell, = csv.DictReader(stream)
                self.assertIn("configured_threads",cell)
                self.assertTrue(cell["thread_note"])
            with (out/"status.csv").open(newline="") as stream:
                status, = csv.DictReader(stream)
                self.assertEqual(status["project"],"Terrio")
                self.assertEqual(status["unavailable"],"13")
            write_exports(data,out)
            self.assertEqual((out/"study.json.gz").read_bytes(),first)
