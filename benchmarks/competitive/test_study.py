from argparse import Namespace
from copy import deepcopy
from pathlib import Path
import unittest

from inference import PLAN
from reproduce import CANDIDATE, SERIES, commands, paths, raw_path
from study import claims, key, resolve, check_consistency, driver_path


def example():
    # Simulate one trigger. Only the matching comparison may receive
    # a new decision. An established result is flagged instead.
    rows = []
    for c in PLAN["workloads"]:
        for cpu in PLAN["cpu_budgets"]:
            for target in PLAN["targets"]:
                for k in PLAN["comparators"]+(["skarve"] if target=="skarve-skv" else []):
                    rows.append(dict(stage="primary",case=c,cpus=cpu,target=target,rival=k,ratio=2.,verdict="win"))
    selected = [r for r in rows if r["case"]=="three" and r["cpus"]==4]
    selected[0].update(ratio=1.1,verdict="inconclusive")
    selected[1].update(ratio=5.,verdict="inconclusive")
    selected[2].update(ratio=.5,verdict="loss")
    selected[3].update(ratio=None,verdict="excluded")
    rerun = [dict(r,stage="confirmation",verdict="win",ratio=2.) for r in selected]
    rerun[0].update(verdict="loss",ratio=.6)
    return (dict(commit=CANDIDATE, pairs=rows,confirmation=["three"]),
            dict(commit=CANDIDATE, pairs=rerun))


class Study(unittest.TestCase):
    def test_driver_paths_are_git_relative(self):
        for key in ("range_proxy.py","../sota/range_proxy.py"):
            self.assertEqual(driver_path(key),"benchmarks/sota/range_proxy.py")
        for key in ("/unrelated","../worker.py"):
            self.assertRaises(ValueError,driver_path,key)

    def test_decisions_are_never_pooled_or_reversed(self):
        main, extra = example()
        rows = resolve(main,extra)
        self.assertEqual(len(rows),306)
        self.assertEqual(sum(r["triggered"] for r in rows),1)
        self.assertEqual(sum(r["conflict"] for r in rows),1)
        index = {key(r):r for r in rows}
        a,b,c,d = [index[key(r)] for r in extra["pairs"][:4]]
        self.assertEqual([r["verdict"] for r in (a,b,c,d)],["loss","inconclusive","loss","excluded"])
        self.assertTrue(a["triggered"] and a["stage"]=="confirmation")
        self.assertEqual(a["ratio"],.6)
        self.assertTrue(c["conflict"])
        self.assertEqual(c["ratio"],.5)
        decisions = list(claims(rows))
        self.assertEqual(len(decisions),36)
        self.assertEqual(sum(r["all_eligible"] for r in decisions),35)

    def test_triggered_failure_does_not_upgrade(self):
        main, extra = example()
        extra["pairs"][0]["verdict"]="excluded"
        row, = [r for r in resolve(main,extra) if r["triggered"]]
        self.assertEqual(row["verdict"],"inconclusive")

    def test_wrong_rosters_and_candidates_fail(self):
        a,b = example()
        self.assertRaises(ValueError,resolve,a,None)
        self.assertRaises(ValueError,resolve,a,dict(b,commit="a"*40))
        self.assertRaises(ValueError,resolve,a,dict(b,pairs=b["pairs"][:-1]))
        self.assertRaises(ValueError,resolve,dict(a,pairs=a["pairs"]+[a["pairs"][0]]),b)
        self.assertRaises(ValueError,resolve,dict(a,confirmation=[]),b)
        self.assertRaises(ValueError,resolve,dict(a,commit="d"*40),dict(b,commit="d"*40),candidate="d"*40)

    def test_confirm_command_keeps_only_scheduled_cases(self):
        from study import validate_launch, RELEASE, read_json
        folder=RELEASE/"measured"/("confirm-"+CANDIDATE[:7])
        meta=read_json(folder/"host.json")
        for names in (["three"],["retail"],["three","thirty"],["thirty","retail"]):
            validate_launch("confirm",dict(meta,cases=names))
        for names in ([],["drive"],["three","three"],["retail","three"]):
            self.assertRaises(ValueError,validate_launch,"confirm",dict(meta,cases=names))

    def test_local_recipes(self):
        args = Namespace(engine=None,library=None,binary=None,gdal=None,r=None)
        variables = paths(Path("/example with spaces"),CANDIDATE,args)
        outputs = []
        for plan in SERIES.values():
            self.assertRegex(plan["driver"],"^[0-9a-f]{40}$")
            for command, step in zip(commands(plan,Path("driver"),variables),plan["steps"],strict=True):
                area,name = raw_path(step)
                self.assertIn(f"/example with spaces/raw/{name}",command)
                self.assertNotIn("$", " ".join(command))
                outputs.append((area,name))
        self.assertEqual(len(outputs),len(set(outputs)))

    def test_mixed_semantics_and_budgets(self):
        common = dict(series="a",case="x",cpus=1,eligible=True,semantics="Pixel center",boundary="cli",planned=13)
        report = dict(name="a",commit=None,cells=[dict(common,engine=e) for e in ("a","b")],
                      pairs=[dict(common,target="a",rival="b",n=13,verdict="descriptive")],costs=[])
        check_consistency([report])
        for change in (dict(semantics="Planar fractional"),dict(boundary="other"),dict(eligible=False)):
            bad = deepcopy(report)
            bad["cells"][0].update(change)
            self.assertRaises(ValueError,check_consistency,[bad])
