from collections import Counter
from pathlib import Path
import unittest
from unittest.mock import patch

import version_pairs as version


def experiments():
    for cpu in version.BUDGETS:
        for name in version.CASES:
            for i,pos,k in version.schedule(name,cpu):
                yield dict(case=name,cpus=cpu,rep=i,order=pos,version=k,status="ok",ok=True,
                           ms=2. if k=="original" else 1.,rss_mib=34,client_ms=4.,logical_read=12,
                           physical_read=0,cpu_ms=2,open_inputs_after=0,observed_cpus=list(range(cpu)),
                           check=dict(valid=True,max_scaled=1e-8,answer_sha256="b"*64,mismatches=0))


class VersionControl(unittest.TestCase):
    def test_worker_failure_is_redacted_and_retained(self):
        work=Path("/workspace/private/reproduction")
        args={k:version.settings(work,work/k) for k in version.METHODS}
        with patch.object(version,"check_case",return_value=None), \
                patch.object(version.Process,"read",side_effect=RuntimeError(f"Missing {work}/frozen/file")):
            rows=list(version.measure("three",4,args))
        self.assertEqual(len(rows),28)
        self.assertEqual(Counter(x["status"] for x in rows),{"failed":2,"unavailable":26})
        self.assertTrue(all(x["error"]=="Missing <frozen>/file" for x in rows))

    def test_schedule(self):
        rows=list(experiments())
        self.assertEqual(len(rows),336)
        checks=list(version.recount(rows,list(range(4))))
        self.assertEqual(len(checks),12)
        for group in checks:
            for key in ("ratio","original_first_ratio","replacement_first_ratio"):
                self.assertEqual(group[key],2)
            self.assertEqual(group["identical"],13)
            self.assertEqual(group["verdict"],"descriptive")
            self.assertTrue(0<group["original_first"]<13)

    def test_wrong_budget_or_order(self):
        rows=list(experiments())
        def review(items):
            return list(version.recount(items,list(range(4))))
        self.assertRaises(ValueError,review,rows[:-1])
        self.assertRaises(ValueError,review,rows[::-1])
        self.assertRaises(ValueError,review,rows+rows[:1])
        self.assertRaises(ValueError,review,[dict(rows[0],status="skipped"),*rows[1:]])
        rows[0].update(status="invalid",ok=False)
        self.assertEqual(Counter(c["verdict"] for c in review(rows)),{"descriptive":11,"excluded":1})
        rows[-1]["observed_cpus"]=[3]
        self.assertRaises(ValueError,review,rows)
