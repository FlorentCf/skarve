from __future__ import annotations

import json
from unittest import TestCase

from agreement import MANIFEST, REG, ROOT
from evidence import read_json, rows
from replications import BUDGETS, CANDIDATE, RUST, RUST_ENGINES, pages, review
from run import sha
import rust_review


class RustVersionCheck(TestCase):
    def setUp(self):
        diagnostic=ROOT/"data/diagnostic/diag-versions"
        meta=read_json(diagnostic/"host.json")
        self.assertEqual(meta["commit"],CANDIDATE)
        self.assertEqual(meta["stage"],"diagnostic")
        self.assertEqual(meta["cases"],list(RUST))
        observed=list(rows(diagnostic/"trials.jsonl"))
        self.assertEqual(len(observed),21)
        self.assertEqual({(r["workload"],r["engine"]) for r in observed},
                         {(k,v) for k in RUST for v in ("controlledburn-rs","controlledburn-033","cbr")})
        self.assertTrue(all(r["rep"]==0 and r["status"]=="ok" for r in observed))
        # Test the public format with the real trial programs and all controls.
        meta.update(cpus=list(BUDGETS),stage="secondary",pairs=REG["secondary"]["repetitions"],
                    engines=list(RUST_ENGINES))
        self.raw=rust_review.receipt(meta)
        self.assertLess(len(self.raw.encode()),3900)

    def test_program_and_lock(self):
        doc=json.loads(self.raw)
        rust_review.verify(doc,RUST_ENGINES,BUDGETS)
        for edit in (dict(engines=doc["engines"][:-1]),dict(scripts={}),dict(reference={}),
                     dict(cbr_install="b"*64),dict(current_sha256=doc["coverage_sha256"])):
            self.assertRaises(ValueError,rust_review.verify,{**doc,**edit},RUST_ENGINES,BUDGETS)

    def test_coverage_budget_pages(self):
        rasters=sorted({MANIFEST["workloads"][k]["raster"] for k in RUST})
        builds="\n".join(f"{r} {n} {name} 42 100 ok" for r in (1,2,3) for n in BUDGETS for name in rasters)
        host=(f"Engine {CANDIDATE} • processor\nLibrary SHA-256 "+"d"*64+
              "\nHoldout SHA-256 "+sha(ROOT/"holdout.json")+"\nTrials SHA-256 "+"e"*64+"\nIndex build\n"+builds)
        notes=[dict(title="Replication host and build costs",message=host),
               dict(title=rust_review.HEADER,message=self.raw)]
        for case in RUST:
            for n in BUDGETS:
                body=[f"{n} | {k} | 10 | 50 | 8 | 1e-10 | "+" ".join(["10"]*13) for k in RUST_ENGINES]
                notes.append(dict(title=f"Holdout replication · {case} · {n} CPU",
                                  message="CPUs | configuration\n"+"\n".join(body)))
        merged=pages(notes,RUST)
        job=dict(id=71,conclusion="success",notices=[dict(title=k,message=v) for k,v in merged.items()])
        report=review(job,42,CANDIDATE,RUST)
        self.assertEqual(len(report["cells"]),182)
        self.assertEqual(len(report["pairs"]),322)
        self.assertEqual(len(report["costs"]),28)
