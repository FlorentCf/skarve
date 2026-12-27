"""Definitions for the untimed native-grid diagnostics, independent of GIS packages."""
from copy import deepcopy
from fractions import Fraction
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from edge_probe import exact, ENGINES, OFFSETS, OPS, summarize, ZONES
from edge_values import normalize
import contact_probe as contact
from envelope_probe import collection

RECORDS = Path(__file__).parent/"data"/"definitions"


def load(filename):
    return json.loads((RECORDS/filename).read_text())


class EdgeTest(unittest.TestCase):
    def test_representable(self):
        for shift in OFFSETS:
            for rects in ZONES.values():
                for rect in rects:
                    for x in rect:
                        self.assertEqual(Fraction(x+shift)-shift, Fraction(x))

    def test_extrema(self):
        self.assertEqual(exact(ZONES["contact"]),[7,1,7,7,7])
        self.assertEqual(exact(ZONES["missing"]),[0,0,None,None,None])
        self.assertEqual(exact(ZONES["hole"]),[16,8,2,2,2])
        for k in (10,20,24,26,28,30):
            d = 2**-k
            self.assertEqual(exact(ZONES[f"after_{k}"])[:2],[7+8192*d,1+d])
            self.assertEqual(exact(ZONES[f"after_{k}"])[-2:],[7,8192])
            self.assertEqual(exact(ZONES[f"before_{k}"])[-2:],[7,7])
            self.assertEqual(exact(ZONES[f"north_{k}"])[-2:],[-128,8192])
            self.assertEqual(exact(ZONES[f"hole_{k}"])[0],16+8192*d)
            self.assertEqual(exact(ZONES[f"thin_{k}"]),[8192*d,d,8192,8192,8192])
            self.assertEqual(exact(ZONES[f"cancel_{k}"])[0],-(2**20)*d)

    def test_order_and_gate(self):
        self.assertEqual(exact(ZONES["large_small_large"])[0],1)
        self.assertEqual(exact(ZONES["large_small_large"]),exact(ZONES["large_large_small"]))
        reverse = list(reversed(ZONES))
        rows = [exact(ZONES[z]) for z in reverse]
        table = dict(ids=reverse,columns=[list(r) for r in zip(*rows,strict=True)])
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.assertTrue(summarize(root,table)["check"]["valid"])
            for field,value in (("count",0),("max",8192-1e-10),("mean",None)):
                changed = deepcopy(table)
                changed["columns"][OPS.index(field)][reverse.index("thin_30")] = value
                result = summarize(root,changed)["check"]
                self.assertEqual(result["mismatches"],1)
                self.assertEqual(result["first"][2],field)

    def test_only_undefined_measurements(self):
        table = dict(ids=["missing","valid"],columns=[[0,1],[0,1],["NaN","NaN"],
                                                       ["NaN","Infinity"],[None,1]])
        after,notes = normalize(table)
        self.assertEqual(len(notes),4)
        self.assertEqual(after["columns"][2:4],[[None,"NaN"],[None,"Infinity"]])
        table["columns"][0] = ["NaN",1]
        self.assertEqual(normalize(table)[0]["columns"][0][0],"NaN")

    def test_frozen_answers(self):
        strict, recovered = load("edges.json"),load("edge_values.json")
        self.assertEqual(strict["library"],recovered["library"])
        self.assertEqual(strict["expected"],{z:exact(r) for z,r in ZONES.items()})
        with TemporaryDirectory() as tmp:
            for shift in map(str,OFFSETS):
                group = strict["offsets"][shift]
                extra = recovered["offsets"][shift]
                self.assertEqual(set(group),set(ENGINES))
                self.assertEqual(set(extra),{name for name,r in group.items() if "reason" in r})
                for name,r in {**group,**extra}.items():
                    answers = r["answers"]
                    table = dict(ids=list(answers),columns=[list(a) for a in zip(*answers.values(),strict=True)])
                    result = summarize(Path(tmp),table)
                    for key,v in result["check"].items():
                        self.assertEqual(v,r["check"][key],(shift,name,key))

    def test_frozen_directions(self):
        # Audit these published observations. This is not a requirement on a later engine.
        sweep = load("edge_sweep.json")
        self.assertEqual(sweep["library"],load("edges.json")["library"])
        for offset in map(str,OFFSETS):
            batch = sweep["offsets"][offset]
            self.assertEqual(batch["direct"],batch["skv"])
            self.assertEqual(batch["direct-carve"],batch["skv-carve"])
            for direction in ("east","north"):
                for i in range(41):
                    name = f"{direction}_{i}"
                    touched = i>0 if offset=="0" else i>5 and (direction=="north" or i<8 or i>22)
                    expected = 8192 if touched else 7
                    value = 7+8192*i*sweep["delta"] if touched else 7
                    self.assertEqual(batch["direct"][name][0::4],[value,expected])
                    self.assertEqual(batch["direct-carve"][name],[value,1+int(touched),expected])

    def test_support_at_an_exact_rank_boundary(self):
        half = [4099.5, 1, 4099.5, 7, 8192, 7]
        self.assertEqual(contact.reference(contact.VALUES["rank"], 0, 2.0**-31, 1), half)
        for i in [1, 4, 7, 8, 22, 23, 256]:
            expected = contact.reference(contact.VALUES["rank"], i, 2.0**-31, 1)
            self.assertEqual(expected[-1], 8192)
            self.assertGreater(expected[1], 1)
            self.assertEqual(contact.reference(contact.VALUES["masked"], i, 2.0**-31, 1)[2:], [8192]*4)

    def test_contact_receipts_and_separate_requests(self):
        result = load("contact.json")
        self.assertEqual(result["library"], load("edges.json")["library"])
        self.assertEqual(result["fields"], list(contact.FIELDS))
        self.assertEqual(result["values"], {k:list(v) for k,v in contact.VALUES.items()})
        for name,cfg in contact.GRIDS.items():
            fixture = result["fixtures"][name]
            self.assertEqual(fixture["grid"], list(cfg))
            _,_,_,size,step,last = cfg
            ref = {k:[contact.reference(v,i,step,size) for i in range(last+1)]
                   for k,v in contact.VALUES.items()}
            self.assertEqual(fixture["reference_sha256"], contact.digest(ref))
            observed = fixture["rows"]
            for role, col in [("extreme",4), ("masked",2), ("rank",5)]:
                self.assertEqual(len(observed[role]), last+1)
                self.assertEqual([r[col] for r in ref[role][1:]], [8192]*last)
                first = None if role=="masked" else 7
                shifts = {"zero":[[0,first],[1,8192]],
                          "shift":[[0,first],[5,8192],[8,first],[23,8192]],
                          "equator":[[0,first],[23,8192]], "north":[[0,first],[257,8192]]}
                self.assertEqual(contact.transitions(observed[role],contact.FIELDS[col]), shifts[name])
            ordered = [row for role in contact.VALUES for row in observed[role]]
            for fmt in ("tif","skv"):
                for n,subset in [(6,ordered),(5,[r[:5] for r in ordered]),(1,[r[-1:] for r in ordered])]:
                    check = fixture["checks"][f"{fmt}-{n}"]
                    self.assertTrue(check["same_as_direct_bundle"])
                    self.assertEqual(check["sha256"], contact.digest(subset))

    def test_envelope_controls(self):
        data = load("envelope.json")
        _,expected = collection()
        self.assertEqual(data["expected"],expected)
        self.assertEqual(data["feature"],data["raster"])
        for key,row in expected.items():
            variant,k = key.split("_")
            self.assertEqual(data["feature"][key],
                             expected["edge_0"] if variant=="edge" and int(k)>=17 else row)


if __name__ == "__main__":
    unittest.main()
