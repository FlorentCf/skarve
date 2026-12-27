import json
import math
from pathlib import Path
import tempfile
import unittest

from agreement import Check
from orientation_cli import parse
from orientation_probe import EMPTY, MAPS, OPS, SIDE, X, Y, ZONES, exact, ring, sample

DATA = Path(__file__).parent/"data/definitions"


def reflected(case, rectangles):
    """Negative control. Flip the coverage assignment within each clipped window."""
    clipped = [(max(0,x),max(0,y),min(SIDE,r),min(SIDE,s)) for x,y,r,s in rectangles]
    x,y,r,s = clipped[0]
    if case=="south":
        pivot = math.floor(y)+math.ceil(s)
        return [(x,pivot-s,r,pivot-y) for x,y,r,s in clipped]
    if case=="west":
        pivot = math.floor(x)+math.ceil(r)
        return [(pivot-r,y,pivot-x,s) for x,y,r,s in clipped]
    raise ValueError(case)


def observed(table, zone):
    return [col[table["ids"].index(zone)] for col in table["columns"]]


class NativeCoordinates(unittest.TestCase):
    def test_exact_inverse_and_polygon_area(self):
        for matrix in MAPS.values():
            a,b,d,e = matrix
            det = a*e-b*d
            self.assertNotEqual(det,0)
            for spec in ZONES.values():
                for x,y,r,s in spec:
                    corners = ring(matrix, (x,y,r,s))
                    inverse = [((e*(i-X)-b*(j-Y))/det, (a*(j-Y)-d*(i-X))/det) for i,j in corners]
                    self.assertEqual(inverse, [(x,y),(r,y),(r,s),(x,s),(x,y)])
                    self.assertEqual(sum(p*v-q*u for (p,q),(u,v) in zip(corners,corners[1:])),
                                     2*det*(r-x)*(s-y))

    def test_weights_and_validity(self):
        self.assertEqual(exact(ZONES["one"]), [581,1,581,581,581])
        self.assertEqual(exact(ZONES["clipped"])[1], 4.6875)
        self.assertEqual(exact(ZONES["corner"])[1], 3.75)
        values = [sample(x,y) for x in range(SIDE) for y in range(SIDE) if sample(x,y) != EMPTY]
        self.assertLess(len(values), SIDE**2)
        self.assertEqual(exact(ZONES["broad"]), [sum(values),len(values),sum(values)/len(values),
                                                min(values),max(values)])
        outer,inner = ZONES["hole"]
        for pos in (0,1):
            self.assertEqual(exact(ZONES["hole"])[pos],exact([outer])[pos]-exact([inner])[pos])

    def test_retained_tables(self):
        path = DATA/"orientations.json"
        study = json.loads(path.read_bytes())
        self.assertEqual(study["matrices"], {k:list(v) for k,v in MAPS.items()})
        self.assertEqual(set(study["observed"]), set(MAPS))
        target = {k:exact(v) for k,v in ZONES.items()}
        self.assertEqual(study["expected"], target)
        with tempfile.TemporaryDirectory() as work:
            ref = Path(work)/"exact.json"
            ref.write_text(json.dumps({z:[dict(zip(OPS,v,strict=True))] for z,v in target.items()}))
            oracle = Check(ref,OPS)
            for case,results in study["observed"].items():
                self.assertEqual(set(results),set(study["observed"]["north"]))
                for method,record in results.items():
                    if "table" in record:
                        self.assertEqual(oracle.check(record["table"]), record["check"])
                        self.assertEqual(record["status"]=="pass",record["check"]["valid"])
                    elif method!="compile" and record["status"]!="no snapshot":
                        self.assertTrue(record["reason"])
                    if "diagnostic" in record:
                        diagnostic = record["diagnostic"]
                        self.assertEqual(oracle.check(diagnostic["table"]),diagnostic["check"])
                        self.assertFalse(diagnostic["check"]["valid"])

    def test_reflection_explains_every_field_for_both_traversals(self):
        samples = json.loads((DATA/"orientations.json").read_bytes())["observed"]
        cli = json.loads((DATA/"orientation_cli.json").read_bytes())["results"]
        for case in ("south","west"):
            for name,rectangles in ZONES.items():
                expected = exact(reflected(case,rectangles))
                for method in ("gdal-feature","gdal-raster"):
                    self.assertEqual(cli[case][method]["exit"],0)
                    self.assertEqual(observed(samples[case][method]["table"],name),expected)
                    for actual,value in zip(observed(cli[case][method]["table"],name),expected,strict=True):
                        self.assertTrue(math.isclose(actual,value,rel_tol=1e-13))

    def test_explicit_and_implicit_readers(self):
        samples = json.loads((DATA/"orientations.json").read_bytes())["observed"]
        for case,rows in samples.items():
            self.assertEqual(rows["skarve"]["rasterio_open_calls"],int(case=="west"))
            self.assertEqual(rows["skarve"]["check"]["max_scaled"],0)
            self.assertEqual(rows["cogzilla"]["status"],"pass")
            self.assertEqual(rows["skarve-carve"]["status"],"rejected" if case=="west" else "pass")
            self.assertEqual(rows["skarve-skv"]["status"],"pass" if case=="north" else "no snapshot")
            if case=="west":
                for engine in ("terra","terra-latest-grid","exactextractr"):
                    table = rows[engine]["table"]
                    self.assertEqual(observed(table,"one")[0],sample(SIDE-1-4,9))
            if case in ("rotation","shear"):
                self.assertEqual(rows["terrio"]["check"]["first"][2],"min")

    def test_native_command_failures(self):
        self.assertEqual([parse(v) for v in ("", "0", "nan", "inf")],[None,0.0,"nan","inf"])
        cli = json.loads((DATA/"orientation_cli.json").read_bytes())["results"]
        for row in cli["north"].values():
            self.assertTrue(row["check"]["valid"])
        for case in ("rotation","shear","quarter_turn"):
            feature = cli[case]["gdal-feature"]
            self.assertEqual(feature["exit"],0)
            self.assertEqual(feature["check"]["mismatches"],35)
            self.assertEqual(feature["table"]["columns"][0],[0]*7)
            self.assertNotEqual(cli[case]["gdal-raster"]["exit"],0)
