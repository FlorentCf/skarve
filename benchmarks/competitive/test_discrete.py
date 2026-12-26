import json
from pathlib import Path
import tempfile
from unittest import TestCase

import numpy as np
import shapely

from discrete_reference import footprint, hybrid
from discrete_api import remap


class Inclusion(TestCase):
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
