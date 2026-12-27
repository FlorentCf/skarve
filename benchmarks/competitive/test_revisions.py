import unittest

from candidate import PRODUCTS
from revisions import CANDIDATE, PRELIMINARY, baseline, compare
from study import DATA, RELEASE, check_consistency, data_root, gather, local, validate_launch
from evidence import read_json


class Revisions(unittest.TestCase):
    def test_exact_product_and_source(self):
        initial = read_json(DATA/"measured/closed-0d5a4f5/host.json")
        validate_launch("primary",initial,PRELIMINARY)
        self.assertRaises(ValueError,validate_launch,"primary",initial)
        self.assertRaises(ValueError,validate_launch,"primary",dict(initial,commit=CANDIDATE))
        wrong=dict(initial,library_sha256=PRODUCTS[CANDIDATE]["local_artifacts"]["libraster_engine.so"])
        self.assertRaises(ValueError,validate_launch,"primary",wrong,PRELIMINARY)
        self.assertEqual(data_root("primary",CANDIDATE),RELEASE)
        self.assertEqual(data_root("primary",PRELIMINARY),DATA)
        self.assertEqual(data_root("center",CANDIDATE),DATA)
        self.assertRaises(ValueError,check_consistency,[dict(name="early",commit=PRELIMINARY)])
        self.assertRaises(ValueError,gather,candidate=PRELIMINARY)
        self.assertRaises(ValueError,local,"primary",DATA/"measured/closed-0d5a4f5",DATA/"build")

    def test_no_pairing_across_families(self):
        early = baseline()
        late = [dict(p,series=p["series"].replace(PRELIMINARY[:7],CANDIDATE[:7])) for p in early]
        late[0]["verdict"]="win" if early[0]["verdict"]=="loss" else "loss"
        diff = list(compare(early,list(reversed(late))))
        self.assertEqual(len(diff),306)
        self.assertEqual(sum(r["decision_changed"] for r in diff),1)
        self.assertEqual(sum(r["opposite_decision"] for r in diff),1)
        skipped=[r for r in diff if r["release_verdict"]=="excluded"]
        self.assertTrue(skipped)
        self.assertTrue(all(r["release_ratio"] is None and r["release_simultaneous"] is None for r in skipped))
        for rows in (late[:-1],early,late+[late[0]],[*late[:-1],dict(late[-1],cpus=8)]):
            self.assertRaises(ValueError,list,compare(early,rows))

    def test_no_independent_label_on_earlier_build(self):
        row=read_json(DATA/"measured/center/host.json")
        validate_launch("center",row)
        self.assertRaises(ValueError,validate_launch,"center",dict(row,commit=PRELIMINARY))
