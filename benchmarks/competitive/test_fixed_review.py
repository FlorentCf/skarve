from copy import deepcopy
import json
import unittest

from agreement import CASES, ROOT
from evidence import read_json
import fixed_review as fixed
from operator_builds import checked
from replications import BUDGETS, FIXED_ENGINES, pages, review
from reproduce import CANDIDATE


class FixedCoverageTests(unittest.TestCase):
    def setUp(self):
        meta = read_json(ROOT/"data/measured/operators/host.json")
        plans = checked(ROOT/"data/build/build-operators",meta)
        builds = "\n".join(f"{r} {n} {name} 42 100 ok" for r in (1,2,3) for n in BUDGETS
                           for name in sorted({CASES[c]["raster"] for c in fixed.CASES}))
        self.tables = {
            "Replication host and build costs": f"Engine {CANDIDATE} • processor\nLibrary SHA-256 " +
            "a"*64 + "\nHoldout SHA-256 " + meta["holdout"] + "\nTrials SHA-256 " + "b"*64 + "\nIndex build\n" + builds}
        expected = read_json(ROOT/"data/definitions/public_drivers.json")[fixed.DRIVER]
        header = {**meta, "operators": {k:meta["operators"][k] for k in fixed.FRESH},
                  "cases":list(fixed.CASES),"cpus":list(BUDGETS),"engines":list(FIXED_ENGINES),"scripts":expected}
        # Use the real program receipt format with a synthetic build identifier.
        from unittest.mock import patch
        from pathlib import Path
        import run
        def file_id(path):
            return "b"*64 if Path(path).suffix==".jsonl" else run.sha(path)
        with patch.object(fixed,"sha",file_id):
            receipt = fixed.receipt(header,ROOT)
        self.tables[fixed.HEADER] = json.dumps(receipt,separators=(",",":"))
        for n in BUDGETS:
            self.tables[f"{fixed.COSTS} · {n} CPU"] = json.dumps(fixed.bill(plans,4))
            for name in fixed.CASES:
                lines = [f"{n} | {k} | 10 | 50 | 8 | 1e-10 | "+" ".join(["10"]*13) for k in FIXED_ENGINES]
                self.tables[f"Holdout replication · {name} · {n} CPU"] = "CPUs | configuration\n" + "\n".join(lines)

    def test_accounting(self):
        def notices(t):
            return [dict(title=k,message=v) for k,v in t.items()]
        self.assertTrue(all(len(body.encode())<4060 for body in self.tables.values()))
        joined = pages(notices(self.tables),fixed.CASES)
        result = review(dict(conclusion="success",id=7,notices=notices(joined)),42,CANDIDATE,fixed.CASES)
        self.assertEqual(len(result["cells"]),168)
        self.assertEqual(len(result["pairs"]),294)
        self.assertEqual(len(result["costs"]),154)
        rows = [r for r in result["costs"] if r["target"]=="extractrs-ram"]
        self.assertTrue(all(r["bytes"]==0 and "RAM" in r["cost_scope"] for r in rows))
        self.assertEqual(next(r for r in rows if r["case"]=="admin")["original"],2600960)
        self.assertEqual({r["alternative"] for r in rows},{"skarve","exact-feature","extractrs"})

    def test_missing_duplicate_wrong_cost_and_changed_packages(self):
        k = f"{fixed.COSTS} · 1 CPU"
        bill = json.loads(self.tables[k])
        bad = deepcopy(bill)
        bad[0][3] = 100
        for items in (bill[:-1], [*bill,bill[0]], bad):
            self.assertRaises(ValueError,fixed.verify,{**self.tables,k:json.dumps(items)},FIXED_ENGINES,BUDGETS)
        header = json.loads(self.tables[fixed.HEADER])
        for k in ("operators","scripts","reference","engines","cpus","gdal_lock","lock","build_digest"):
            data = {**self.tables,fixed.HEADER:json.dumps({**header,k:""})}
            self.assertRaises(ValueError,fixed.verify,data,FIXED_ENGINES,BUDGETS)
