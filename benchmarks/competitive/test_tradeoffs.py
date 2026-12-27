import unittest

from tradeoffs import advantage, external, faster, inspect_pair, signature


class Tradeoffs(unittest.TestCase):
    def setUp(self):
        self.pair = dict(series="a",case="three",cpus=1,target="skarve-skv",rival="peer",n=13,
                         stage="secondary",verdict="descriptive",boundary="warm-files",
                         ratio=1.1,pointwise=[.9,1.3])
        self.a = dict(case="three",cpus=1,engine="skarve-skv",semantics="Planar fractional",
                      status="ok",eligible=True,ms=10.,boundary="warm-files",raster="r",index=True)
        self.b = dict(self.a,engine="peer",ms=11.,index=False)
        self.prices = {("three",1,"skarve-skv"):(100.,77,"local")}

    def row(self):
        return inspect_pair(self.pair,self.a,self.b,self.prices,set())

    def test_session_totals_never_multiply_an_included_build(self):
        self.pair.update(boundary="reuse")
        self.a.update(boundary="reuse",build_ms=6,built_bytes=18)
        self.b.update(boundary="reuse")
        r=self.row()
        self.assertEqual(r["target_build_ms"],6)
        self.assertEqual(r["target_extra_bytes"],18)
        self.assertFalse(r["priced"])
        self.assertIsNone(r["rival_cheaper_at_one"])
        self.assertIsNone(r["rival_cheaper_from"])

    def test_strict_window_and_exact_equality(self):
        r = self.row()
        self.assertFalse(faster(r))
        self.assertTrue(advantage(r))
        self.assertEqual((r["rival_cheaper_from"],r["rival_cheaper_through"]),(1,99))
        self.assertTrue(r["rival_cheaper_at_one"])
        self.assertFalse(r["rival_cheaper_at_100"])
        self.b.update(ms=9.,index=True)
        self.prices["three",1,"peer"] = (200.,77,"local")
        r = self.row()
        self.assertTrue(faster(r))
        self.assertEqual((r["rival_cheaper_from"],r["rival_cheaper_through"]),(101,None))
        self.assertFalse(r["rival_cheaper_at_100"])
        self.assertTrue(r["rival_cheaper_at_1000"])

    def test_avoid_free_preprocessing_and_wrapper_only_rss(self):
        self.prices.clear()
        self.a.update(rss_mib=40.)
        self.b.update(rss_mib=20.,server_rss_mib=50.)
        r = self.row()
        self.assertFalse(r["priced"])
        self.assertIsNone(r["rival_cheaper_at_one"])
        self.assertFalse(advantage(r))
        del self.b["server_rss_mib"]
        self.assertEqual(self.row()["smaller_counters"],["rss_mib"])

    def test_look_at_both_direction_measures(self):
        self.b.update(ms=9.)
        self.assertTrue(faster(self.row()))
        self.b.update(ms=11.)
        self.pair.update(ratio=.8,pointwise=[.7,.9])
        self.assertTrue(faster(self.row()))
        self.assertFalse(self.row()["supported_loss"])
        self.pair.update(stage="confirmation",verdict="loss")
        self.assertFalse(self.row()["supported_loss"])
        used = inspect_pair(self.pair,self.a,self.b,self.prices,{signature(self.pair)})
        self.assertTrue(used["supported_loss"])

    def test_missing_slots_and_incomparable_calculations(self):
        data = dict(decisions=[],series=[dict(name="a",study="s",cells=[self.a,self.b],pairs=[],costs=[])])
        self.assertRaises(ValueError,list,external(data))
        self.b.update(semantics="Pixel center")
        self.assertRaises(ValueError,self.row)
        self.pair.update(n=0,verdict="excluded")
        self.a.update(eligible=False)
        self.assertFalse(advantage(self.row()))
        self.b.update(semantics="Planar fractional")
        self.assertTrue(self.row()["rival_only_valid"])
        self.assertFalse(faster(self.row()))
