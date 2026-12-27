from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest

from agreement import MANIFEST, ROOT
from clip_probe import BOXES, EXPECTED
from evidence import cog_builds, verified_builds
from retile import PIXEL_SETTINGS, extensions


class Retiling(unittest.TestCase):
    def test_skv_build_must_start_from_the_right_cog(self):
        common = dict(cpu_ids=[0,1],commit="c",holdout="h",library_sha256="b",owned_cog=True)
        meta = dict(common,scripts={"build_index.py":"p"},cog_files={"1/pop.tif":"from"},
                    indexes={"1/pop.tif.skv":"out"})
        builds = [dict(raster="pop.tif",cpus=1,rep=i,status="ok",bytes=300,ms=i,
                       source_bytes=500,source="from",sha256="out") for i in [3,2,1]]
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            (path/"host.json").write_text(json.dumps(dict(common,program="p",summaries=True,chunk_edge=256)))
            (path/"builds.jsonl").write_text("".join(json.dumps(r)+"\n" for r in builds))
            self.assertEqual(verified_builds(path,meta)[1,"pop.tif"]["original"],500)
            self.assertRaises(ValueError,verified_builds,path,dict(meta,owned_cog=False))
            self.assertRaises(ValueError,verified_builds,path,dict(meta,cog_files={"1/pop.tif":"other"}))
            self.assertRaises(ValueError,verified_builds,path,dict(meta,indexes={}))

    def test_require_matched_build_and_input(self):
        grid = "pop.tif"
        original = MANIFEST["rasters"][grid]
        common = dict(cpu_ids=[0,1],holdout="h")
        meta = dict(**common, scripts={"retile.py":"p"}, cog_files={"1/pop.tif":"z3"},
                    engines=["skarve","skarve-cog","eider","eider-cog"])
        builds = [dict(raster=grid, source=original["sha256"], cpus=1, rep=i, status="ok", sha256=f"z{i}",
                       bytes=500, ms=i+10) for i in [3,2,1]]
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            (path/"host.json").write_text(json.dumps(dict(**common, program="p")))
            def put(records):
                (path/"builds.jsonl").write_text("".join(json.dumps(r)+"\n" for r in records))
            put(builds)
            result = cog_builds(path, meta)
            self.assertEqual(set(result), {"skarve-cog", "eider-cog"})
            self.assertEqual(result["eider-cog"][1,grid]["costs"], [11,12,13])
            # A different preprocessing recipe cannot inherit the COG bill.
            discrete = dict(meta, engines=["raptor","raptor-flat"])
            options = dict(repacked=["raptor-flat"],settings=PIXEL_SETTINGS)
            self.assertRaises(ValueError,cog_builds,path,discrete,**options)
            (path/"host.json").write_text(json.dumps(dict(**common, program="p",settings=PIXEL_SETTINGS)))
            self.assertEqual(set(cog_builds(path,discrete,**options)),{"raptor-flat"})
            for edit in (dict(source="bad"), dict(cpus=4), dict(status="failed"), dict(sha256="wrong")):
                bad = deepcopy(builds)
                bad[0].update(edit)
                put(bad)
                self.assertRaises(ValueError, cog_builds, path, meta)
            put(builds[1:])
            self.assertRaises(ValueError, cog_builds, path, meta)

    def test_reject_unknown_local_extension(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            (path/"eider.duckdb_extension").write_bytes(b"unknown")
            self.assertRaises(ValueError,extensions,path)

    def test_clipping_area(self):
        report = json.loads((ROOT/"data/definitions/clip.json").read_bytes())
        self.assertEqual(report["sha256"], EXPECTED)
        self.assertEqual({row["case"] for row in report["probes"]}, set(BOXES))
        for row in report["probes"]:
            l,b,r,t = BOXES[row["case"]]
            self.assertAlmostEqual(row["expected"], 10*(r-l)*(t-b))
            self.assertTrue(row["native_ok"])
            self.assertLess(abs(row["native"]-row["expected"]), 1e-5)
        self.assertEqual({row["case"] for row in report["probes"] if not row["clip_ok"]},
                         {"no centers","outer fragments","asymmetric"})


if __name__ == "__main__":
    unittest.main()
