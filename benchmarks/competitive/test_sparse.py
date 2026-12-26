from types import SimpleNamespace
from unittest import TestCase

import numpy as np
from rasterio.transform import from_origin
import shapely

from sparse_trials import image_window, polygons


class Layout(TestCase):
    def setUp(self):
        self.src = SimpleNamespace(transform=from_origin(7, 9, 2, 4), width=7, height=6)

    def test_padding_and_clip(self):
        w = image_window((9, -1, 13, 10), self.src)
        self.assertEqual((w.col_off, w.row_off, w.width, w.height), (0, 0, 4, 4))
        with self.assertRaisesRegex(ValueError, "No raster"):
            image_window((90, 8, 92, 12), self.src)

    def test_single_and_multiple_parts(self):
        single = shapely.box(7, 5, 9, 9)
        hole = shapely.box(11, -7, 17, 5) - shapely.box(13, -3, 15, 1)
        multi = shapely.MultiPolygon([single, hole])
        xy, ring, part, obj = polygons([single], self.src.transform)
        np.testing.assert_array_equal(xy.min(axis=0), [0, 0])
        np.testing.assert_array_equal(xy.max(axis=0), [1, 1])
        np.testing.assert_array_equal([ring, part, obj], [[0, 5], [0, 1], [0, 1]])
        xy, ring, part, obj = polygons([multi, single], self.src.transform)
        np.testing.assert_array_equal(obj, [0, 2, 3])
        np.testing.assert_array_equal(part, [0, 1, 3, 4])
        np.testing.assert_array_equal(ring, [0, 5, 10, 15, 20])
        for a in [ring, part, obj]:
            self.assertEqual(a.dtype, np.int64)
            self.assertTrue(a.flags.c_contiguous)
        with self.assertRaisesRegex(ValueError, "Expected polygons"):
            polygons([shapely.Point(0, 0)], self.src.transform)
