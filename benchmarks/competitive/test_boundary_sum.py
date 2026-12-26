from unittest import TestCase

import numpy as np
from rasterio.transform import from_origin
import shapely as s

from boundary_sum import expand, integrate, row_prefix
from oracle import coverage
from sparse_trials import polygons


def calculate(values,shapes):
    # Shapes are specified directly in pixel coordinates.
    return integrate(row_prefix(values),polygons(shapes,from_origin(0,0,1,-1)))


class RowPrefixes(TestCase):
    def test_subdivision_and_mask(self):
        owner,idx = expand(np.array([0,2,1,0,3]))
        np.testing.assert_array_equal(owner,[1,1,2,4,4,4])
        np.testing.assert_array_equal(idx,[0,1,0,0,1,2])
        a = np.ma.array([[2,-4],[10,7]],mask=[[0,0],[1,0]])
        np.testing.assert_array_equal(row_prefix(a),[[0,2,-2],[0,0,7]])
        with self.assertRaisesRegex(ValueError,"Nonfinite"):
            row_prefix(np.array([[np.inf]]))

    def test_signed_holes_winding_grid_lines_and_exterior(self):
        v = np.ma.array([[2,-4],[10,7]],mask=[[0,0],[1,0]])
        big = s.box(-1,-1,3,3)
        hole = s.box(1,1,2,2)
        ring = s.Polygon(big.exterior,[hole.exterior])
        multi = s.MultiPolygon([s.box(-.5,0,.5,1),s.box(1.5,0,2.1,1)])
        slant = s.Polygon([(0,0),(2,0),(0,2)])
        shapes = [big,ring,s.reverse(ring),multi,slant,s.box(3,-1,5,4),s.box(-3,-8,3,-7),
                  s.box(0,0,2,2),s.box(2,0,3,1),s.box(.1,.2,.3,.4)]
        np.testing.assert_allclose(calculate(v,shapes),[5,-2,-2,-1,0,0,0,5,0,.08],atol=1e-14)
        np.testing.assert_array_equal(calculate(v,[shapes[6]]),[0])

    def test_random_boundaries_against_exhaustive_intersections(self):
        rng = np.random.default_rng(591)
        a = rng.normal(size=(13,17))
        shapes = []
        for i in range(120):
            offset = rng.uniform((-3,-3),(20,16))
            angle = np.linspace(0,2*np.pi,13,endpoint=False)
            coords = np.stack((np.cos(angle),np.sin(angle)),axis=1)*rng.uniform(.1,10,(13,1)) + offset
            poly = s.Polygon(coords)
            shapes.append(poly if i%2 else s.reverse(poly))
        expected = []
        for shape in shapes:
            w,mass = coverage(shape,17,13,block=4)
            expected.append(0 if w is None else (mass*a[w.toslices()]).sum())
        np.testing.assert_allclose(calculate(a,shapes),expected,rtol=1e-11,atol=1e-11)
