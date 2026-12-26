import json
from pathlib import Path
import tempfile
from unittest import TestCase
from unittest.mock import patch
import platform

import numpy as np
import shapely

from discrete_reference import footprint, hybrid
from discrete_api import remap


class Inclusion(TestCase):
    def test_signed_installer_tracks_both_failures(self):
        if platform.system()!="Linux" or platform.machine()!="x86_64":
            self.skipTest("Linux x86_64 only")
        try:
            import duckdb
        except ImportError:
            self.skipTest("Requires study environment")
        if duckdb.__version__!="2.0.1":
            self.skipTest("Requires locked version")
        import discrete_sql
        with patch("urllib.request.urlopen",side_effect=OSError("test")),patch("discrete_sql.notice"), \
                patch("discrete_sql.standard_install",side_effect=OSError("native")):
            result = discrete_sql.install(Path.cwd())
        self.assertEqual(list(result["extensions"]),["spatial","raster"])
        self.assertEqual([x["error"] for x in result["extensions"].values()],["OSError"]*2)
        self.assertTrue(all(x["native_error"] == "OSError native" for x in result["extensions"].values()))

    def test_signed_installer_tracks_loaded_extension(self):
        from discrete_sql import standard_install
        from unittest.mock import Mock
        database = Mock()
        database.execute.return_value.fetchone.return_value = ("abc", str(Path(__file__)))
        result = standard_install(database,"raster")
        self.assertEqual(result["method"],"INSTALL raster FROM community")
        self.assertEqual(result["version"],"abc")
        self.assertEqual(result["bytes"],Path(__file__).stat().st_size)
        self.assertEqual(len(result["sha256"]),64)
        with self.assertRaises(KeyError):
            standard_install(database,"unknown")

    def test_pixel_center_and_touched_are_different(self):
        g = shapely.box(.1,.2,1.1,1.2)
        y,x = footprint(g,(2,2))
        np.testing.assert_array_equal([x,y],[[0],[0]])
        y,x = footprint(g,(2,2),True)
        np.testing.assert_array_equal([x,y],[[0,1,0,1],[0,0,1,1]])
        self.assertEqual(len(footprint(shapely.box(-4,-4,-1,-1),(2,2))[0]),0)
        with self.assertRaisesRegex(ValueError,"tie rule"):
            footprint(shapely.box(.5,.2,.9,1.2),(2,2))

    def test_hybrid(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root/"center").mkdir()
            (root/"center"/"toy.json").write_text(json.dumps({str(i):[{"count":i,"sum":0}] for i in range(3)}))
            (root/"toy.json").write_text(json.dumps({str(i):[{"count":i+1,"sum":1}] for i in range(3)}))
            hybrid(root,root,"toy")
            ref = json.loads((root/"hybrid"/"toy.json").read_bytes())
            self.assertEqual([x[0]["sum"] for x in ref.values()],[1,1,0])

    def test_group_table(self):
        z,v,_ = remap(["a","b"],[2,0,1],[None,123,4])
        self.assertEqual((z,v),(["a","b"],[[4,None]]))
        for keys in [[1,1],[1],[2,1.25],[0,1,3]]:
            with self.assertRaises(ValueError):
                remap(["a","b"],keys,[0]*len(keys))
