"""Check the numbers a reader can actually see in the standalone file."""
from collections import Counter
import json
import unittest

import build


def decode():
    html = build.HTML.read_text(encoding="utf-8")
    payload = html.split('<script id="data" type="application/json">')[1].split("</script>")[0]
    db = json.loads(payload)
    columns = db["categories"] + db["measures"]
    for version in db["versions"]:
        rows = []
        for packed in version["rows"]:
            row = dict(zip(columns, packed, strict=True))
            for col in db["categories"]:
                row[col] = db["codes"][row[col]]
            rows.append(row)
        version["rows"] = rows
    return db


def decisions(rows):
    return Counter(r["verdict"] for r in rows)


def slower(r):
    return r["ratio"] is not None and r["ratio"] < 20/21


class Dashboard(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = decode()
        cls.studies = cls.data["versions"]
        cls.full = cls.studies[-1]["rows"]

    def test_build_history(self):
        names = [s["sha"][:7] for s in self.studies]
        self.assertEqual(names, ["63efb72", "3071aa4", "d4207ab", "23155a0"])
        expected = [(171, 16, 61), (201, 26, 21), (244, 2, 2), (248, 0, 0)]
        slots = None
        for v, (won, lost, uncertain) in zip(self.studies, expected, strict=True):
            rows = [r for r in v["rows"] if r["scope"] == "registered" and r["kind"] == "external"]
            self.assertEqual(decisions(rows), Counter(win=won, loss=lost, inconclusive=uncertain, excluded=40))
            keys = {(r["case"], r["cpus"], r["target"], r["rival"]) for r in rows if r["ratio"]}
            self.assertEqual(len(keys), 248)
            if slots is None:
                slots = keys
            self.assertEqual(keys, slots)
            self.assertEqual({r["cpus"] for r in rows}, {1, 4})
            self.assertEqual({r["case"] for r in rows}, set(self.data["labels"]))
            for r in rows:
                if r["verdict"] == "excluded":
                    self.assertIsNone(r["ratio"])
                else:
                    self.assertGreater(min(r["target_ms"], r["rival_ms"]), 0)
                    self.assertEqual(r["n"], 31 if r["stage"] == "confirmation" else 21)

    def test_two_families(self):
        specialists = [[r for r in v["rows"] if r["scope"] == "specialist"] for v in self.studies]
        self.assertEqual([len(s) for s in specialists], [0, 0, 54, 54])
        self.assertEqual(decisions(specialists[2]), Counter(win=53, loss=1))
        rows = [r for r in self.full if r["scope"] in ("registered","specialist")
                and r["kind"] == "external" and r["verdict"] != "excluded"]
        self.assertEqual(decisions(rows), Counter(win=302))
        self.assertTrue(all(r["low"] > 1.05 for r in rows))
        self.assertEqual(Counter((r["panel"], r["target"]) for r in rows), {
            ("registered", "skarve"):124, ("registered", "skarve-skv"):124,
            ("fixed", "plan"):42, ("arrivals", "plan"):12})
        self.assertTrue(all(r["horizon"] == 4 and r["clock"] == "total" for r in specialists[-1]))

    def test_other_questions(self):
        paid = [r for r in self.full if r["scope"] == "conversion" and r["kind"] == "external" and r["n"]]
        self.assertEqual((len(paid), sum(map(slower, paid))), (124,89))
        self.assertEqual(sum(r["pointwise_direction"] == "inconclusive" and slower(r) for r in paid), 3)
        reuse = [r for r in self.full if r["scope"] == "pointwise" and r["panel"] == "fixed"
                 and r["target"] == "plan" and r["kind"] == "external" and r["clock"] == "reuse"]
        self.assertEqual((len(reuse), sum(map(slower, reuse))), (98,7))
        internal = [r for r in self.full if r["scope"] == "registered" and r["kind"] == "internal"]
        self.assertEqual(decisions(internal), Counter(win=12, loss=1, equivalent=1, inconclusive=4))
        loss, = (r for r in internal if r["verdict"] == "loss")
        self.assertEqual((loss["case"], loss["cpus"], loss["rival"]), ("boxes", 1, "skarve"))
        self.assertLess(loss["high"], 20/21)
        for group, interval in ((reuse, (1.241862,1.132807)), (self.full, (24.256695,105.202294))):
            example, = (r for r in group if r["case"] == "admin" and r["cpus"] == 1
                        and r["rival"] == "terrio-reducer" and r["target"] == "plan"
                        and (group is reuse or r["scope"] == "specialist"))
            self.assertEqual((round(example["target_ms"],6), round(example["rival_ms"],6)), interval)
            self.assertEqual(example["run"], 52498960632)

    def test_loss_archives(self):
        def identity(r):
            return (*(r.get(k) or "" for k in ("panel","scope","kind","clock","case","selection","target","rival")),
                    int(r["cpus"]), int(r["horizon"]), int(r["run"]), float(r["ratio"]))

        for v, n in zip(self.studies[-2:], (7392, 2089), strict=True):
            rows = [r for r in v["rows"] if slower(r)]
            self.assertEqual(len(rows), n)
            self.assertEqual(Counter(map(identity, rows)),
                             Counter(map(identity, build.table(v["folder"], "losses"))))

    def test_retest(self):
        new = self.data["retest"]
        old = self.data["subset"]
        self.assertEqual(new["sha"],"8a91b079d5c5652b2430c2292e8ede65ce8dfb0c")
        self.assertEqual(new["parent"],self.data["final"]["sha"])
        self.assertEqual(new["folder"],old["folder"]+"/retest")
        self.assertEqual((new["studies"],new["fields"],new["jobs"]),(33,309504,17))
        self.assertTrue(all(r["excludes_over_5"] and r["identical"]==62 for r in new["admin"].values()))
        self.assertEqual(new["local"]["current"]["late_cache"],0)
        self.assertEqual((new["spans"]["fields"],new["spans"]["cross_reads"]),(55296,48))
        self.assertEqual((new["remote"]["edge"],new["fixedRemote"]["edge"]),(256,128))
        self.assertFalse(any(new[k]["errors"] for k in ("remote","fixedRemote","local","surface","spans")))
        self.assertEqual((new["status"],new["review"]["status"]),("HOLD","open"))
        self.assertIn(new["review"]["issue"],new["issues"])
        self.check_workers(new,old)

    def test_first_pass_holds(self):
        for v in (self.data["retest"], self.data["release"]):
            checks = [r for r in v["layout"] if r.get("readers")]
            self.assertEqual(len(checks),v["stability"]["original"])
            for r in checks:
                self.assertTrue(r["first_blocks"])
                self.assertEqual(r["result"],"loss")
                self.assertEqual([len(r["readers"][w]) for w in ("first","a","b","fresh")],[61,61,61,21])
                self.assertEqual(sum(p["change_pct"]>5 for p in r["readers"]["fresh"]),r["launches_over_5"])
        old, = [r for r in self.data["retest"]["layout"] if r.get("readers")]
        self.assertEqual([sum(p["change_pct"]>5 for p in old["readers"][w])
                          for w in ("first","a","b","fresh")],[48,1,0,0])

    def test_cursor(self):
        new = self.data["release"]
        old = self.data["retest"]
        self.assertEqual(new["sha"],"755a6a7d59b70385e6618553d69f1fdd4265665d")
        self.assertEqual(new["parent"],self.data["final"]["sha"])
        self.assertEqual(new["folder"],old["folder"]+"/cursor")
        self.assertEqual((new["studies"],new["fields"],new["jobs"]),(33,309504,17))
        self.assertEqual(new["local"]["current"]["late_cache"],0)
        self.assertEqual((new["spans"]["fields"],new["spans"]["cross_reads"]),(55296,48))
        self.assertEqual((new["remote"]["edge"],new["fixedRemote"]["edge"]),(256,128))
        self.assertFalse(any(new[k]["errors"] for k in ("remote","fixedRemote","local","surface","spans")))
        self.assertEqual(new["review"]["status"],"resolved")
        self.assertEqual((new["review"]["advances_removed"],new["review"]["spans"]),(6,14352))
        self.assertEqual(new["status"],"HOLD" if new["issues"] else "GO")
        self.assertTrue(all(v["identical"]==62 for v in new["admin"].values()))
        if new["status"]=="GO":
            self.assertTrue(all(v["excludes_over_5"] for v in new["admin"].values()))
            self.assertEqual(new["stability"]["original"],0)
            self.assertEqual(new["lossesSummary"]["blocking_comparisons"],0)
            self.assertEqual((new["gate"]["cleared"],new["targets"]["cleared"]),(4,8))
        self.assertEqual(len([v for v in new["layout"] if v.get("repeat_result")=="loss" and
                               v["reference"] not in ("rc-skv","rc-direct","auto",v["target"])]),
                         new["lossesSummary"]["alternative"])
        self.check_workers(new,old)

    def check_workers(self,new,old):
        def keys(rows):
            return {(r["case"],r["shape"],int(r["cpus"]),r["reference"]) for r in rows}
        self.assertEqual(len(keys(new["layout"])),432)
        forced = keys(r for r in new["layout"] if r["reference"].startswith("rc-"))
        self.assertEqual(len(forced),144)
        required = forced | keys(r for r in new["layout"] if slower(r))
        previous = keys(r for r in old["layout"] if "repeat" in r)
        repeats = [r for r in new["layout"] if "repeat" in r]
        self.assertEqual(keys(repeats),required | previous)
        self.assertEqual(len([r for r in repeats if "extra_a_run" in r]),48)
        for ref,group in [("rc-direct","screen"),("rc-skv","grid")]:
            extra = [r for r in repeats if r["reference"]==ref and "extra_a_run" in r]
            self.assertEqual(len(extra),24)
            paired = [r for r in extra if r["extra_a_result"]==r["extra_b_result"]=="loss"]
            self.assertEqual(len(paired),new[group]["both"])
        reported = keys(r for r in build.table(new["folder"],"ledger") if r["regression"]=="True")
        self.assertEqual(reported,keys(r for r in repeats if r["reference"].startswith("rc-") and (
                         r["repeat_result"]=="loss" or r.get("extra_a_result")==r.get("extra_b_result")=="loss")))
        self.assertEqual(len(reported),new["lossesSummary"]["regressions"])
        self.assertEqual(keys(new["targets"]["rows"]),keys(r for r in build.table(self.data["subset"]["folder"],"ledger")
                                                         if r["regression"]=="True"))
        for data,count,rank in [(new["gate"],6,22),(new["targets"],8,21)]:
            self.assertEqual((len(data["rows"]),data["n"],data["rank"]),(count,63,rank))
            for r in data["rows"]:
                self.assertEqual(len(set(w["run"] for w in r["workers"])),3)
                vals = sorted(s["ratio"] for s in r["samples"])
                self.assertEqual(len(vals),63)
                self.assertEqual([vals[rank-1],vals[31],vals[-rank]],[r["lower"],r["ratio"],r["upper"]])
                self.assertEqual(sum(v<20/21 for v in vals),r["over"])
                self.assertEqual(r["cleared"],r["lower"]>20/21 and all(w["ratio"]>20/21 for w in r["workers"]))
                self.assertEqual({q["first"] for q in r["samples"]},{r["method"],r["reference"]})

    def test_brussels_recheck(self):
        new = self.data["subset"]
        prior = self.data["previous"]
        self.assertEqual(new["sha"][:7],"516d5cc")
        self.assertEqual(new["parent"],prior["parent"])
        self.assertEqual(new["folder"],prior["folder"]+"/subset")
        self.assertEqual((new["jobs"],new["pairs"],new["fields"]),(17,61,309504))
        self.assertEqual(len(new["layout"]),432)
        for r in new["layout"]:
            if r["case"].startswith("brussels_") and r["shape"]=="spread":
                self.assertEqual(r["bands"],[20,1,14,7])
        self.assertIsNone(new["first"])
        self.assertFalse(new["remote"]["errors"] or new["local"]["errors"] or new["surface"]["errors"])
        self.assertEqual(new["local"]["numeric"]["slots_per_version"],236640)
        self.assertEqual(new["local"]["current"]["mutations"],98)
        self.assertEqual(new["local"]["current"]["late_cache"],4)
        self.assertEqual(new["surface"]["cross_reads"],91)
        self.assertEqual(new["overlap"],9)
        self.assertEqual({r["open_requests"] for r in new["remote"]["cold"] if r["mode"]!="plain"},{0})
        self.assertEqual(new["status"],"HOLD" if new["issues"] else "GO")
        self.assertTrue(all(r["identical"]==62 for r in new["admin"].values()))
        def keys(rows):
            return {(r["case"],r["shape"],int(r["cpus"]),r["reference"]) for r in rows}
        repeats = [r for r in new["layout"] if "repeat" in r]
        old = keys(r for r in prior["layout"] if "repeat" in r)
        required = keys(r for r in new["layout"] if slower(r) or r["reference"]=="rc-skv")
        self.assertEqual(keys(repeats),required | old)
        self.assertEqual(len(keys(repeats)),len(repeats))
        self.assertEqual(len(repeats),101)
        other = [r for r in new["layout"] if "extra_a_run" in r]
        self.assertEqual(len(other),24)
        self.assertEqual({r["reference"] for r in other},{"rc-direct"})
        self.assertEqual({r["case"] for r in other},{"byte","smooth","noise"})
        losses = []
        for worker in ("a","b"):
            index = "extra_"+worker+"_"
            losses.append(keys(r for r in other if r[index+"result"]=="loss"))
            for r in other:
                self.assertEqual(r[index+"upper"]<20/21,r[index+"result"]=="loss")
                self.assertAlmostEqual(r[index+"change_pct"],float(next(
                    row["change_pct"] for row in build.table(new["folder"],"direct-repeats")
                    if (row["case"],row["shape"],int(row["cpus"]),int(row["run"]))==
                       (r["case"],r["shape"],r["cpus"],r[index+"run"]))))
        self.assertEqual(len(losses[0]&losses[1]),new["screen"]["both"])
        self.assertEqual(len(losses[0]^losses[1]),new["screen"]["one"])
        self.assertEqual(sum(r["reference"]=="rc-skv" for r in repeats),72)
        for r in repeats:
            self.assertEqual(r["repeat_result"]=="loss",r["repeat_high"]<20/21)
            self.assertEqual(r["repeat_result"]=="win",r["repeat_low"]>1.05)
        previous = keys(r for r in prior["layout"]
                        if r["reference"]=="rc-skv" and r.get("repeat_result")=="loss")
        gate = new["gate"]
        self.assertEqual(keys(r for r in gate["rows"] if r["primary"]),previous)
        self.assertEqual((len(previous),gate["n"],gate["rank"]),(4,63,22))
        for r in gate["rows"]:
            self.assertEqual(len({w["run"] for w in r["workers"]}),3)
            values = sorted(s["ratio"] for s in r["samples"])
            self.assertEqual(len(values),63)
            self.assertEqual([values[i] for i in [21,31,41]],[r["lower"],r["ratio"],r["upper"]])
            self.assertEqual(sum(v<20/21 for v in values),r["over"])
            self.assertEqual(r["over"],sum(w["over"] for w in r["workers"]))
            self.assertEqual(r["cleared"],r["lower"]>20/21 and all(
                             w["ratio"]>20/21 for w in r["workers"]))
        self.assertEqual((new["status"],gate["cleared"],new["studies"]),("HOLD",3,31))
        self.assertEqual([(r["shape"],r["cpus"],r["over"]) for r in gate["rows"] if not r["cleared"]],
                         [("last",1,25)])
        observed = keys(r for r in new["layout"] if r["reference"].startswith("rc-") and (
                        r.get("repeat_result")=="loss" or r.get("extra_a_result")==r.get("extra_b_result")=="loss"))
        published = keys(r for r in build.table(new["folder"],"ledger") if r["regression"]=="True")
        self.assertEqual(observed,published)
        self.assertEqual(Counter(k[-1] for k in observed),Counter({"rc-skv":2,"rc-direct":6}))
        self.assertEqual(sum(r.get("extra_c_run") is not None for r in new["layout"]),36)
        self.assertEqual(sum(r.get("extra_d_run") is not None for r in new["layout"]),36)
        self.assertTrue(all(r["excludes_over_5"] for r in new["admin"].values()))

    def test_release(self):
        new = self.data["previous"]
        self.assertEqual(new["sha"][:7], "6f90496")
        self.assertEqual(new["parent"], self.data["final"]["sha"])
        self.assertEqual((new["jobs"],new["pairs"],new["fields"]),(17,61,309504))
        self.assertEqual(len(new["layout"]), 432)
        repeats=[r for r in new["layout"] if "repeat" in r]
        self.assertEqual(len(repeats),25)
        self.assertEqual(sum(r["reference"]=="rc-skv" for r in repeats),6)
        for r in repeats:
            self.assertTrue(0<r["repeat_ms"] and 0<r["repeat_reference_ms"])
            self.assertTrue(0<=r["launches_over_5"]<=21)
            self.assertEqual(r["repeat_result"]=="loss",r["repeat_high"]<20/21)
        self.assertEqual(sum(r["target"]==r["reference"] for r in new["layout"]), 72)
        self.assertTrue(all(("repeat" in r)==slower(r) for r in new["layout"]))
        self.assertEqual({k:r["identical"] for k,r in
                          new["admin"].items()}, dict(direct=62,auto=62,plan=62))
        self.assertTrue(all(r["excludes_over_5"] for r in new["admin"].values()))
        self.assertEqual(new["remote"]["errors"], [])
        self.assertEqual(new["surface"]["errors"], [])
        self.assertEqual(new["overlap"],9)
        self.assertEqual(new["surface"]["cross_reads"],91)
        self.assertEqual({r["open_requests"] for r in new["remote"]["cold"] if r["mode"]!="plain"},{0})

    def test_spot_check_is_separate(self):
        current = self.data["final"]
        self.assertEqual(current["sha"][:7], "c49fa75")
        self.assertEqual(current["parent"], self.studies[-1]["sha"])
        self.assertNotIn(current["sha"], [s["sha"] for s in self.studies])
        self.assertEqual((current["status"], current["jobs"], current["pairs"]), ("GO",17,61))
        self.assertEqual((current["steps"], current["fixed"], current["ids"]), (9504,528,6))
        self.assertEqual(set(current["admin"]), {"direct","auto","plan"})
        self.assertTrue(all(0 < r["change_lower"] < r["change_upper"] < 5
                            for r in current["admin"].values()))


if __name__ == "__main__":
    unittest.main()
