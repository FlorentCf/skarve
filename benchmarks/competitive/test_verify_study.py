"""Regression checks for the offline release inventory."""
import hashlib
from pathlib import Path
import tempfile
import unittest

from verify_study import check_links, compare, fingerprint, replacement_stage


class InventoryTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        (self.root / "tables").mkdir()
        (self.root / "tables/table.md").write_text("[home](../README.md#overview)")
        self.doc = self.root / "README.md"
        self.doc.write_text("# Overview\n[table](tables/table.md) and [folder](tables)\n\n"
                            "[reference](https://example.org/ref)\n```\n[code](example.md)\n```\n")
        self.paths = {Path("README.md"), Path("tables/table.md")}

    def test_links(self):
        self.assertEqual(check_links(self.root, self.paths), 3)
        (self.root / "local.md").write_text("only on disk")
        self.doc.write_text("[untracked](local.md)")
        with self.assertRaisesRegex(ValueError, "local.md"):
            check_links(self.root, self.paths)

    def test_candidate_handoff_is_distinct_from_a_partial_or_complete_study(self):
        freeze=Path("data/recheck/freeze.json")
        cohort={Path(s) for s in ("RECHECK.md","recheck.html","RECHECK_LOSSES.md","RECHECK_METHODS.md",
                                  "data/recheck/intervals.csv","data/recheck/export/decisions.csv")}
        self.assertIsNone(replacement_stage(self.paths))
        self.assertEqual(replacement_stage(self.paths|{freeze}),"handoff")
        self.assertEqual(replacement_stage(self.paths|{freeze}|cohort),"evaluation")
        for item in cohort|{Path("tables/RECHECK_VALIDATION.md"),Path("data/recheck/public/http/receipt.json")}:
            self.assertRaises(ValueError,replacement_stage,self.paths|{item})
            self.assertRaises(ValueError,replacement_stage,self.paths|{freeze,item})
        for item in cohort:
            self.assertRaises(ValueError,replacement_stage,(cohort-{item})|{freeze})

    def test_duplicate_and_escaped_headings(self):
        self.doc.write_text("# Overview\n## Zürich, 3 km?\n## Zürich, 3 km?\n"
                            "[second](#z%C3%BCrich-3-km-1)\n")
        self.assertEqual(check_links(self.root, self.paths), 2)
        self.doc.write_text("# Overview\n[missing](#removed)\n```\n# Removed\n```\n")
        with self.assertRaisesRegex(ValueError, "Missing heading.*removed"):
            check_links(self.root, self.paths)
        self.doc.write_text("# Summary\n")
        with self.assertRaisesRegex(ValueError, "Missing heading.*overview"):
            check_links(self.root, self.paths)

    def test_source_links(self):
        paths = self.paths | {Path("example.py")}
        (self.root / "example.py").write_text("one\ntwo\n")
        self.doc.write_text("# Overview\n[code](example.py#L1-L2)")
        self.assertEqual(check_links(self.root, paths), 2)
        for span in ("L2-L1", "L0", "L3", "L1-L3"):
            self.doc.write_text(f"# Overview\n[code](example.py#{span})")
            with self.assertRaisesRegex(ValueError, "Invalid line range"):
                check_links(self.root, paths)

    def test_fingerprints(self):
        known = fingerprint(self.root, self.paths)
        self.assertEqual(known["README.md"]["sha256"], hashlib.sha256(self.doc.read_bytes()).hexdigest())
        compare(known, fingerprint(self.root, self.paths))
        smaller = fingerprint(self.root, {Path("README.md")})
        for before, after in ((known, smaller), (smaller, known)):
            with self.assertRaisesRegex(ValueError, "table.md"):
                compare(before, after)
        self.doc.write_text("changed")
        with self.assertRaisesRegex(ValueError, "README.md"):
            compare(known, fingerprint(self.root, self.paths))

    def test_missing_evidence(self):
        with self.assertRaisesRegex(ValueError, "records"):
            fingerprint(self.root, {Path("records")})
