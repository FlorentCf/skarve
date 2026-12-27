from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from audit_decisions import location
import recheck as check
from study import RELEASE, CANDIDATE, read_json


class Verification(unittest.TestCase):
    def test_matched_remote_ledgers_and_candidate(self):
        folder=RELEASE/"public/http"
        reports=check.inputs(folder,"http",CANDIDATE)
        self.assertEqual(len(reports),4)
        self.assertTrue(all(r["commit"]==CANDIDATE for r in reports))
        self.assertEqual(sum(sum(c["recorded"] for c in r["cells"]) for r in reports),560)
        self.assertRaises(ValueError,check.inputs,folder,"family",CANDIDATE)
        self.assertRaises(ValueError,check.inputs,folder,"http","f"*40)

    def test_panel_replay(self):
        source=read_json(RELEASE/"runs.json")["layouts"]
        review=read_json(RELEASE/"counters.json")["layouts"]
        reports=check.panel("layouts",source,review,CANDIDATE)
        self.assertEqual(len(reports),2)
        self.assertTrue(all("environment" in r and r["counter_run"]==review for r in reports))
        self.assertRaises(ValueError,check.panel,"layouts",source,review,"f"*40)
        self.assertRaises(ValueError,check.panel,"layouts",source,None,CANDIDATE)

    def test_paid_conversions_use_their_own_worker(self):
        sessions=check.inputs(RELEASE/"public/formats","formats",CANDIDATE)
        self.assertEqual([s["study"] for s in sessions],["repeat-tiles","repeat-owned"])
        self.assertEqual(sum(sum(c["recorded"] for c in s["cells"]) for s in sessions),2170)
        self.assertRaises(ValueError,check.inputs,RELEASE/"public/formats","sessions",CANDIDATE)

    def test_no_fallback_to_old_ledger(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            with patch("recheck.RECHECK",root),patch("recheck.frozen",return_value="f"*40):
                (root/"freeze.json").write_text('{"handoff":{"created_at":"2026-01-01"}}')
                self.assertRaises(ValueError,check.gather)
                study=check.gather(partial=True)
                self.assertEqual(study["series"],[])
                self.assertEqual(set(study["pending"]),set(check.PANELS)|set(check.WORKERS)|set(check.DIAGNOSTICS))
                self.assertRaises(ValueError,check.render,study)
                self.assertRaises(ValueError,check.publish,study)
        self.assertRaises(ValueError,location,"c"*40)

    def test_original_family_intact(self):
        outcomes=check.original()
        self.assertEqual(len(outcomes),306)
        self.assertEqual(sum(p["triggered"] for p in outcomes),6)
        self.assertEqual(sum(p["verdict"]=="loss" for p in outcomes),16)
