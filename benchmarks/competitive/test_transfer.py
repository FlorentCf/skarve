from __future__ import annotations

from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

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


if __name__=="__main__":
    unittest.main()
