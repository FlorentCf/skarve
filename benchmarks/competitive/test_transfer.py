from __future__ import annotations

from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from agreement import REG, ROOT
from replications import BUDGETS, SUPPLEMENT, TRANSFER_ENGINES, pages, review
from reproduce import CANDIDATE
from transfer import PREFIX_COSTS, PROGRAM
from transfer import (CASES, CRS, DEFINITION, HEADER, SITES, SOURCES, checked_manifest, definition,
                      digest, encode, freeze, geometry, manifest, sha, stage)


def fixture():
    grids={}
    for i,name in enumerate(SOURCES):
        _,x,y,_=SITES[name[:3]]
        grids[name]=dict(crs=CRS,nodata=-99999.,bands=1,dtype="float32",rows=2400,cols=2400,
                         blocks=[1,2400],compression="none",resolution=[1/1200]*2,
                         bytes=20000000,sha256=str(i)*64,bounds=[x-1,y-1,x+1,y+1])
    return dict(rasters=grids,spec=sha(DEFINITION),references={name:digest(name.encode()) for name in CASES})


class TransferInputs(unittest.TestCase):
    def test_population_queries(self):
        try:
            import geopandas, pyproj  # noqa: F401
        except ModuleNotFoundError:
            self.skipTest("Use the pinned geospatial environment")
        spec=definition()
        self.assertEqual(DEFINITION.read_bytes(),encode(spec))
        self.assertEqual(sum(r["count"] for r in spec["workloads"].values()),774)
        for k,r in spec["workloads"].items():
            self.assertEqual(r["count"],256 if k.endswith("stores") else 1)
            self.assertEqual(r["stats"],"sum")
        grids=fixture()["rasters"]
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            stage(folder,folder/"driver",manifest(grids),cases=CASES,vectors=geometry,grids=grids)
            self.assertEqual(sha(folder/"holdout.json"),sha(folder/"driver/holdout.json"))
            for k,r in spec["workloads"].items():
                self.assertEqual(sha(folder/"zones"/(k+".geojson")),r["geojson_sha256"])

    def test_only_two_matching_untimed_jobs(self):
        obj=fixture()
        notes=[dict(title=HEADER,message=json.dumps(obj))]
        a=dict(id=71,conclusion="success",notices=notes)
        b=dict(a,id=72)
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"run.json"
            def acquire(jobs):
                path.write_bytes(encode(dict(conclusion="success",jobs=jobs)))
                return freeze(path)
            self.assertEqual(acquire([a,b]),obj)
            for changed in (a,dict(b,conclusion="cancelled"),dict(b,notices=[]),
                            dict(b,notices=notes*2),dict(b,notices=[dict(title=HEADER,message="{}")])):
                self.assertRaises(ValueError,acquire,[a,changed])

    def test_changed_grid_or_answer_rejected(self):
        obj=fixture()
        name=next(iter(SOURCES))
        for edit in (dict(crs="EPSG:3857"),dict(rows=13),dict(nodata=0),dict(bytes=-1),
                     dict(resolution=[1,1]),dict(sha256="changed"),dict(sha256="1"*64)):
            data=deepcopy(obj)
            data["rasters"][name].update(edit)
            self.assertRaises(ValueError,checked_manifest,data,locked=False)
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"freeze.json"
            path.write_bytes(encode(obj))
            with patch("transfer.LOCK",path):
                data=checked_manifest(obj)
                self.assertIn(name,data["rasters"])
                for key in ("references","rasters"):
                    changed=deepcopy(obj)
                    if key=="references":
                        changed[key][CASES[0]]="b"*64
                    else:
                        changed[key][name]["blocks"]=[512,512]
                    self.assertRaises(ValueError,checked_manifest,changed)

    def test_paired_release_keeps_two_index_bills(self):
        grids=fixture()
        data=checked_manifest(grids,locked=False)
        drivers=json.loads((ROOT/"data/definitions/public_drivers.json").read_bytes())[SUPPLEMENT]
        program=dict(reference=grids["references"],scripts={k:v for k,v in drivers.items()
                     if k!="cogzilla_parts.py" and k!="burn.R" and not k.startswith("coverage_")},
                     cases=list(CASES),engines=list(TRANSFER_ENGINES),cpus=list(BUDGETS),
                     boundary="warm-files",cache_mib=128,stage="secondary",pairs=REG["secondary"]["repetitions"],
                     module="e"*64,python="3.12.16",cogzilla="0.18.0",registration=sha(ROOT/"registration.json"),
                     gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"),prefix_builds="b"*64,skv_builds="c"*64,
                     source=json.loads((ROOT/"env/sources.json").read_bytes())["cogzilla"]["sha256"])
        def bills(size):
            return "\n".join(f"{r} {n} {name} 42 {size} ok" for r in (1,2,3) for n in BUDGETS for name in SOURCES)
        host=(f"Engine {CANDIDATE} • processor\nLibrary SHA-256 "+"d"*64+
              "\nHoldout SHA-256 "+digest(encode(data))+"\nTrials SHA-256 "+"e"*64+
              "\nIndex build\n"+bills(7000)+"\n"+PREFIX_COSTS+"\n"+bills(14000))
        notes=[dict(title="Replication host and build costs",message=host),
               dict(title=HEADER,message=json.dumps(grids)),dict(title=PROGRAM,message=json.dumps(program))]
        for case in CASES:
            for n in BUDGETS:
                body=[f"{n} | {k} | 10 | 50 | 8 | 1e-10 | "+" ".join(["10"]*13) for k in TRANSFER_ENGINES]
                notes.append(dict(title=f"Holdout replication · {case} · {n} CPU",
                                  message="CPUs | configuration\n"+"\n".join(body)))
        self.assertTrue(all(len(item["message"].encode())<3900 for item in notes))
        def read(entries):
            job=dict(id=71,conclusion="success",notices=[dict(title=k,message=v)
                     for k,v in pages(entries,CASES).items()])
            return review(job,42,CANDIDATE,CASES)
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"inputs.json"
            path.write_bytes(encode(grids))
            with patch("transfer.LOCK",path):
                result=read(notes)
                self.assertEqual(len(result["cells"]),180)
                self.assertEqual(len(result["pairs"]),306)
                self.assertEqual(len(result["costs"]),90)
                self.assertEqual({(b["target"],b["bytes"]) for b in result["costs"]},
                                 {("skarve-skv",7000),("prefix-map",14000)})
                self.assertRaises(ValueError,read,notes[:-1])
                notes[0]["message"]=host.rsplit("\n",1)[0]
                self.assertRaises(ValueError,read,notes)


if __name__=="__main__":
    unittest.main()
