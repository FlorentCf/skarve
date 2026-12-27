"""Audit all weather observations without installing the auxiliary packages."""
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import unittest

from weather_models import MODELS, diagnostic
from weather_probe import PROFILES

ROOT = Path(__file__).parent
DATA = ROOT / "data/definitions"
STUDY = json.loads((DATA / "weather.json").read_bytes())


class WeatherModels(unittest.TestCase):
    def test_versions_and_sample(self):
        lock = (ROOT / "env/weather-linux-64.lock").read_bytes()
        self.assertEqual(STUDY["lock"], sha256(lock).hexdigest())
        self.assertEqual(STUDY["library"], json.loads((DATA / "release.json").read_bytes())["libraster_engine.so"])
        for pkg in ("xagg", "xesmf", "esmpy", "xarray", "numpy", "shapely"):
            self.assertIn(f"/{pkg}-{STUDY['versions'][pkg]}-", lock.decode())
        self.assertEqual(STUDY["profiles"], PROFILES)
        self.assertEqual(set(STUDY["output"]), set(PROFILES))
        self.assertEqual(set(STUDY["models"]), set(MODELS))
        for table in [*STUDY["models"].values(), *STUDY["output"].values()]:
            self.assertEqual(list(table), [f"z{i:06d}" for i in range(15)])
            self.assertTrue(all(len(row)==20 for row in table.values()))

    def test_areas_close(self):
        self.assertEqual(list(STUDY["closure"]), list(STUDY["models"]["plane"]))
        for row in STUDY["closure"].values():
            self.assertEqual(set(row), set(MODELS) - {"whole_cells"})
            self.assertLess(max(map(abs,row.values())), 1e-12)

    def test_reconstruct_errors(self):
        self.assertEqual(set(STUDY["errors"]), set(PROFILES))
        for name,model in PROFILES.items():
            summary = diagnostic(STUDY["output"][name], STUDY["models"])
            self.assertEqual(summary, STUDY["errors"][name])
            worst = {k:v["max_k"] for k,v in summary.items()}
            self.assertEqual(min(worst,key=worst.get), model)
            limit = 2e-6 if name=="xesmf" else 1e-7 if name.startswith("geohalo") else 1e-10
            self.assertLess(worst[model], limit)

    def test_scale_and_location_of_model_effect(self):
        models = STUDY["models"]
        effects = diagnostic(models["lonlat_sphere"],models)
        self.assertEqual((effects["plane"]["zone"],effects["plane"]["band"]), ("z000008",15))
        self.assertAlmostEqual(effects["plane"]["mae_k"],0.2153642,places=7)
        for key,expected in [("plane",1.0835527),("whole_cells",.0413137),("ease_north",.0171442),
                             ("great_circles",.0109112)]:
            self.assertAlmostEqual(effects[key]["max_k"], expected, places=7)

    def test_reject_incomplete_nonfinite_or_reordered_rows(self):
        models = STUDY["models"]
        for change in ("drop","reorder","short","nan"):
            table = deepcopy(models["plane"])
            if change=="drop":
                del table["z000000"]
            elif change=="reorder":
                table = dict(reversed(list(table.items())))
            elif change=="short":
                table["z000000"].pop()
            else:
                table["z000000"][0] = float("nan")
            with self.assertRaises(ValueError):
                diagnostic(table, models)
