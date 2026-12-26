//! Comparison adapters only. Each library determines all cell weights.
//! The caller provides one north-up sample window and Shapely's ragged
//! MultiPolygon coordinates in local pixel space (y increases downwards).
use burnscars::{Burner, GeomId, Grid, Origin, Rule, Stretches};
use controlledburn as cb;
use exactcover::{Coverage, Window};
use geo_types::{LineString, MultiPolygon, Polygon};
use rayon::prelude::*;
use std::ops::Range;

type Answer<T> = Result<T, String>;

struct Image<'a> {
    data: &'a [f64],
    width: usize,
    height: usize,
}

struct Geometries<'a> {
    xy: &'a [f64],
    vertices: &'a [i64],
    rings: &'a [i64],
    parts: &'a [i64],
}

fn extent(offsets: &[i64], i: usize) -> Range<usize> {
    offsets[i] as usize..offsets[i + 1] as usize
}

impl Geometries<'_> {
    fn validate(&self) -> Answer<()> {
        let mut n = self.xy.len() / 2;
        for offsets in [self.vertices, self.rings, self.parts] {
            if offsets.len() < 2
                || offsets[0] != 0
                || offsets.last() != Some(&(n as i64))
                || !offsets.windows(2).all(|p| p[0] < p[1])
            {
                return Err("Missing, empty or nonmonotone polygon offsets".into());
            }
            n = offsets.len() - 1;
        }
        if !self.xy.len().is_multiple_of(2)
            || !self.xy.iter().all(|v| v.is_finite())
            || self.vertices.windows(2).any(|p| p[1] - p[0] < 4)
        {
            return Err("Expected finite closed polygon rings".into());
        }
        Ok(())
    }

    fn ring(&self, j: usize) -> impl Iterator<Item = (f64, f64)> + '_ {
        extent(self.vertices, j).map(|p| (self.xy[2 * p], self.xy[2 * p + 1]))
    }

    fn controlled(&self, img: &Image, threads: usize) -> Answer<Vec<f64>> {
        let shapes: Vec<_> = (0..self.parts.len() - 1)
            .map(|k| {
                let polygons = extent(self.parts, k)
                    .map(|i| {
                        cb::Polygon::new(
                            extent(self.rings, i)
                                .map(|j| self.ring(j).map(|(x, y)| cb::Coord::new(x, -y)).collect())
                                .collect(),
                        )
                    })
                    .collect();
                cb::Geometry::MultiPolygon(polygons)
            })
            .collect();
        let grid = cb::GridSpec::new(
            0.,
            -(img.height as f64),
            img.width as f64,
            0.,
            img.width as u32,
            img.height as u32,
        );
        let b = cb::burn_par(&shapes, &grid, cb::BurnOptions::default(), threads)
            .map_err(|e| e.to_string())?;
        if let Some(msg) = b.notes.first() {
            return Err(msg.message.clone());
        }
        let mut totals = vec![0.; shapes.len()];
        for r in b.runs {
            let base = r.row as usize * img.width;
            totals[r.id as usize] += img.data
                [base + r.col_start as usize..base + r.col_end as usize]
                .iter()
                .sum::<f64>();
        }
        for r in b.edges {
            totals[r.id as usize] +=
                img.data[r.row as usize * img.width + r.col as usize] * f64::from(r.fraction);
        }
        Ok(totals)
    }

    fn scars(&self, img: &Image) -> Answer<Vec<f64>> {
        let grid = Grid::from_extent(
            0.,
            -(img.height as f64),
            img.width as f64,
            0.,
            img.width as u32,
            img.height as u32,
        )
        .map_err(|e| e.to_string())?;
        // The crate has no internal threads. Give each parallel task a
        // reusable burner. Geometries are independent even when overlapping.
        (0..self.parts.len() - 1)
            .into_par_iter()
            .map_init(
                || Burner::new(Rule::Fraction),
                |burner, k| {
                    let build = |j| LineString::from_iter(self.ring(j).map(|(x, y)| (x, -y)));
                    let polygons = MultiPolygon(
                        extent(self.parts, k)
                            .map(|i| {
                                let range = extent(self.rings, i);
                                Polygon::new(build(range.start), range.skip(1).map(build).collect())
                            })
                            .collect(),
                    );
                    let mut out = Stretches::new(Rule::Fraction);
                    burner
                        .burn_polygons(&grid, [(GeomId(0), &polygons)], Origin::Grid, &mut out)
                        .map_err(|e| e.to_string())?;
                    Ok(out
                        .iter()
                        .map(|s| {
                            let base = s.row.0 as usize * img.width;
                            s.values()
                                .map(|(col, w)| img.data[base + col.0 as usize] * f64::from(w))
                                .sum::<f64>()
                        })
                        .sum())
                },
            )
            .collect()
    }

    fn cover(&self, img: &Image) -> Answer<Vec<f64>> {
        (0..self.parts.len() - 1)
            .into_par_iter()
            .map(|k| {
                let (mut x0, mut y0, mut x1, mut y1) =
                    (img.width as f64, img.height as f64, 0f64, 0f64);
                let shapes: Vec<Vec<Vec<_>>> = extent(self.parts, k)
                    .map(|i| {
                        extent(self.rings, i)
                            .map(|j| {
                                self.ring(j)
                                    .map(|(x, y)| {
                                        x0 = x0.min(x);
                                        y0 = y0.min(y);
                                        x1 = x1.max(x);
                                        y1 = y1.max(y);
                                        [x, y]
                                    })
                                    .collect()
                            })
                            .collect()
                    })
                    .collect();
                let (l, t) = (x0.floor() as usize, y0.floor() as usize);
                let (r, b) = (
                    (x1.ceil() as usize).min(img.width),
                    (y1.ceil() as usize).min(img.height),
                );
                if l >= r || t >= b {
                    return Ok(0.);
                }
                let weights =
                    Coverage::rasterize(&shapes, &[], &[], Window::new(l, t, r - l, b - t))
                        .map_err(|e| e.to_string())?;
                Ok(weights
                    .cells()
                    .map(|c| img.data[c.row * img.width + c.col] * c.weight)
                    .sum())
            })
            .collect()
    }

    fn apply(&self, engine: &str, img: &Image, cpus: usize) -> Answer<Vec<f64>> {
        self.validate()?;
        if img.data.len() != img.width * img.height
            || img.width == 0
            || img.height == 0
            || cpus == 0
        {
            return Err("Empty image or zero CPU count".into());
        }
        match engine {
            "controlledburn-rs" => self.controlled(img, cpus),
            "burnscars" => self.scars(img),
            "exactcover" => self.cover(img),
            _ => Err("Unknown coverage library".into()),
        }
    }
}

#[pyo3::pymodule]
mod coverage_trials {
    use super::{Geometries, Image};
    use numpy::{PyReadonlyArray1, PyReadonlyArray2, PyUntypedArrayMethods};
    use pyo3::{PyResult, exceptions::PyValueError, pyfunction};

    #[pyfunction]
    fn sums(
        engine: &str,
        data: PyReadonlyArray2<'_, f64>,
        xy: PyReadonlyArray2<'_, f64>,
        vertices: PyReadonlyArray1<'_, i64>,
        rings: PyReadonlyArray1<'_, i64>,
        parts: PyReadonlyArray1<'_, i64>,
        cpus: usize,
    ) -> PyResult<Vec<f64>> {
        if xy.shape()[1] != 2 {
            return Err(PyValueError::new_err("Expected XY coordinates"));
        }
        let image = Image {
            data: data.as_slice()?,
            width: data.shape()[1],
            height: data.shape()[0],
        };
        let geom = Geometries {
            xy: xy.as_slice()?,
            vertices: vertices.as_slice()?,
            rings: rings.as_slice()?,
            parts: parts.as_slice()?,
        };
        geom.apply(engine, &image, cpus)
            .map_err(PyValueError::new_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holes_multipart_disjoint_and_fractional() {
        let image = Image {
            data: &[1., 2., 3., 4., 5., 6., 7., 8., 9.],
            width: 3,
            height: 3,
        };
        let geom = Geometries {
            xy: &[
                0., 0., 3., 0., 3., 3., 0., 3., 0., 0., 1., 1., 1., 2., 2., 2., 2., 1., 1., 1., 0.,
                0., 0.5, 0., 0.5, 1., 0., 1., 0., 0., 2., 2., 3., 2., 3., 3., 2., 3., 2., 2., 5.,
                1., 6., 1., 6., 2., 5., 2., 5., 1.,
            ],
            vertices: &[0, 5, 10, 15, 20, 25],
            rings: &[0, 2, 3, 4, 5],
            parts: &[0, 1, 3, 4],
        };
        for k in ["controlledburn-rs", "burnscars", "exactcover"] {
            assert_eq!(geom.apply(k, &image, 1).unwrap(), [40., 9.5, 0.], "{k}");
        }
    }

    #[test]
    fn reject_invalid_layout() {
        let geom = Geometries {
            xy: &[1., 2.],
            vertices: &[0, 4],
            rings: &[0, 1],
            parts: &[0, 1],
        };
        assert!(geom.validate().is_err());
    }
}
