"""Check study-to-worker accounting without access to the artifact host."""
from __future__ import annotations

import json
from pathlib import Path
import tempfile
import unittest

from public_index import entry,section,workers,write
from reproduce import CANDIDATE,PRELIMINARY,ROOT


class Index(unittest.TestCase):
    def test_build_counts_and_json(self):
        item=entry(ROOT/"data/rc/public/commands",CANDIDATE)
        self.assertEqual(item["trials"],5096)
        self.assertEqual(item["builds"],78)
        self.assertIsNone(item["diagnostic_sha256"])
        health=entry(ROOT/"data/rc/public/probes",CANDIDATE)
        self.assertEqual((health["trials"],health["builds"]),(0,0))
        self.assertTrue(health["diagnostic_sha256"])
        mixed=entry(ROOT/"data/rc/public/reopens",CANDIDATE)
        self.assertTrue(mixed["diagnostic_sha256"])
        self.assertEqual((mixed["trials"],mixed["builds"]),(0,78))
        with tempfile.TemporaryDirectory() as d:
            rows=[item,health,mixed]
            write(rows,Path(d))
            self.assertEqual(json.loads((Path(d)/"public_workers.json").read_bytes()),rows)
            text="\n".join(section(rows))
            for r in rows:
                self.assertIn(str(r["measurement"]),text)
                self.assertIn(str(r["review"]),text)
                self.assertIn(r["receipt"],text)

    def test_no_mixed_or_hidden_runs(self):
        self.assertEqual(workers(dict(candidate=PRELIMINARY)),[])
        self.assertRaises(ValueError,entry,ROOT/"data/rc/public/commands",PRELIMINARY)
        self.assertRaises(ValueError,workers,dict(candidate=CANDIDATE,pending=["test"],series=[]))
