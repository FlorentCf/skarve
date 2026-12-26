from copy import deepcopy
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest

from native_commands import GEOMETRY_ROSTER, geojson_result, native_args, polygons
from replications import cell


class MatchedFeatures(unittest.TestCase):
    def setUp(self):
        holder = tempfile.TemporaryDirectory()
        self.addCleanup(holder.cleanup)
        self.file = Path(holder.name)/"features.geojson"
        self.row = dict(type="Feature",properties=dict(zone_id="z", sum=0),
                        geometry=dict(type="Polygon",coordinates=[[[0,0],[1,0],[0,1],[0,0]]]))
        self.write([self.row])
        self.expected = polygons(self.file)[1]

    def write(self, records):
        self.file.write_text(json.dumps(dict(type="FeatureCollection",features=records)))

    def test_attributes_and_vertices(self):
        def read(engine="skarve"):
            return geojson_result(self.file,engine,self.expected)
        self.assertEqual(read(),dict(ids=["z"],columns=[[0]]))
        self.assertRaises(ValueError,read,"terrio-cli")
        self.write([self.row,self.row])
        self.assertRaises(ValueError,read)
        self.write([dict(self.row,geometry=None)])
        self.assertRaises(ValueError,read)
        alternate = deepcopy(self.row)
        alternate["geometry"]["coordinates"][0].reverse()
        self.write([alternate])
        self.assertEqual(read(),dict(ids=["z"],columns=[[0]]))
        alternate["geometry"]["coordinates"][0][1] = [2,3]
        self.write([alternate])
        self.assertRaises(ValueError,read)
        self.write([dict(self.row,properties=dict(zone_id="z",value_b1_sum=None))])
        self.assertEqual(read("terrio-cli")["columns"],[[None]])

    def test_geometry_inclusion(self):
        args = SimpleNamespace(terrio="terrio",meter="meter",binary="skarve",exact="exact",
                               tbb=Path("tbb"),bench=Path("gdal"))
        for e in GEOMETRY_ROSTER:
            cmd, env = native_args(args,e,"r.tif","z.gpkg",4,self.file,"zone_id",["sum"],128)
            self.assertEqual(env["RAYON_NUM_THREADS"],"4")
            self.assertIn(str(self.file),cmd)
            if e.startswith(("cpp-","gdal-")):
                self.assertIn("--include-geom",cmd)
            elif e == "terrio-cli":
                self.assertIn("--fractional",cmd)
        self.assertRaises(ValueError,native_args,args,"terrio-cli","r.tif","z.gpkg",1,
                          "table.csv","zone_id",["sum"],128)

    def test_size_required_for_replay(self):
        def sample(size):
            text = f"1 | terrio-cli | 1 | 2 | 3 | 0 | {size} | "+" ".join(["1"]*13)
            return cell("job","three",text,GEOMETRY_ROSTER)[0]
        self.assertEqual(sample(512)["boundary"],"cli-geojson")
        self.assertEqual(sample(512)["output_bytes"],512)
        for size in (-1,0,1.2,"nan"):
            self.assertRaises(ValueError,sample,size)


if __name__=="__main__":
    unittest.main()
