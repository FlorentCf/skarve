"""Keep both stages, all settings and separate definitions in published tables."""
from pathlib import Path
import tempfile
import unittest

from reporting import compare_time, page, render, table, write
from study import ROOT, gather


class Reporting(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data=gather(True)
        cls.files=render(cls.data)

    def test_decisions_are_not_double_counted(self):
        rows=self.data["decisions"]
        self.assertEqual(len(rows),306)
        supported=sum(r["verdict"]=="loss" and not r["rival"].startswith("skarve") for r in rows)
        self.assertIn(f"**{supported} supported losses**",self.files["LOSSES.md"])
        self.assertIn("| Direct | External settings |",self.files["tables/PRIMARY.md"])
        self.assertIn("| SKV | Direct Skarve |",self.files["tables/PRIMARY.md"])

    def test_every_secondary_has_a_section(self):
        parts=page(self.files[k] for k in self.files if k.startswith("tables/"))
        for report in self.data["series"]:
            if report["study"] not in ("primary","confirm"):
                self.assertEqual(parts.count(f"[{report['name']}]("),1)
        self.assertNotIn(" (loss)",self.files["tables/DEFINITIONS.md"])

    def test_no_ratio_for_excluded_results(self):
        self.assertEqual(compare_time({"n":0}),"—")
        self.assertEqual(compare_time(None),"—")

    def test_safe_output_and_rerun(self):
        self.assertRaises(ValueError,write,dict(self.data,pending=["x"]),ROOT)
        with tempfile.TemporaryDirectory() as work:
            self.assertEqual(write(self.data,Path(work)),len(self.files))
            for path,text in self.files.items():
                self.assertTrue((Path(work)/path).read_text().endswith(text))
        self.assertRaises(ValueError,table,["x"],[["one","extra"]])
        self.assertIn(r"&lt;x&gt;\|two",table(["x"],[["<x>|two"]]))
