import importlib.util
import unittest

import numpy as np
from affine import Affine
from rasterio.crs import CRS
from shapely import box

from sampling import method


class SamplingTest(unittest.TestCase):
    def weights(self, engine, poly):
        transform = Affine.translation(41, 12) @ Affine.scale(.1, -.1)
        return method(engine)(poly, np.ones((4, 5)), transform, CRS.from_epsg(4326))

    def test_subpixel_centers_and_slivers(self):
        for k in (4, 10):
            # A width of 52 percent produces two/four or five/ten centers.
            poly = box(41, 11.6, 41.052, 12)
            w = self.weights(f"sample-center-{k}", poly)
            np.testing.assert_array_equal(w[:, 0], np.full(4, .5))
            np.testing.assert_array_equal(w[:, 1:], 0)
            thin = self.weights(f"sample-center-{k}", box(41, 11.6, 41.004, 12))
            self.assertEqual(thin.sum(), 0)
        self.assertRaises(ValueError, method, "sample-center-0")

    @unittest.skipUnless(importlib.util.find_spec("regionmask"), "Use env/sampling.lock")
    def test_regionmask_orientation(self):
        poly = box(41.123, 11.907, 41.364, 11.973)
        x = self.weights("sample-center-10", poly)
        np.testing.assert_allclose(self.weights("sample-regionmask", poly), x)
        self.assertEqual(np.count_nonzero(x[1:, :]), 0)

    @unittest.skipUnless(importlib.util.find_spec("rio_tiler"), "Use env/sampling.lock")
    def test_rio_is_touched_at_subpixel_level(self):
        poly = box(41.001, 11.601, 41.004, 11.999)
        w = self.weights("sample-rio", poly)
        np.testing.assert_allclose(w[:, 0], np.full(4, .1))
        np.testing.assert_array_equal(w[:, 1:], 0)
