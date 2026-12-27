from copy import deepcopy
import json
import unittest

from agreement import ROOT
from replications import load, pages, parse_recipes, replay, review, NATIVE, RECIPES, REMAINING, WORKLOADS

SHA = "0d5a4f5fad666730b296c27f612582a77b472988"
FILE = ROOT / "data/actions/51993118822.json"


class ReplicationReview(unittest.TestCase):
    def test_complete_repetitions_match_both_original_budgets(self):
        from collections import Counter
        from replications import FULL
        results = load(ROOT/"data/actions/52031812548.json",SHA,FULL)
        self.assertEqual(len({r["machine"] for r in results}),2)
        for r in results:
            self.assertEqual(Counter(c["status"] for c in r["cells"]),
                             {"ok":160,"different definition":18,"excluded":2})
            self.assertEqual(Counter(p["n"] for p in r["pairs"]),{13:266,0:40})
            self.assertEqual(len(r["costs"]),36)

    def test_tiled_budget_blocks_and_bills(self):
        from replications import BUDGETS, REPACKED, TILES, TILE_ENGINES, TILE_HEADER, TILE_COST, sha
        from retile import SETTINGS, GRIDS
        from tradeoffs import external
        from agreement import REG
        def table(head):
            return "\n".join([head]+[f"{i} {n} {grid} 18 250 ok" for i in [3,2,1]
                                      for grid in GRIDS for n in BUDGETS])
        ref = json.loads((ROOT/"data/definitions/planar.json").read_bytes())
        local = ROOT/"data/measured/tiles/host.json"
        scripts = json.loads((ROOT/"data/definitions/public_drivers.json").read_bytes())[
            "63fdf0adbb2d4a24bdf60de32f6a5835ae97e8cc"]
        if local.is_file():
            self.assertEqual(json.loads(local.read_bytes())["scripts"],scripts)
        holdout = sha(ROOT/"holdout.json")
        info = dict(cpus=[1,4],cpu_ids=[0,1,2,3],holdout=holdout,settings=SETTINGS,
                    rasterio="1.5.2",gdal="3.12.2",program=scripts["retile.py"])
        receipt = dict(scripts=scripts,conversion=info,cpus=list(BUDGETS),cases=list(TILES),
                       engines=list(TILE_ENGINES),boundary="warm-files",cache_mib=128,stage="secondary",
                       pairs=REG["secondary"]["repetitions"],registration=sha(ROOT/"registration.json"),
                       reference={k:ref[k]["sha256"] for k in TILES},module="e"*64,builds="f"*64,
                       cogzilla="0.18.0",source=json.loads((ROOT/"env/sources.json").read_bytes())["cogzilla"]["sha256"],
                       python="3.12.14",gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"),
                       files={f"{n}/{grid}":"b"*64 for grid in GRIDS for n in BUDGETS})
        machine = f"Engine {SHA} • Example • CPUs [0,1,2,3]\nLibrary SHA-256 "+"d"*64
        machine += f"\nHoldout SHA-256 {holdout}\nTrials SHA-256 "+"e"*64+"\n"+table("Index build")
        notices = [dict(title="Replication host and build costs",message=machine),
                   dict(title=TILE_HEADER,message=json.dumps(receipt,separators=(",",":"))),
                   dict(title=TILE_COST,message=table("COG builds"))]
        for case in TILES:
            for n in BUDGETS:
                body = [f"{n} | {k} | 10 | 50 | 8 | 1e-10 | "+" ".join(["10"]*13) for k in TILE_ENGINES]
                notices.append(dict(title=f"Holdout replication · {case} · {n} CPU",
                                    message="CPUs | configuration\n"+"\n".join(body)))
        self.assertTrue(all(len(n["message"].encode())<4060 for n in notices))
        def read():
            joined=pages(notices,TILES)
            job=dict(id=7,conclusion="success",notices=[dict(title=k,message=v) for k,v in joined.items()])
            return dict(review(job,42,SHA,TILES),study="retiled")
        report=read()
        self.assertEqual(len(report["cells"]),210)
        self.assertEqual(len(report["pairs"]),546)
        self.assertEqual(len(list(external(dict(series=[report],decisions=[])))),504)
        self.assertEqual(set(c["target"] for c in report["costs"]),{"skarve-skv",*REPACKED})
        self.assertTrue(all(c["index"]==(c["engine"] in ("skarve-skv",*REPACKED)) for c in report["cells"]))
        for change in (dict(files={}),dict(reference={}),dict(scripts={}),dict(conversion=dict(info,settings={}))):
            notices[1]["message"]=json.dumps(dict(receipt,**change))
            self.assertRaises(ValueError,read)
        notices[1]["message"]=json.dumps(receipt)
        notices[2]["message"]=table("COG builds").rsplit("\n",1)[0]
        self.assertRaises(ValueError,read)

    def test_feature_replicas(self):
        path = FILE.with_name("52029033465.json")
        for result in load(path,SHA,NATIVE,geojson=True):
            self.assertEqual(len(result["cells"]),126)
            self.assertTrue(all(c["eligible"] and c["output_bytes"]>0 and c["boundary"]=="cli-geojson"
                                for c in result["cells"]))
            self.assertEqual(len(result["pairs"]),210)
            self.assertEqual(len(result["costs"]),28)
        self.assertRaises(ValueError,load,path,SHA,NATIVE)

    def test_full_replication_definition_and_drivers(self):
        from agreement import REG
        from replications import FULL, FULL_ENGINES, cell, verify_full, sha
        original = json.loads((ROOT/"data/measured/closed-0d5a4f5/host.json").read_bytes())
        self.assertEqual(list(FULL),original["cases"])
        self.assertEqual(list(FULL_ENGINES),original["engines"])
        info = dict(original,stage="secondary",pairs=REG["secondary"]["repetitions"],module="a"*64,
                    cogzilla="0.18.0",source=json.loads((ROOT/"env/sources.json").read_bytes())["cogzilla"]["sha256"],
                    r_lock=sha(ROOT/"env/r-linux-64.lock"),gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"))
        verify_full(info)
        for key in ("scripts","reference","engines","module","registration","r_lock","gdal_lock","source"):
            self.assertRaises(ValueError,verify_full,dict(info,**{key:""}))
        line = "1 | terra | excluded | 13/13 | Ellipsoidal cell fraction"
        result,times = cell("full","three",line,FULL_ENGINES)
        self.assertFalse(result["eligible"] or times)
        self.assertEqual(result["status"],"different definition")
        self.assertRaises(ValueError,cell,"full","three","1 | terra | 20 | 1 | 1 | 0 | "+"20 "*13,FULL_ENGINES)

    def test_population_receipts(self):
        from replications import POPULATION
        path = FILE.with_name("52024124830.json")
        a,b = load(path,SHA,POPULATION)
        self.assertNotEqual(a["name"],b["name"])
        for result in (a,b):
            self.assertEqual(len(result["cells"]),84)
            self.assertEqual(len(result["pairs"]),132)
            self.assertEqual(len(result["costs"]),24)
            self.assertTrue(all(c["eligible"] and c["completed"]==13 for c in result["cells"]))
            self.assertEqual({c["case"] for c in result["cells"]},set(POPULATION))
        # Both published grids are byte-identical to the historical rasters.
        original = json.loads((ROOT.parent/"sota/results/summary.json").read_bytes())["datasets"]
        record = json.loads(path.read_bytes())
        receipts = [json.loads(msg["message"]) for job in record["jobs"] for msg in job["notices"]
                    if msg["title"]=="Belgian source files and answer keys"]
        self.assertEqual(len(receipts),2)
        self.assertEqual(receipts[0],receipts[1])
        for name, info in receipts[0]["rasters"].items():
            for key in ("bytes","sha256"):
                self.assertEqual(info[key],original[name.removesuffix(".tif")][key])

    def test_native_receipts(self):
        source = FILE.with_name("52014720814.json")
        self.assertRaises(ValueError,load,source,SHA,RECIPES)
        for result in load(source,SHA,NATIVE):
            self.assertEqual(len(result["cells"]),112)
            self.assertEqual(len(result["pairs"]),182)
            self.assertEqual(len(result["costs"]),28)
            self.assertTrue(all(c["eligible"] and c["completed"]==13 for c in result["cells"]))
            for key in ("cells","pairs","costs"):
                self.assertEqual({r["boundary"] for r in result[key]},{"cli"})

    def test_digest_checked_recovery(self):
        source = FILE.with_name("52012449064.json")
        proof = FILE.with_name("52014716099.json")
        self.assertRaises(ValueError,load,source,SHA,RECIPES)
        self.assertRaises(ValueError,load,source,SHA,NATIVE)
        for result in replay(source,proof,SHA):
            self.assertEqual(len(result["cells"]),196)
            self.assertEqual(len(result["pairs"]),350)
            self.assertEqual(len(result["costs"]),70)
            self.assertTrue(all(c["eligible"] and c["completed"]==13 for c in result["cells"]))
            self.assertIn("52012449064",result["source"])
            self.assertIn("52014716099",result["review"])
        self.assertRaises(ValueError,replay,source,proof,"0"*40)
        notices = json.loads(proof.read_bytes())["jobs"][0]["notices"]
        self.assertRaises(ValueError,pages,notices[1:])
        self.assertRaises(ValueError,pages,notices+[notices[0]])
        self.assertRaises(ValueError,pages,notices,source={"source":0})

    def test_recipe_ledger(self):
        from agreement import CASES
        rasters = sorted({CASES[c]["raster"] for c in RECIPES})
        receipt = dict(grid="a"*64, coverage="b"*64, prefixes="c"*64,
                       spatial=dict(duckdb="2.0.1", version="build", sha256="d"*64, method="INSTALL spatial"))
        raw = [json.dumps(receipt), "Row prefix builds"] + [
            f"{i} {n} {grid} 1.1 1024 ok" for n in (1,4) for grid in rasters for i in (1,2,3)]
        self.assertEqual(len(parse_recipes("\n".join(raw))), 2 * len(rasters))
        for bad in (raw[:-1], raw + raw[-1:], [raw[0].replace("INSTALL spatial","UNKNOWN"), *raw[1:]]):
            self.assertRaises(ValueError, parse_recipes, "\n".join(bad))

    def test_public_capture(self):
        from action_data import check_public
        for path in FILE.parent.glob("*.json"):
            check_public(path.read_text())
        for item in ("/home/" + "sample/log", "D:" + chr(92) + "Users" + chr(92) + "sample",
                     "path?a=1&sig=value", "bEaReR placeholder"):
            self.assertRaises(ValueError, check_public, json.dumps(item))

    def test_complementary_hardware_replications(self):
        from agreement import REG
        self.assertTrue(set(REMAINING).isdisjoint(WORKLOADS))
        self.assertEqual(set(REMAINING+WORKLOADS),set(REG["primary"]["workloads"]))
        self.assertRaises(ValueError,load,FILE,SHA,REMAINING)
        path = ROOT / "data/actions/52008148022.json"
        a, b = load(path, SHA, REMAINING)
        self.assertNotEqual(a["name"], b["name"])
        for report in (a, b):
            self.assertEqual(len(report["cells"]), 56)
            self.assertEqual(len(report["pairs"]), 88)
            self.assertEqual(len(report["costs"]), 16)
            self.assertTrue(all(c["eligible"] and c["completed"] == 13 for c in report["cells"]))
            self.assertTrue(all(p["verdict"] == "descriptive" for p in report["pairs"]))
        self.assertRaises(ValueError, load, path, SHA)

    def test_complete_hosts(self):
        a,b = load(FILE,SHA)
        self.assertNotEqual(a["name"],b["name"])
        for report in (a,b):
            self.assertEqual(len(report["cells"]),70)
            self.assertEqual(len(report["pairs"]),110)
            self.assertEqual(len(report["costs"]),20)
            self.assertTrue(all(c["eligible"] for c in report["cells"]))
            self.assertTrue(all(p["n"]==13 and p["verdict"]=="descriptive" for p in report["pairs"]))
        self.assertRaises(ValueError,load,FILE,"f"*40)

    def test_omissions_and_bad_values(self):
        data = json.loads(FILE.read_bytes())
        job = data["jobs"][0]
        self.assertRaises(ValueError,review,{**job,"notices":job["notices"][:-1]},data["id"],SHA)
        for what in ["missing","duplicate","nan","wrong_time"]:
            bad = deepcopy(job)
            entry = next(m for m in bad["notices"] if m["title"].endswith(" · three"))
            lines = entry["message"].splitlines()
            if what == "missing":
                lines.pop()
            elif what == "duplicate":
                lines[-1] = lines[1]
            else:
                fields = lines[1].split(" | ")
                fields[2] = "nan" if what=="nan" else "0.001"
                lines[1] = " | ".join(fields)
            entry["message"] = "\n".join(lines)
            self.assertRaises(ValueError, review,bad,data["id"],SHA)


if __name__ == "__main__":
    unittest.main()
