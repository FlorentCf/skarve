from __future__ import annotations

import json
from pathlib import Path
import tempfile
import unittest

from agreement import REG, ROOT
from reproduce import CANDIDATE
from replications import SUPPLEMENT, TERRAIN_ENGINES
from replications import BUDGETS, TERRAIN_HEADER, UNPACKED, pages, review, verify_terrain
from terrain import (CASES, DEFINITION, DEM, GRIDS, HEADER, TILES, WC, WORLD_DIGEST,
                     checked_manifest, definition, digest, encode, sha, stage, validate_info)

SHA = "0d5a4f5fad666730b296c27f612582a77b472988"


class TerrainTests(unittest.TestCase):
    def setUp(self):
        self.data = dict(rasters={WC:dict(bytes=54556617,sha256=WORLD_DIGEST),
                                  DEM:dict(bytes=98000000,sha256="b"*64)},
                         raw={tile:str(i)*64 for i,tile in enumerate(TILES)},
                         references={k:"a"*64 for k in CASES})
        scripts = json.loads((ROOT/"data/definitions/public_drivers.json").read_bytes())[
            "60cf4afec05579c2dedfa08b7816a4db5afb8881"]
        self.program = dict(reference=self.data["references"],scripts=scripts,cases=list(CASES),
                            engines=list(UNPACKED),cpus=list(BUDGETS),boundary="warm-files",cache_mib=128,
                            stage="secondary",pairs=REG["secondary"]["repetitions"],module="b"*64,
                            python="3.12.16",cogzilla="0.18.0",registration=sha(ROOT/"registration.json"),
                            gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"),
                            source=json.loads((ROOT/"env/sources.json").read_bytes())["cogzilla"]["sha256"])

    def test_staged_geometries(self):
        try:
            import geopandas, h3, pyproj  # noqa: F401
        except ModuleNotFoundError:
            self.skipTest("Run with the competitive data environment")
        spec = definition()
        self.assertEqual(DEFINITION.read_bytes(),encode(spec))
        self.assertEqual(sum(r["count"] for r in spec["workloads"].values()),1106)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            stage(root,root/"driver",checked_manifest(self.data))
            self.assertEqual(sha(root/"holdout.json"),sha(root/"driver/holdout.json"))
            for k,entry in spec["workloads"].items():
                self.assertEqual(sha(root/"zones"/(k+".geojson")),entry["geojson_sha256"])

    def test_extent_and_height_are_part_of_the_gate(self):
        for name, grid in GRIDS.items():
            meta = dict(grid,width=grid["cols"],height=grid["rows"],bands=1,tiled=True,
                        block_shapes=[grid["blocks"]],compression="Compression.deflate",**self.data["rasters"][name])
            self.assertEqual(validate_info(name,meta),self.data["rasters"][name])
            with self.assertRaises(ValueError):
                validate_info(name,dict(meta,bounds=[3,51,6,52]))

    def test_no_switching_inputs_or_methods(self):
        manifest = verify_terrain(self.data,self.program)
        self.assertEqual(manifest["workloads"]["cover_h3"]["stats"],"range")
        self.assertEqual(manifest["workloads"]["dem_tiny"]["stats"],"standard5")
        for patch in (dict(raw={}),dict(references={}),dict(rasters={WC:dict(bytes=1,sha256="b"*64),
                                                                  DEM:self.data["rasters"][DEM]})):
            self.assertRaises(ValueError,verify_terrain,{**self.data,**patch},self.program)
        for patch in (dict(module="x"),dict(cpus=[1]),dict(reference={}),dict(scripts={}),dict(pairs=3)):
            self.assertRaises(ValueError,verify_terrain,self.data,{**self.program,**patch})

    def test_preserve_complete_schedule(self):
        self.check_schedule(SHA,UNPACKED,self.program,128,208)

    def test_release_keeps_original_and_repaired_terrain_recipes(self):
        drivers=json.loads((ROOT/"data/definitions/public_drivers.json").read_bytes())[SUPPLEMENT]
        scripts={k:drivers[k] for k in (*self.program["scripts"],"cogzilla_parts.py")}
        program=dict(self.program,scripts=scripts,engines=list(TERRAIN_ENGINES))
        self.check_schedule(CANDIDATE,TERRAIN_ENGINES,program,144,240)
        self.assertRaises(ValueError,verify_terrain,self.data,self.program,split=True)
        self.assertRaises(ValueError,verify_terrain,self.data,program)
        self.assertRaises(ValueError,verify_terrain,self.data,dict(program,scripts={}),split=True)

    def check_schedule(self,candidate,engines,program,cells,pairs):
        manifest = checked_manifest(self.data)
        files = [f"{i} {n} {grid} 18 250 ok" for i in [3,2,1] for grid in (WC,DEM) for n in BUDGETS]
        host = (f"Engine {candidate} • Example • CPUs [0,1,2,3]\nLibrary SHA-256 "+"d"*64+
                f"\nHoldout SHA-256 {digest(encode(manifest))}\nTrials SHA-256 "+"e"*64+
                "\nIndex build\n"+"\n".join(files))
        notes = [dict(title="Replication host and build costs",message=host),
                 dict(title=HEADER,message=json.dumps(self.data)),dict(title=TERRAIN_HEADER,message=json.dumps(program))]
        for case in CASES:
            for n in BUDGETS:
                body = [f"{n} | {k} | 10 | 50 | 8 | 1e-10 | "+" ".join(["10"]*13) for k in engines]
                notes.append(dict(title=f"Holdout replication · {case} · {n} CPU",
                                  message="CPUs | configuration\n"+"\n".join(body)))
        self.assertTrue(all(len(item["message"].encode())<4060 for item in notes))
        joined=pages(notes,CASES)
        job=dict(id=71,conclusion="success",notices=[dict(title=k,message=v) for k,v in joined.items()])
        report=review(job,42,candidate,CASES)
        self.assertEqual(len(report["cells"]),cells)
        self.assertEqual(len(report["pairs"]),pairs)
        self.assertEqual(len(report["costs"]),32)
        self.assertRaises(ValueError,pages,notes[:-1],CASES)


if __name__=="__main__":
    unittest.main()
