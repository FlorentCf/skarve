"""A successful trial must have exactly one digest on a validated build."""
from copy import deepcopy
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from public_integrity import ROOT, environment, expected, library, packages, pages, python_packages, read


class ProvenanceTests(unittest.TestCase):
    def setUp(self):
        self.source = dict(id=555, head_sha="a"*40)
        self.digest = "d"*64
        self.info = dict(driver="a"*40, engine="b"*40, library="c"*64,
                         rustc="1.98.1", python="3.12.16", packages=expected(True))
        self.attempts = []
        self.calls = {}
        for case in ("three", "drive"):
            for e in ("skarve", "other", "failed"):
                for i in range(14):
                    status = "ok" if e != "failed" else "unavailable"
                    key = case, 4, e, i
                    self.calls[key] = dict(status=status)
                    item = dict(workload=case, cpus=4, engine=e, rep=i, status=status)
                    if status == "ok":
                        answer = "a"*64 if e == "skarve" or i < 13 else "b"*64
                        item["check"] = dict(valid=True, answer_sha256=answer)
                    self.attempts.append(item)

    def test_roundtrip(self):
        tables = pages(self.attempts, self.info, self.source["id"], self.digest)
        self.assertEqual(read(tables[::-1], self.source, self.digest, self.calls), self.info)
        for r in self.attempts:
            key = r["workload"],r["cpus"],r["engine"],r["rep"]
            self.assertEqual(self.calls[key]["answer_sha256"],r.get("check",{}).get("answer_sha256"))

    def test_truncation_or_identity_change(self):
        tables = pages(self.attempts, self.info, self.source["id"], self.digest)
        self.assertRaises(ValueError,read,tables[1:],self.source,self.digest,self.calls)
        self.assertRaises(ValueError,read,tables,self.source,"b"*64,self.calls)
        self.assertRaises(ValueError,read,tables,dict(self.source,head_sha="b"*40),self.digest,self.calls)
        self.assertRaises(ValueError,read,tables+tables,self.source,self.digest,self.calls)
        changed = deepcopy(self.calls)
        changed["three",4,"skarve",7] = dict(status="invalid")
        self.assertRaises(ValueError,read,tables,self.source,self.digest,changed)
        drift = deepcopy(self.info)
        drift["packages"]["gdal"]["count"] -= 1
        self.assertRaises(ValueError,read,pages(self.attempts,drift,555,self.digest),self.source,self.digest,self.calls)

    def test_no_paths_from_direct_references(self):
        with TemporaryDirectory() as name:
            folder = Path(name)
            pkg = (ROOT / "requirements.lock").read_text()
            metadata = {
                "requirements.txt":pkg + "\nextra @ file:///unrelated.whl\n",
                "driver.txt":"a"*40, "engine.txt":"b"*40,
                "compiler.txt":"release: 1.98.1\nhost: x86_64-unknown-linux-gnu\n",
                "library.sha256":"c"*64+"  /unrelated/library.so",
                "gdal.txt":"# packages\n"+(ROOT/"env/gdal-linux-64.lock").read_text(),
                "r.txt":(ROOT/"env/r-linux-64.lock").read_text()
            }
            for key, value in metadata.items():
                (folder / key).write_text(value)
            meta=dict(commit="b"*40, library_sha256="c"*64, python="3.12.16")
            result = environment(folder, meta, meta["commit"])
            self.assertEqual(result,self.info)
            self.assertNotIn("unrelated",json.dumps(result))
            self.assertNotEqual(python_packages(pkg.replace("exactextract==0.3.0","exactextract==0.2.0")),
                                result["packages"]["pip"])
            self.assertNotEqual(packages(metadata["gdal.txt"].replace("gdal-3.13.4","gdal-3.13.5")),
                                result["packages"]["gdal"])

    def test_library_links_to_the_original_host(self):
        identity = "c"*64
        generic = {"title":"Replication host and build costs", "message":"Library SHA-256 "+identity}
        layout = {"title":"Matched SKV layout trials", "message":json.dumps(dict(library_sha256=identity))}
        for note in (generic, layout):
            self.assertEqual(library(dict(notices=[note])),identity)
        self.assertRaises(ValueError,library,dict(notices=[]))

    def test_identical_counters_between_independent_artifact_reviews(self):
        from public_calls import attach
        from replications import FIXED, FULL, load
        from reproduce import CANDIDATE

        def archived(run):
            return json.loads((ROOT / "data/actions" / f"{run}.json").read_bytes())

        for cases, source, first, second, n in [(FULL,52049175449,52057707913,52061395704,5040),
                                                (FIXED,52058633079,52059755494,52061436515,4704)]:
            reports = load(ROOT / "data/actions" / f"{source}.json", CANDIDATE, cases)
            old = list(attach(archived(source), archived(first), reports))
            builds = {}
            new = list(attach(archived(source), archived(second), reports, builds=builds))
            self.assertEqual(len(builds), 2)
            self.assertEqual(len(new), n)
            self.assertTrue(all(bool(c["answer_sha256"]) == (c["status"] == "ok") for c in new))
            for record in new:
                record.pop("answer_sha256")
                record["review_run"] = first
            self.assertEqual(old, new)
