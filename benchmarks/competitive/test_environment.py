from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import unittest

from agreement import ROOT
from env.vendor import SOURCES, verified
from reproduce import CANDIDATE
from study import LOCAL_LIBRARY

ENV = ROOT/"env"


class Environment(unittest.TestCase):
    def test_receipts(self):
        host = json.loads((ENV/"local.json").read_text())
        self.assertEqual(host["engine"], CANDIDATE)
        self.assertEqual(host["local_artifacts"]["libraster_engine.so"], LOCAL_LIBRARY)
        for digest in host["local_artifacts"].values():
            self.assertRegex(digest, r"^[a-f0-9]{64}$")
        for source in SOURCES.values():
            self.assertRegex(source["url"], r"^https://codeload\.github\.com/[\w.-]+/[\w.-]+/tar.gz/[a-f0-9]{40}$")
            self.assertRegex(source["sha256"], r"^[a-f0-9]{64}$")
            self.assertGreater(source["bytes"],0)

    def test_offline_download_rejects_mismatch(self):
        with tempfile.TemporaryDirectory() as name:
            path = Path(name)/"archive"
            path.write_bytes(b"first")
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            self.assertEqual(verified("",path,5,digest),path)
            path.write_bytes(b"other")
            self.assertRaises(ValueError,verified,"",path,5,digest)
            self.assertRaises(ValueError,verified,"",path,4,digest)

    def test_environments_match_version_manifests(self):
        for lock in (ENV/"wheels").glob("*.lock"):
            for line in lock.read_text().splitlines():
                self.assertRegex(line,r"^[A-Za-z0-9_.-]+==[A-Za-z0-9_.-]+ --hash=sha256:[0-9a-f]{64}$")
        for group, manifest in [("py",ROOT/"requirements.lock"), ("sampling",ENV/"sampling.lock"),
                               ("geoarrow",ENV/"sedona-extra.lock")]:
            actual = [s.split(" ",1)[0] for s in (ENV/f"wheels/{group}.lock").read_text().splitlines()]
            self.assertEqual(actual,manifest.read_text().splitlines())
        for lock in ENV.glob("*-linux-64.lock"):
            first,*lines = lock.read_text().splitlines()
            self.assertEqual(first,"@EXPLICIT")
            self.assertTrue(lines)
            for s in lines:
                self.assertTrue(re.fullmatch(r"https://conda\.anaconda\.org/conda-forge/(noarch|linux-64)/[^#? ]+#[0-9a-f]{64}",s),lock)

    def test_installer_syntax(self):
        for script in ("env/install.sh","env/terrio.sh","install_cli.sh","postgres.sh","replicate.sh"):
            subprocess.run(["bash","-n",ROOT/script],check=True)
