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

    def test_inventory_does_not_transfer_an_untested_study(self):
        samples=check.inputs(RELEASE/"public/http","http",CANDIDATE)
        text="\n".join(check.scope(dict(series=samples,recheck=True)))
        self.assertIn("| primary | 180 | 0 | Initial only |",text)
        self.assertIn("| http-0 | 10 | 10 | Both |",text)
        self.assertIn("[original inventory](METHODS.md)",text)
        self.assertRaises(ValueError,list,check.scope(dict(series=[])))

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

    def test_scale_and_lzw_grid_replicas_keep_every_public_job(self):
        from public_scale import export_rows
        sources=read_json(RELEASE/"runs.json")
        controls=read_json(RELEASE/"counters.json")
        for key in ("transfer","strips","scale"):
            reports=check.panel(key,sources[key],controls.get(key),CANDIDATE)
            self.assertEqual(len(reports),2)
            self.assertEqual({q["study"] for q in reports},{key})
            self.assertEqual({q["commit"] for q in reports},{CANDIDATE})
        data=dict(recheck=True,candidate=CANDIDATE,series=reports)
        rows=list(export_rows(data))
        self.assertEqual(len(rows),2*2*8*14)
        self.assertEqual({r["run"] for r in rows},{sources["scale"]})
        self.assertEqual(len({r["job"] for r in rows}),2)
        self.assertRaises(ValueError,list,export_rows(dict(data,candidate="a"*40)))
        self.assertRaises(ValueError,list,export_rows(dict(data,series=[*reports,dict(study="million")])))
        self.assertRaises(ValueError,check.panel,"scale",sources["scale"],controls["full"],CANDIDATE)

    def test_transfer_requires_a_frozen_object_and_matching_job(self):
        guard=check.replications.check_release_commit
        guard(CANDIDATE)
        with tempfile.TemporaryDirectory() as d,patch("freeze.RECHECK",Path(d)), \
                patch("freeze.frozen",return_value="d"*40):
            self.assertRaises(ValueError,guard,"d"*40)
            (Path(d)/"freeze.json").touch()
            guard("d"*40)
            self.assertRaises(ValueError,guard,"f"*40)
            self.assertRaises(ValueError,check.panel,"transfer",read_json(RELEASE/"runs.json")["transfer"],
                              read_json(RELEASE/"counters.json")["transfer"],"d"*40)

    def test_specialist_panels_require_matching_revisions_and_dependencies(self):
        sources=read_json(RELEASE/"runs.json")
        reviews=read_json(RELEASE/"counters.json")
        for key in ("fixed","rust"):
            reports=check.panel(key,sources[key],reviews[key],CANDIDATE)
            self.assertEqual(len(reports),2)
            for report in reports:
                self.assertEqual("r" in report["environment"]["packages"],key=="rust")
            self.assertRaises(ValueError,check.panel,key,sources[key],reviews[key],"d"*40)

    def test_no_fallback_to_old_ledger(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            with patch("recheck.RECHECK",root),patch("recheck.frozen",return_value="f"*40):
                (root/"freeze.json").write_bytes((RELEASE/"freeze.json").read_bytes())
                self.assertRaises(ValueError,check.gather)
                study=check.gather(partial=True)
                self.assertEqual(study["series"],[])
                self.assertEqual(set(study["pending"]),set(check.PANELS)|set(check.WORKERS)|set(check.DIAGNOSTICS))
                self.assertRaises(ValueError,check.render,study)
                self.assertRaises(ValueError,check.publish,study)
        self.assertRaises(ValueError,location,"c"*40)

    def test_require_the_posted_sha_and_ci_before_measurement(self):
        record=read_json(RELEASE/"freeze.json")
        self.assertEqual(check.earliest_start(record),"2026-12-27T02:32:36Z")
        record["handoff"]["updated_at"]="2026-12-27T03:00:00Z"
        self.assertEqual(check.earliest_start(record),"2026-12-27T03:00:00Z")
        record["workflows"][0]["updated_at"]="2026-12-27T04:00:00Z"
        self.assertEqual(check.earliest_start(record),"2026-12-27T04:00:00Z")
        record["handoff"]["created_at"]="not a timestamp"
        self.assertRaises(ValueError,check.earliest_start,record)

    def test_original_family_intact(self):
        outcomes=check.original()
        self.assertEqual(len(outcomes),306)
        self.assertEqual(sum(p["triggered"] for p in outcomes),6)
        self.assertEqual(sum(p["verdict"]=="loss" for p in outcomes),16)
