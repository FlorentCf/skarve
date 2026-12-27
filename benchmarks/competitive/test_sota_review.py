from copy import deepcopy
import random
import unittest

from sota_review import ENGINE_META, audit_order, line_for, stable_seed, table
import belgian_calls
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

    def test_round_records_and_clocks(self):
        source,digest = 124,"e"*64
        self.p.update(title="Control",os_cache="warm",emulated_rtt_ms=0)
        for r in self.init+self.rows:
            r.update(answer_sha256="b"*64)
        for warm in (1,0):
            self.p["warmups"] = warm
            data = audit_order([self.p],self.rows)
            init = audit_order([self.p],self.init if warm else [],True)
            block = table(self.p,data,init,self.checks,4)
            _,cells,_,_ = belgium.analyze_block(block,"demo-compute",stable_seed("demo",-5)%4,4,{},"compute")
            report = dict(name="demo-compute",cells=cells,digests={"raw_results.jsonl":digest})
            items = [dict(title="Paired trials · demo · 3 configurations",message=block)]
            items.extend(dict(title=t,message=m) for t,m in belgian_calls.pages(data,init,source,digest))
            job = dict(id=45,notices=items)
            rows = list(belgian_calls.match(job,report,source))
            self.assertEqual(len(rows),3*(13+warm))
            self.assertEqual(rows[0]["rep"],-warm)
            self.assertEqual(rows[-1]["rep"],12)
            self.assertEqual(rows[-1]["rss_mib"],14)
            self.assertEqual(rows[0]["process_ms"],10)
            self.assertEqual(rows[0]["answer_sha256"],"b"*64)
            for broken in (items[:-1],items+items[1:]):
                with self.assertRaises(ValueError):
                    list(belgian_calls.match(dict(job,notices=broken),report,source))
            items[1]["message"] = items[1]["message"].replace(" | checked | 2 | "," | checked | 3 | ")
            with self.assertRaisesRegex(ValueError,"summary differs"):
                list(belgian_calls.match(job,report,source))

    def test_unaccepted_rows_and_numeric_fields(self):
        group = [r for r in self.rows if r["engine"]=="terra-exact"]
        row = dict(group[0],ok=False,timeout=True,gate={"accepted":False},answer_sha256=None)
        self.assertEqual(belgian_calls.record(row)["status"],"timeout")
        for field,bad in (("answer_sha256","invalid"),("cpu_ms",-5),("rss_mib",float("inf"))):
            with self.assertRaises(ValueError):
                belgian_calls.valid(dict(belgian_calls.record(row),**{field:bad}))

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
