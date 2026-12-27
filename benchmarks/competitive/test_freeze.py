from copy import deepcopy
import unittest

from candidate import TRACKED, TREES
from freeze import CANDIDATE, ROOT, read_json, validate


class Handoff(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.record=read_json(ROOT/"data/rc/freeze.json")

    def test_baseline_run_identity(self):
        self.assertEqual(validate(self.record,CANDIDATE),CANDIDATE)
        engine=self.record["engine"]
        self.assertEqual(engine["tree"],TREES[CANDIDATE])
        self.assertEqual(engine["git_listing_sha256"],TRACKED[CANDIDATE])
        self.assertEqual(engine["tracked_files"],655)
        self.assertTrue(engine["delta"]["same_commit"])

    def test_wrong_job_or_ci_target(self):
        self.assertRaises(ValueError,validate,self.record,"d"*40)
        for key,value in (("conclusion","failure"),("head_sha","a"*40),("head_branch","main")):
            bad=deepcopy(self.record)
            bad["workflows"][0][key]=value
            self.assertRaises(ValueError,validate,bad,CANDIDATE)
        for k in (0,1):
            bad=deepcopy(self.record)
            bad["workflows"][k]["jobs"][0]["conclusion"]="cancelled"
            self.assertRaises(ValueError,validate,bad,CANDIDATE)
            bad=deepcopy(self.record)
            bad["workflows"][k]["jobs"]=bad["workflows"][k]["jobs"][:2]
            self.assertRaises(ValueError,validate,bad,CANDIDATE)
        bad=deepcopy(self.record)
        bad["handoff"]["html_url"]=bad["handoff"]["html_url"].replace("/20#","/19#")
        self.assertRaises(ValueError,validate,bad,CANDIDATE)
