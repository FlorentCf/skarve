"""A single paid plan may serve several request shapes on the same raster."""
from copy import deepcopy
import unittest

from workload_mix import evaluate, examples, nanos, workloads


def fixture():
    # A costs 100 and 100. B costs 80 and 60 after a build of 60.
    # C has a faster second call and a missing first one.
    cells, costs = [], []
    for case, times in (("three",[100,80,None]), ("retail",[100,60,10])):
        for engine, ms in zip("ABC",times):
            fields = dict(series="test", case=case, cpus=4, raster="pop.tif", boundary="warm-files")
            cells.append(dict(fields, engine=engine, ms=ms, eligible=bool(ms), index=engine=="B",
                              semantics="Planar fractional", status="ok" if ms else "unsupported"))
            if engine=="B":
                costs.append(dict(fields, target=engine, build_ms=60, indexed_ms=ms, bytes=123))
    return dict(series=[dict(name="test",study="primary",cells=cells,costs=costs)])


class MixTest(unittest.TestCase):
    def test_strict_crossing_excludes_the_exact_tie(self):
        one, two, three = examples(fixture())
        self.assertEqual(one["total_ns"],two["total_ns"])
        self.assertEqual(two["total_ns"],200000000)
        self.assertIsNone(one["first_mix"])
        self.assertEqual(two["first_mix"],2)
        self.assertFalse(three["available"])
        self.assertIsNone(three["total_ns"])

    def test_omitting_a_case_can_change_available_readers(self):
        group, = workloads(fixture())
        one,two,three = evaluate(group,[0,3])
        self.assertTrue(three["available"])
        self.assertEqual(three["first_mix"],1)
        self.assertIsNone(three["last_mix"])
        self.assertEqual(two["total_ns"],240000000)
        self.assertEqual(two["bytes"],123)
        self.assertIsNone(one["first_mix"])

    def test_shared_preparation_and_completeness(self):
        def invalid(data):
            with self.assertRaises(ValueError):
                list(workloads(data))

        base=fixture()
        for diff in (dict(build_ms=63),dict(indexed_ms=22),dict(bytes=333)):
            bad=deepcopy(base)
            bad["series"][0]["costs"][1].update(diff)
            invalid(bad)
        for diff in (dict(boundary="cold"),dict(semantics="Center"),dict(series="another")):
            bad=deepcopy(base)
            bad["series"][0]["cells"][0].update(diff)
            invalid(bad)
        missing=deepcopy(base)
        missing["series"][0]["cells"].pop()
        invalid(missing)
        base["series"][0]["costs"].pop()
        prices=list(examples(base))
        self.assertFalse(prices[1]["available"])
        self.assertIn("Missing preparation",prices[1]["reasons"][0])

    def test_no_geometry_specific_reuse_or_cross_host_pooling(self):
        data=fixture()
        data["series"][0]["study"]="fixed"
        self.assertEqual(list(workloads(data)),[])
        data=fixture()
        other=deepcopy(data["series"][0])
        other["name"]="sample"
        for c in other["cells"]:
            c["series"]="sample"
        data["series"].append(other)
        self.assertEqual([g["series"] for g in workloads(data)],["test","sample"])

    def test_only_integer_calls_and_finite_positive_clocks(self):
        group, = workloads(fixture())
        for counts in ([0,0], [1], [True,1], [1.01,1], [-1,0], [0,1_000_001]):
            with self.assertRaises(ValueError):
                list(evaluate(group,counts))
        for bad in (0,-1,None,False,float("inf"),1e18):
            self.assertRaises(ValueError,nanos,bad)
        self.assertEqual(nanos(1.0000005),1000001)

    def test_large_totals_keep_the_strict_integer_decision(self):
        group, = workloads(fixture())
        for i,r in enumerate(group["readers"]):
            r.update(query_ns=[2**40,2**40+i],build_ns=1 if i==0 else 0)
        a,b,c=evaluate(group,[1_000_000,1])
        self.assertGreater(a["total_ns"],2**53)
        self.assertEqual(a["total_ns"],b["total_ns"])
        self.assertEqual(c["total_ns"],a["total_ns"]+1)
        self.assertEqual(a["first_mix"],2)
