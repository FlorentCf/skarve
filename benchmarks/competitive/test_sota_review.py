from copy import deepcopy
import random
import unittest

from sota_review import ENGINE_META, audit_order, line_for, stable_seed
import belgium


class Review(unittest.TestCase):
    def setUp(self):
        names = ["skarve-native","exactextract-feature","terra-exact"]
        self.p = dict(bench_id="demo",engines=[(k,"in") for k in names],reps=13,warmups=1,
                      dataset_id="worldpop_bel_100m",stat_profile="sum_only",mode="single",
                      transport="local",band_count=1,zone_count=1)
        self.rows = []
        self.init = []
        for i in range(-1,13):
            order = list(names)
            random.Random(stable_seed("demo",i)).shuffle(order)
            for index,name in enumerate(order):
                dest = self.rows if i>=0 else self.init
                dest.append(dict(self.p,engine=name,order=index,rep=i,planned_reps=13,ok=True,
                                 compute_wall_ms=1,process_wall_ms=10,peak_rss_mib=2+i,cpu_ms=2,answer_sha256="hash",
                                 accuracy_class=ENGINE_META[name]["accuracy_class"],
                                 gate={"accepted":True,"max_abs":{"sum":.001}}))
        self.checks = {"real_checks":{"worldpop_100m_medium15km":{n:{"passed":True,"ok":True} for n in names}},
                       "synthetic_oracle":{"engines":{n:{"passed":True,"ok":True} for n in names}}}

    def test_exact_roster(self):
        measurements = audit_order([self.p],self.rows)
        init = audit_order([self.p],self.init,True)
        for k in ("skarve-native","exactextract-feature","terra-exact"):
            q = ("demo",k)
            row = line_for(k,measurements[q],self.checks,init[q],4)
            self.assertEqual(len(row.split(" | ")),12)
            self.assertIn("ellipsoidal" if k=="terra-exact" else " | ok | 14 | ",row)
            init[q][0]["gate"]["accepted"]=False
            self.assertIn("warm-up failed",line_for(k,measurements[q],self.checks,init[q],4))
            init[q][0]["gate"].update(reason="mismatch",sample=[{"sum":17}])
            self.assertIn("mismatch {'sum': 17}",line_for(k,measurements[q],self.checks,init[q],4))
            init[q][0]["error"]="Timed out after 300s"
            self.assertIn("Timed out after 300s",line_for(k,measurements[q],self.checks,init[q],4))

    def test_unreliable_trial(self):
        for altered in [self.rows[:-1],self.rows+self.rows[:1]]:
            self.assertRaises(ValueError,audit_order,[self.p],altered)
        for col,val in [("rep",99),("order",99),("band_count",22),("planned_reps",0)]:
            altered = deepcopy(self.rows)
            altered[0][col]=val
            self.assertRaises(ValueError,audit_order,[self.p],altered)
        self.assertRaises(ValueError,audit_order,[self.p],[],True)

    def test_require_every_clock_value(self):
        group = [r for r in self.rows if r["engine"]=="skarve-native"]
        row = line_for("skarve-native",group,self.checks,[],4)
        case = dict(profile="sum_only",zones=1)
        header, times = belgium.summarize(row,case,"unit",4,"compute")
        self.assertEqual(len(times),13)
        self.assertEqual((header["ms"],header["client_ms"]),(1,10))
        with self.assertRaisesRegex(ValueError,"truncated"):
            belgium.summarize(row.rsplit(" ",1)[0],case,"unit",4,"compute")
        with self.assertRaisesRegex(ValueError,"incomplete"):
            belgium.summarize(row.rsplit(" ",1)[0]+" -",case,"unit",4,"compute")


if __name__=="__main__":
    unittest.main()
