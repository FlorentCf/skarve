from __future__ import annotations

import csv
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
from unittest import TestCase

import numpy as np
from rasterio.transform import from_origin

from agreement import REG
from gdal_burn import INDEX, decode, inventory
from label_commands import grass_table
from operator_builds import checked, destination
from operators import apply, signature


class FixedZoneTests(TestCase):
    def test_feature_join_preserves_nonconsecutive_ids(self):
        names = {"14":"A","2":"B"}
        csv_data = "id,fid,sum,count\n0,2,4,8\n1,14,0,0\n"
        self.assertEqual(decode(names, csv_data), (["B","A"], [[4, 0]], []))
        for bad in ("2,14,7,5\n","2,1,7,5\n"):
            with self.assertRaisesRegex(ValueError, "Invalid BURN"):
                decode(names, csv_data+bad)
        with self.assertRaisesRegex(ValueError, "Missing BURN"):
            decode(names, csv_data.split("1,14")[0])

    def test_burn_files_do_not_overwrite_stencil_header(self):
        with tempfile.TemporaryDirectory() as temp:
            path = destination(Path(temp),4,"three",engine=INDEX)
            path.mkdir(parents=True)
            sidecar = path.with_suffix(".json")
            self.assertNotEqual(destination(Path(temp),4,"three").with_suffix(".json"), sidecar)
            (path/"tables").mkdir()
            payload = path/"tables"/"edges.parquet"
            payload.write_bytes(b"abc")
            with self.assertRaises(ValueError):
                inventory(path)
            sidecar.write_bytes(b"{}")
            size, tables, header = inventory(path)
            self.assertEqual(size,5)
            payload.write_bytes(b"xyz")
            self.assertNotEqual(tables, inventory(path)[1])
            self.assertEqual(header, inventory(path)[2])

    def test_south_to_north_and_mask(self):
        data = np.ma.array([[50, 70], [20, 10]], mask=[[False, True], [False, False]])
        src = SimpleNamespace(width=2, height=2, transform=from_origin(0, 0, 4, 1),
                              crs=SimpleNamespace(to_string=lambda: "EPSG:4326"),
                              read=lambda *args, **kwargs:data)
        op = SimpleNamespace(occupancy_matrix=np.array([[0, .5, 0, 1], [.25, 0, 1, 0]]))
        plan = signature(src), None, ["x","z"], op
        self.assertEqual(apply(plan, src, "geohalo-ram"), (["x","z"], [[5, 55]], []))
        src.width = 3
        with self.assertRaisesRegex(ValueError, "Changed grid"):
            apply(plan, src, "geohalo-ram")

    def test_grass_empty_and_nonfinite(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)/"zones.csv"
            with path.open("w") as stream:
                csv.writer(stream).writerows([["zone","non_null_cells","sum"], [2,0,"nan"], [1,2,"1.7"]])
            self.assertEqual(grass_table(["a","b"], path), (["a","b"], [[1.7,None]], []))
            path.write_text(path.read_text().replace("2,0,nan","2,1,nan"))
            with self.assertRaisesRegex(ValueError, "Nonfinite"):
                grass_table(["a","b"], path)

    def test_preprocessing_key_includes_polygon_set_and_file_proof(self):
        meta = dict(holdout="a", cpu_ids=[0,1], cpus=[1], operators={"geohalo":"h"},
                    cases=["three","thirty"], engines=["geohalo-npz"],
                    reference={"three":"x", "thirty":"y"},
                    scripts={"operators.py":"a","operator_builds.py":"b","sparse_trials.py":"c"},
                    operator_files={"1/three":["a","m"], "1/thirty":["b","n"]})
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder/"host.json").write_text(json.dumps(meta))
            with (folder/"builds.jsonl").open("w") as stream:
                for name,ms in [("three",11),("thirty",93)]:
                    payload, header = meta["operator_files"][f"1/{name}"]
                    for n in range(1, REG["secondary"]["compile_reps"]+1):
                        print(json.dumps(dict(engine="geohalo-npz", cpus=1, case=name, rep=n, status="ok",
                                              ms=ms, bytes=7, original=5, check={"valid":True},
                                              sha256=payload, meta_sha256=header)), file=stream)
            saved = checked(folder, meta)["geohalo-npz"]
            self.assertEqual(saved[1,"three"]["costs"], [11,11,11])
            self.assertEqual(saved[1,"thirty"]["costs"], [93,93,93])
            meta["operator_files"]["1/three"] = ["b","n"]
            with self.assertRaisesRegex(ValueError, "Operator file"):
                checked(folder, meta)
