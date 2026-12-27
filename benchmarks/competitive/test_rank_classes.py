"""Verify the quartile counterexample independently of an installed engine."""
from fractions import Fraction as F
import json
from pathlib import Path
import unittest

from rank_classes import cases, exact_cells, groups, decide, masses
from rank_symmetry import expected, ROSTER, summarize

HERE = Path(__file__).resolve().parent/"data/definitions"


class ClassTies(unittest.TestCase):
    def test_table_api_and_uniform_weights(self):
        from rank_table import verify
        ledger = json.loads((HERE/"rank_table.json").read_bytes())
        calls = json.loads((HERE/"rank_classes.json").read_bytes())
        ranks = json.loads((HERE/"rank_symmetry.json").read_bytes())
        self.assertEqual(ledger["library"],calls["library"])
        self.assertEqual(ledger["mismatches"],verify(ledger))
        combined = ledger["tables"]["tif_combined"]
        for key,rows in ledger["tables"].items():
            self.assertEqual(rows,combined if key.endswith("combined") else [r[5:7] for r in combined])
        self.assertEqual([r[:4] for r in combined],ranks["answers"]["skarve"])
        self.assertEqual([r[1] for r in combined],[r[4] for r in combined])
        differences = [k for k,row in zip(ledger["keys"],combined,strict=True) if k.startswith("diamond_")
                       and row[5] != calls["answers"]["tif"][k]["observed"][-1]]
        self.assertEqual(len(differences),13)
        self.assertEqual(ledger["mismatches"]["tif_combined"]["diamond"][-2:],[8,6])
        self.assertEqual(combined[ledger["keys"].index("diamond_2_5")][4:7],[500,1,1])
        self.assertEqual(combined[ledger["keys"].index("diamond_1_3")][4:7],[9,9,500])
        ledger["tables"]["skv_classes"].pop()
        with self.assertRaises(ValueError):
            verify(ledger)

    def test_right_triangles(self):
        for spec in cases().values():
            weights = list(exact_cells(*spec))
            self.assertEqual(groups(weights),masses(*spec))
            self.assertEqual(decide(groups(weights))[:4],expected(*spec))
            self.assertEqual(decide(groups([float(v) for v in weights])),decide(groups(weights)))

    def test_one_pixel_per_quadrant(self):
        weights = list(exact_cells("diamond",1,1))
        self.assertEqual([i for i,v in enumerate(weights) if v],[119,120,135,136])
        self.assertEqual(groups(weights),[F(1,2)]*4)
        self.assertEqual(decide(groups(weights)),[1,9,500,8192,1])
        for bad in ([0]*255,[0]*256+[-1],[-1]*256):
            with self.assertRaises(ValueError):
                groups(bad)

    def test_rank_ledger(self):
        ledger = json.loads((HERE/"rank_symmetry.json").read_bytes())
        self.assertEqual(set(ledger["answers"]),set(ROSTER))
        self.assertEqual(ledger["keys"],list(cases()))
        self.assertEqual(ledger["expected"],[expected(*v) for v in cases().values()])
        for reader,ans in ledger["answers"].items():
            self.assertEqual(summarize(dict(zip(ledger["keys"],ans,strict=True))),
                             ledger["mismatches"][reader])
        self.assertEqual(ledger["mismatches"]["skarve"]["diamond"],[16,6,13,0])

    def test_discrete_choices_from_pixel_weights(self):
        table = json.loads((HERE/"rank_symmetry.json").read_bytes())
        calls = json.loads((HERE/"rank_classes.json").read_bytes())
        self.assertEqual(table["library"],calls["library"])
        self.assertEqual(calls["answers"]["tif"],calls["answers"]["skv"])
        specs = cases()
        self.assertEqual(set(calls["answers"]["tif"]),
                         {k for k,s in specs.items() if s[0] not in ("rotate","reverse")})
        for format_,reader in (("tif","skarve"),("skv","skarve-skv")):
            answers = dict(zip(table["keys"],table["answers"][reader],strict=True))
            for key,case in calls["answers"][format_].items():
                exact = list(exact_cells(*specs[key]))
                self.assertEqual(decide(groups(exact)),case["truth"])
                self.assertEqual(decide(groups([float(v) for v in exact])),case["nearest"])
                readback = list(exact)
                for n,v in case["cell_changes"]:
                    self.assertNotEqual(exact[n],F(v))
                    readback[n] = F(v)
                self.assertEqual(groups(readback),[x+F(d) for x,d in
                                 zip(groups(exact),case["residual"],strict=True)])
                self.assertEqual(decide(groups(readback)),case["readback"])
                self.assertEqual(case["readback"],case["observed"])
                self.assertEqual(case["observed"],case["separate"])
                self.assertEqual(case["observed"][:4],answers[key])
                self.assertEqual(case["median"],[case["observed"][1]]*2)
        witness = calls["answers"]["tif"]["diamond_2_5"]
        self.assertEqual(witness["residual"],[str(-F(1,2**53)),"0","0","0"])
        self.assertEqual(witness["masses"],[5]*4)
        self.assertEqual(witness["truth"],[1,9,500,8192,1])
        self.assertEqual(witness["observed"],[9,500,8192,8192,9])
