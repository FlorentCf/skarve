from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from unittest import TestCase, skipUnless

import numpy as np
from planar import spatial_query, tile_table


class PlanarTables(TestCase):
    def test_padding_and_row_major_block_order(self):
        blocks = tile_table(np.arange(1,16).reshape(3,5), 2)
        self.assertEqual(blocks["block_id"].to_pylist(), list(range(6)))
        self.assertEqual(blocks["x"].to_pylist(), [0,2,4,0,2,4])
        self.assertEqual(blocks["y"].to_pylist(), [0,0,0,2,2,2])
        self.assertEqual(blocks["pixels"].to_pylist()[2], [5,0,10,0])
        self.assertEqual(blocks["pixels"].to_pylist()[4], [13,14,0,0])
        self.assertEqual(sum(blocks["s"].to_pylist()),120)
        self.assertIn("pixels[j+1]",spatial_query(2))
        with self.assertRaises(ValueError):
            spatial_query(0)

    @skipUnless(os.getenv("GRID_SO") and os.getenv("GDAL_PREFIX") and os.getenv("DUCK_LIBS"),
                "Requires the isolated GDAL and DuckDB installations")
    def test_native_and_sql_sums(self):
        """Check rectangle padding, holes, multiparts, overlaps, signs, NoData and boundaries analytically."""
        import geopandas as gpd
        import rasterio
        from rasterio.transform import from_origin
        from shapely import MultiPolygon, box

        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            # Each pixel is 2x3, with north at the top. Cross an 8x8 tile boundary.
            a = np.ones((9,10),dtype=np.float32)
            a[0,:3] = [-10,-999,20]
            a[8,9] = 50
            with rasterio.open(path/"test.tif","w",driver="GTiff",width=10,height=9,count=1,
                               dtype="float32",transform=from_origin(0,27,2,3),
                               crs="EPSG:4326",nodata=-999) as dst:
                dst.write(a,1)
            outside = box(20,0,22,3)
            geom = [box(-1,24,1,27),box(2,24,4,27),box(4,24,6,27),box(18,0,20,3),
                    MultiPolygon([box(0,24,1,27),box(19,0,20,3)]),outside,
                    box(0,0,20,27)-box(2,3,18,24),box(0,0,20,27)]
            names = list("dtvhjfce")
            gpd.GeoDataFrame({"zone_id":names},geometry=geom,crs="EPSG:4326").to_file(
                path/"zones.gpkg",layer="zones",driver="GPKG")
            cfg = dict(cpus=2,raster=str(path/"test.tif"),zones=str(path/"zones.gpkg"),
                       grid_so=os.environ["GRID_SO"])
            expected = dict(zip(names,[-5,0,20,50,20,0,90,146]))
            root = Path(os.environ["GDAL_PREFIX"])
            for api in ("geos_api","duck_api"):
                with self.subTest(api=api):
                    env = os.environ.copy()
                    program = sys.executable
                    if api=="geos_api":
                        program = root/"bin/python"
                        env.update(LD_LIBRARY_PATH=str(root/"lib"),PYTHONPATH="",
                                   GDAL_DATA=str(root/"share/gdal"),PROJ_DATA=str(root/"share/proj"))
                    else:
                        env.update(PYTHONPATH=os.environ["DUCK_LIBS"])
                    command = ("import sys,json,planar; fn=planar."+api+"(json.loads(sys.argv[1])); "
                               "print(json.dumps([fn(),fn()]))")
                    result = subprocess.check_output([program,"-c",command,json.dumps(cfg)],env=env,
                                                     cwd=Path(__file__).parent,timeout=60)
                    for keys,(values,),_ in json.loads(result):
                        self.assertEqual(len(keys),len(names))
                        self.assertEqual(dict(zip(keys,values)),expected)
