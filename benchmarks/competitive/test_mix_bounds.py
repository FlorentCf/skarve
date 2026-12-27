from fractions import Fraction as F
from itertools import product
from statistics import median
import unittest

from mix_bounds import MAP, COG, SKV, bound, omission_prices, summarize


def example():
    cases = ["one_three","one_thirty","one_stores"]
    group = dict(cases=cases,series="test",cpus=4,raster="one",readers=[])
    costs = {MAP:[5,30,1,1],COG:[3,1,30,1],SKV:[10,5,5,5]}
    costs.update({str(k):[0,40,40,40] for k in range(15)})
    samples,calls = {},{}
    for k,(b,*q) in costs.items():
        group["readers"].append(dict(engine=k,build_ns=b,query_ns=q,bytes=100,errors=[None]*3))
        samples[k]=(b,b,b)
        for i,name in enumerate(cases):
            for t in range(1,14):
                calls[name,k,t]=q[i]
    return group,samples,calls


class MixBounds(unittest.TestCase):
    def test_exact_intersection_on_conflicting_inputs(self):
        result = bound([10,10,10],[4,2,14],[1,14,2])
        self.assertEqual(result,(F(4,5),F(1,2)))
        self.assertEqual(bound([10,10],[1,1],[9,9]),(F(1,10),1))
        self.assertEqual(bound([3,5],[2,4],[2,4]),(F(4,5),0))

    def test_total_cannot_exceed_component_bound(self):
        target,left,right = [10,9,13,7],[20,5,1,1],[2,8,16,5]
        multiple,w = bound(target,left,right)
        self.assertTrue(0<w<1)
        for counts in product(range(7),repeat=3):
            def price(line):
                return line[0]+sum(n*q for n,q in zip(counts,line[1:]))
            self.assertLessEqual(min(price(left),price(right)),multiple*price(target))

    def test_blindly_pricing_each_type_misses_a_mixed_lead(self):
        result = summarize(*example())
        self.assertFalse(any(result["target_windows_favored_builds"].values()))
        self.assertIsNotNone(result["example_first"])
        self.assertGreater(result["ceiling_ratio"],1)
        self.assertEqual(result["sensitivity_ratio"],result["ceiling_ratio"])

    def test_preserve_half_nanosecond_steps_without_rounding(self):
        raw = list(range(13,0,-1))
        prices = list(omission_prices(raw))
        self.assertEqual(prices[0],14)
        self.assertEqual(prices[1:],[2*median(raw[:i]+raw[i+1:]) for i in range(13)])
        self.assertIn(13,prices)
        self.assertIn(15,prices)

    def test_no_missing_or_changed_prices(self):
        for args in (([],[1],[1]),([0],[1],[2]),([2],[-1],[1]),([1],[1,2],[1])):
            with self.assertRaises(ValueError):
                bound(*args)
        group,samples,calls = example()
        samples[MAP]=(50,50,50)
        with self.assertRaisesRegex(ValueError,"build prices"):
            summarize(group,samples,calls)
        group,samples,calls = example()
        for i in range(1,14):
            calls["one_three",SKV,i]+=1
        with self.assertRaisesRegex(ValueError,"trial clocks"):
            summarize(group,samples,calls)
