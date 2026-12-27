from copy import deepcopy
import json
import unittest

from layout_review import builds, parse, SOURCE
from layouts import BUDGETS, ENGINES, LAYOUTS, TITLE, WORKLOADS, schedule
from population import ROOT, checked_manifest, digest, encode
from run import sha


class Layouts(unittest.TestCase):
    def test_complete_public_roster(self):
        from layout_review import load
        from reproduce import PRELIMINARY
        a,b = load(ROOT/"data/actions/52026462211.json",PRELIMINARY)
        self.assertNotEqual(a["name"],b["name"])
        for r in (a,b):
            self.assertEqual(len(r["cells"]),78)
            self.assertEqual(len(r["costs"]),108)
            self.assertEqual(len(r["pairs"]),450)
            self.assertTrue(all(c["eligible"] and c["completed"]==13 for c in r["cells"]))

    def setUp(self):
        file = ROOT/"data/actions/52024124830.json"
        self.ref = next(json.loads(m["message"]) for m in json.loads(file.read_bytes())["jobs"][0]["notices"]
                        if m["title"] == SOURCE)
        self.sha = "a"*40
        manifest = checked_manifest(self.ref)
        host = dict(cpu_ids=[0,1,2,3],cpu_model="study",commit=self.sha,holdout=digest(encode(manifest)),
                    program=sha(ROOT/"layouts.py"),plan=digest(encode(LAYOUTS)),library_sha256="b"*64,
                    reference={k:self.ref["references"][k] for k in WORKLOADS},trials="c"*64,builds="d"*64)
        self.messages = {TITLE:json.dumps(host),SOURCE:json.dumps(self.ref)}
        for n in BUDGETS:
            raw = [[i,e,5.25,100,"e"*64] for i in range(1,4) for e in schedule(n,i)]
            self.messages[f"SKV builds · {n} CPU"] = json.dumps(raw,separators=(",",":"))
            for k in WORKLOADS:
                clocks = [f"{n} | {e} | 2 | 4 | 1 | 0 | "+" ".join(["2"]*13) for e in ENGINES]
                self.messages[f"Holdout replication · {k} · {n} CPU"] = "\n".join(["CPUs | configuration",*clocks])

    def parse(self):
        notices = [dict(title=k,message=v) for k,v in self.messages.items()]
        return parse(dict(id=199,notices=notices,conclusion="success"),1234,self.sha,self.ref)

    def test_paired_settings(self):
        self.assertEqual(len(LAYOUTS),9)
        self.assertEqual(len({encode(v) for v in LAYOUTS.values()}),9)
        self.assertTrue(all(len(m.encode()) < 4000 for m in self.messages.values()))
        r = self.parse()
        self.assertEqual(len(r["cells"]),78)
        self.assertEqual(len(r["costs"]),108)
        self.assertEqual(len(r["pairs"]),450)
        self.assertEqual(sum(c["index"] for c in r["cells"]),54)
        self.assertTrue(all(e["n"]==13 and e["verdict"]=="descriptive" for e in r["pairs"]))
        self.assertTrue(all(e["first"] is None for e in r["costs"]))

    def test_failed_checks_stay_visible(self):
        k = f"Holdout replication · {WORKLOADS[0]} · 1 CPU"
        rows = self.messages[k].splitlines()
        rows[2] = "1 | skarve-skv | excluded | 0/13 | error"
        self.messages[k] = "\n".join(rows)
        r = self.parse()
        self.assertEqual(sum(not c["eligible"] for c in r["cells"]),1)
        self.assertEqual(len(r["costs"]),106)
        self.assertEqual(sum(c["n"]==0 for c in r["pairs"]),12)

    def test_reject_different_builds_or_inputs(self):
        key = "SKV builds · 1 CPU"
        raw = json.loads(self.messages[key])
        self.assertRaises(ValueError,builds,json.dumps(raw[::-1]),1)
        self.assertRaises(ValueError,builds,json.dumps(raw[:-1]),1)
        bad = deepcopy(self.ref)
        bad["references"][WORKLOADS[0]] = "0"*64
        self.messages[SOURCE] = json.dumps(bad)
        self.assertRaises(ValueError,self.parse)


if __name__ == "__main__":
    unittest.main()
