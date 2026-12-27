"""Regression checks for the offline release inventory."""
import hashlib
from pathlib import Path
import tempfile
import unittest

from verify_study import check_links, compare, fingerprint


class InventoryTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        (self.root / "tables").mkdir()
        (self.root / "tables/table.md").write_text("[home](../README.md#overview)")
        self.doc = self.root / "README.md"
        self.doc.write_text("[table](tables/table.md) and [folder](tables)\n\n"
                            "[reference](https://example.org/ref)\n```\n[code](example.md)\n```\n")
        self.paths = {Path("README.md"), Path("tables/table.md")}

    def test_links(self):
        self.assertEqual(check_links(self.root, self.paths), 3)
        (self.root / "local.md").write_text("only on disk")
        self.doc.write_text("[untracked](local.md)")
        with self.assertRaisesRegex(ValueError, "local.md"):
            check_links(self.root, self.paths)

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
