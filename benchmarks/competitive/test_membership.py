from copy import deepcopy
import math
import unittest

from membership import compare


def table(rows):
    return {str(i):[dict(count=c,sum=v)] for i,(c,v) in enumerate(rows)}


class MembershipTest(unittest.TestCase):
    def test_aggregate_cancellation_and_empty_support(self):
        ref=table([(1,4),(1,3),(0,0),(0,0)])
        trial=table([(1,5),(0,0),(1,2),(0,0)])
        record=compare(ref,trial)
        self.assertEqual(record["reference_sum"],record["observed_sum"])
        self.assertEqual((record["empty"],record["lost"],record["gained"],record["union"]),(2,1,1,3))
        self.assertEqual(record["total_abs_difference"],6)
        self.assertEqual(record["normalized_abs"],6/7)
        self.assertEqual(record["scaled_median"],1)
        self.assertEqual(record["scaled_p95"],2)
        self.assertEqual(record["largest_absolute"]["zone"],"1")

    def test_invalid_support_and_order_are_rejected(self):
        ref=table([(1,3),(0,0)])
        for candidate in (dict(reversed(list(ref.items()))),{},table([(1,3),(0,1)]),
                          table([(1,3),(-1,0)]),table([(1,math.inf),(1,0)])):
            self.assertRaises(ValueError,compare,ref,candidate)
        zero=table([(1,0)])
        self.assertIsNone(compare(zero,deepcopy(zero))["normalized_abs"])
