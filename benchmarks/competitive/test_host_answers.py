"""Output reproducibility is a separate question from validity."""
import unittest
from unittest.mock import patch

from stability import host_checks


class HostChecks(unittest.TestCase):
    def setUp(self):
        plan = dict(cpu_budgets=[1,4], targets=["a"], comparators=["b"],
                    repetitions=21, workloads=["one"])
        self.samples, self.calls = [], {}
        for tag, name in (("primary","a"), ("temporal","b"), ("full","c"), ("full","d")):
            n = 21 if tag == "primary" else 13
            sample = dict(study=tag, name=name, source=name, cells=[], commit="same")
            if tag == "full":
                sample["environment"] = {}
            self.samples.append(sample)
            trials = self.calls[name] = []
            for method in ["a","b"]:
                for budget in [1,4]:
                    active = method == "a"
                    sample["cells"].append(dict(case="one", engine=method, cpus=budget, planned=n,
                                                eligible=active, status="ok" if active else "excluded"))
                    for i in range(n+1):
                        digest = ("b" if i == 0 else "a")*64 if active else None
                        trials.append(dict(series=name, case="one", workload="one", engine=method,
                                           cpus=budget, rep=i, status="ok" if active else "failed",
                                           check=dict(answer_sha256=digest), answer_sha256=digest))
        self.data = dict(candidate="same", series=self.samples)
        self.enterContext(patch("stability.PLAN", plan))
        self.enterContext(patch("stability.rows", lambda path:self.calls[path.parent.name]))
        self.enterContext(patch("public_calls.export_rows", lambda d:
                                (r for s in d["series"] for r in self.calls[s["name"]])))

    def test_denominator_includes_failures_and_ignores_warmups(self):
        good, bad = host_checks(self.data)
        self.assertEqual((good["slots"],good["successful"],good["identical"]),(120,120,True))
        self.assertEqual((good["distinct"],good["common_sha256"]),(1,"a"*64))
        self.assertEqual((bad["slots"],bad["successful"],bad["identical"]),(120,0,None))
        self.assertEqual(bad["statuses"],dict(failed=120))
        self.assertEqual(bad["settings"],dict(excluded=8))
        self.assertEqual(host_checks(dict(series=self.samples[1:])),[])

    def test_one_different_answer_in_either_source(self):
        for name in "abcd":
            with self.subTest(sample=name):
                row = self.calls[name][2]
                row["answer_sha256"] = row["check"]["answer_sha256"] = "c"*64
                good = host_checks(self.data)[0]
                self.assertEqual(good["digests"],{"a"*64:119, "c"*64:1})
                self.assertFalse(good["identical"])
                self.assertIsNone(good["common_sha256"])
                row["answer_sha256"] = row["check"]["answer_sha256"] = "a"*64

    def test_ineligible_valid_calls_have_no_identity_claim(self):
        self.samples[3]["cells"][1].update(eligible=False, status="different definition")
        row = host_checks(self.data)[0]
        self.assertEqual((row["eligible"],row["successful"],row["identical"]),(False,120,None))

    def test_missing_and_duplicate(self):
        r = self.calls["d"].pop(1)
        self.assertRaises(ValueError, host_checks, self.data)
        self.calls["d"].append(self.calls["d"][1])
        self.assertRaises(ValueError, host_checks, self.data)
        self.calls["d"][-1] = dict(r,answer_sha256=None)
        self.assertRaises(ValueError, host_checks, self.data)

    def test_unmatched_hosts(self):
        self.samples[1]["commit"] = "other"
        self.assertRaises(ValueError, host_checks, self.data)
        self.samples[1]["commit"] = "same"
        self.samples[3]["cells"][0]["engine"] = "d"
        self.assertRaises(ValueError, host_checks, self.data)
