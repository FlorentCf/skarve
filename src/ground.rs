//! How large pixels are on the ground.
//!
//! A pixel of a raster in degrees gets narrower towards the poles, and a map enlarges some places
//! more than others: Web Mercator shows Oslo four times as large as a city of the same size at the
//! equator. So the areas here are those on the ellipsoid of the CRS, in square meters.
use crate::{
    model::{Grid, check_cancel},
    proj_native::authority_and_code,
    projection::{Projection, geographic, title},
    vectors::wide_vectors,
};
use anyhow::{Context, Result, ensure};
use geo::Coord;
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError, atomic::AtomicBool},
};

type Point = Coord<f64>;

/// A map is divided into blocks of so many columns and rows, counted from the corner of the raster.
/// So the area of a pixel does not depend on the order in which a raster is read, or on how it is
/// stored.
const BLOCK: usize = 1024;
/// What was found out about blocks is kept until it has more numbers than this.
const KEPT: usize = 1 << 18;
/// The scale of a map is looked at in so many places along each side of a block.
const NODES: usize = 8;
/// Largest error of an area that comes from looking only there, as a share of the area.
const TOLERANCE: f64 = 1e-9;
/// Largest error in a small block. There, more than [`TOLERANCE`] is the noise of the projection.
const NOISE: f64 = 1e-5;
/// Binary digits of an area on a map that are kept, after the first one. The last one is worth up
/// to 4e-9 of the area.
const DIGITS: u32 = 28;
/// Pixels of a block that is not divided further.
const FEW: usize = 64;
/// Longest side in pixels of a block that is empty if its outline is.
const SMALL: usize = 32;
/// Distance to the neighbors of a place that tell the scale there, in radii of the planet. That is
/// 190 m on Earth.
const STEP: f64 = 3e-5;

/// The shape of the Earth, or of another planet.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ellipsoid {
    /// Of the equator, in meters.
    radius: f64,
    /// Square of the eccentricity, which is 0 for a sphere.
    e2: f64,
}

impl Ellipsoid {
    fn new((radius, inverse_flattening): (f64, f64)) -> Self {
        let f = if inverse_flattening == 0. {
            0.
        } else {
            1. / inverse_flattening
        };
        let e2 = f * (2. - f);
        Self { radius, e2 }
    }

    /// The area of a belt that is one degree of longitude wide, from the latitude in its middle and
    /// its height in degrees.
    fn belt(&self, middle: f64, height: f64) -> f64 {
        let (middle, half) = (middle.to_radians(), (height / 2.).to_radians());
        let (s, n) = ((middle - half).sin(), (middle + half).sin());
        // The same as n - s, but also exact if the belt is narrow.
        let step = 2. * half.sin() * middle.cos();
        let e = self.e2.sqrt();
        let first =
            step * (1. + self.e2 * s * n) / ((1. - self.e2 * s * s) * (1. - self.e2 * n * n));
        let second = step / (1. - self.e2 * s * n);
        let second = if e > 0. {
            (e * second).atanh() / e
        } else {
            second
        };
        let polar_squared = self.radius * self.radius * (1. - self.e2);
        1_f64.to_radians() * polar_squared * (first + second) / 2.
    }

    /// The area of a square degree at a latitude.
    fn square_degree(&self, latitude: f64) -> f64 {
        let (sin, cos) = latitude.to_radians().sin_cos();
        let side = 1_f64.to_radians() * self.radius / (1. - self.e2 * sin * sin);
        side * side * (1. - self.e2) * cos
    }

    /// A place in meters from the center of the planet.
    fn place(&self, p: Point) -> [f64; 3] {
        let (sin, cos) = p.y.to_radians().sin_cos();
        let (east, along) = p.x.to_radians().sin_cos();
        let radius = self.radius / (1. - self.e2 * sin * sin).sqrt();
        [
            radius * cos * along,
            radius * cos * east,
            radius * (1. - self.e2) * sin,
        ]
    }
}

/// The ellipsoid of a CRS with longitudes and latitudes.
fn ellipsoid(crs: &str) -> Result<Ellipsoid> {
    let crs = crs.trim();
    let axes = if let Some((authority, code)) = authority_and_code(crs) {
        let code = match code.to_ascii_uppercase().as_str() {
            "CRS84" | "CRS84H" | "84" => Some(4326),
            "CRS83" | "83" => Some(4269),
            "CRS27" | "27" => Some(4267),
            code if authority.eq_ignore_ascii_case("EPSG") => code.parse().ok(),
            _ => None,
        };
        code.and_then(crate::ellipsoids::ellipsoid)
    } else if crs.starts_with('{') {
        serde_json::from_str(crs)
            .ok()
            .and_then(|crs| projjson_axes(&crs))
    } else if crs.contains("+proj=") {
        proj_axes(crs)
    } else {
        wkt_axes(crs)
    };
    let shape = axes.filter(|&(radius, inverse)| {
        radius.is_finite() && radius > 0. && (inverse == 0. || inverse > 1.)
    });
    let shape =
        shape.with_context(|| format!("the CRS {} does not name its ellipsoid", title(crs)))?;
    Ok(Ellipsoid::new(shape))
}

/// Radius of the equator in meters and inverse flattening in WKT.
fn wkt_axes(wkt: &str) -> Option<(f64, f64)> {
    // Without names, which are in quotes and can hold any words.
    let text: String = wkt.split('"').step_by(2).collect();
    let text = text.to_ascii_uppercase();
    let words = ["SPHEROID", "ELLIPSOID"].iter();
    let start = words.filter_map(|word| Some(text.find(word)? + word.len()));
    let mut parts = text[start.min()?..].split(['[', '(', ',', ']', ')']);
    let mut next = || {
        let part = parts.find(|part| !part.trim().is_empty())?;
        part.trim().parse::<f64>().ok()
    };
    Some((next()?, next()?))
}

fn projjson_axes(crs: &Value) -> Option<(f64, f64)> {
    let number = |v: &Value| {
        let unit = &v["unit"]["conversion_factor"];
        v.as_f64()
            .or_else(|| Some(v["value"].as_f64()? * unit.as_f64().unwrap_or(1.)))
    };
    let found = &crs["ellipsoid"];
    if found.is_object() {
        if let Some(radius) = number(&found["radius"]) {
            return Some((radius, 0.));
        }
        let radius = number(&found["semi_major_axis"])?;
        let inverse = number(&found["inverse_flattening"]).or_else(|| {
            let polar = number(&found["semi_minor_axis"])?;
            Some(inverse_flattening(radius, polar))
        });
        return Some((radius, inverse?));
    }
    let names = [
        "datum",
        "datum_ensemble",
        "base_crs",
        "source_crs",
        "components",
    ];
    let mut inner = names.iter().map(|name| &crs[*name]);
    inner.find_map(|inner| match inner {
        Value::Array(parts) => parts.iter().find_map(projjson_axes),
        Value::Object(_) => projjson_axes(inner),
        _ => None,
    })
}

fn proj_axes(definition: &str) -> Option<(f64, f64)> {
    let value = |key: &str| {
        let mut words = definition.split_whitespace();
        words.find_map(|word| word.strip_prefix(key))
    };
    let number = |key: &str| value(key)?.parse::<f64>().ok();
    if let Some(radius) = number("+R=") {
        return Some((radius, 0.));
    }
    if let Some(radius) = number("+a=") {
        let polar = number("+b=").map(|polar| inverse_flattening(radius, polar));
        let given = number("+rf=").or(number("+f=").map(|f| if f == 0. { 0. } else { 1. / f }));
        return Some((radius, given.or(polar).unwrap_or(0.)));
    }
    let code = match (value("+datum="), value("+ellps=")) {
        (Some("NAD83"), _) | (_, Some("GRS80")) => 4269,
        (Some("NAD27"), _) | (_, Some("clrk66")) => 4267,
        (Some("WGS84"), _) | (_, Some("WGS84")) | (None, None) => 4326,
        _ => return None,
    };
    crate::ellipsoids::ellipsoid(code)
}

fn inverse_flattening(radius: f64, polar: f64) -> f64 {
    if radius == polar {
        0.
    } else {
        radius / (radius - polar)
    }
}

/// Computes the areas of pixels. Every thread needs its own.
struct Meter {
    grid: Grid,
    ellipsoid: Ellipsoid,
    way: Way,
    /// For the points that are looked at, to use the memory again.
    points: Vec<Point>,
    /// What was found last at some places on a map.
    looks: Vec<Look>,
    /// The means of each polynomial over the columns of the last block.
    means: [Vec<f64>; NODES],
    /// What is known about blocks from one column and row to before another one, and how many
    /// numbers that is.
    known: HashMap<[usize; 4], Known>,
    kept: usize,
}

/// What is known about the pixels of a block.
enum Known {
    /// A surface through a few places tells their areas.
    Surface(Box<Surface>),
    /// The area of each one.
    Each(Vec<f64>),
    /// They show no place on the ground.
    Nothing,
    /// The blocks in it have to be looked at one by one.
    Divided(Vec<[usize; 4]>),
}

/// What a map shows at one place.
struct Look {
    /// In meters from the center of the planet. NaN if the map shows nothing.
    here: [f64; 3],
    /// The way on the ground from one pixel to the next one in the row, and in the column.
    across: [f64; 3],
    down: [f64; 3],
}

enum Way {
    /// The raster is in degrees, and all pixels of a row have the same latitude.
    Rows,
    /// The raster is in degrees and rotated.
    Degrees,
    /// The raster is a map.
    Map(Map),
}

struct Map {
    /// The way from the map to longitudes and latitudes, and the other way round.
    back: Projection,
    forth: Projection,
    /// Distance to the neighbors that are looked at along a row and a column, in pixels.
    steps: [f64; 2],
}

impl Meter {
    fn new(grid: &Grid) -> Result<Self> {
        ensure!(
            grid.crs != crate::source::LOCAL_CRS,
            "the raster does not say its CRS, so the area of its pixels on the ground is not \
             known; pass the CRS"
        );
        let unknown = || {
            let crs = &grid.crs;
            format!(
                "the area of pixels on the ground is not known for the CRS {}",
                title(crs)
            )
        };
        let degrees = geographic(&grid.crs).with_context(unknown)?;
        let ellipsoid = ellipsoid(&degrees).with_context(unknown)?;
        let mut meter = Self {
            grid: grid.clone(),
            ellipsoid,
            way: Way::Degrees,
            points: Vec::new(),
            looks: Vec::new(),
            means: Default::default(),
            known: HashMap::new(),
            kept: 0,
        };
        let way = |from: &str, to: &str| Projection::new(from, to).with_context(unknown);
        let (Some(back), Some(forth)) = (way(&grid.crs, &degrees)?, way(&degrees, &grid.crs)?)
        else {
            let [_, _, b, _, d, _] = grid.transform;
            if b == 0. && d == 0. {
                meter.way = Way::Rows;
            }
            return Ok(meter);
        };
        let steps = [1.; 2];
        meter.way = Way::Map(Map { back, forth, steps });
        // One pixel is a good step to find out how large a pixel is.
        let (width, height) = (grid.width as f64, grid.height as f64);
        let places = [0.5, 0.25, 0.75, 0.02, 0.98].map(|part| part * width);
        let places = places.into_iter().flat_map(|x| {
            [0.5, 0.25, 0.75, 0.02, 0.98].map(|part| Coord {
                x,
                y: part * height,
            })
        });
        let places: Vec<Point> = places.collect();
        meter.look(&places, false)?;
        let sides = |look: &Look| [look.across, look.down].map(length);
        let known = |side: &[f64; 2]| side.iter().all(|v| v.is_finite() && *v > 0.);
        let side = meter.looks.iter().map(sides).find(known);
        if let (Some(side), Way::Map(map)) = (side, &mut meter.way) {
            map.steps = side.map(|side| STEP * ellipsoid.radius / side);
        }
        Ok(meter)
    }

    /// Look at some places on a map, which are in pixels from the corner of the raster.
    ///
    /// With more neighbors of each place, the error is only about 1e-11 instead of 1e-9.
    fn look(&mut self, places: &[Point], more_neighbors: bool) -> Result<()> {
        let Way::Map(map) = &mut self.way else {
            unreachable!("only maps are looked at")
        };
        let on_map = map.shows(&self.grid, places)?;
        let [dx, dy] = map.steps;
        let steps = [-1., 1., -2., 2.];
        let steps = &steps[..if more_neighbors { 4 } else { 2 }];
        self.points.clear();
        for (p, _) in places.iter().zip(&on_map).filter(|(_, on_map)| **on_map) {
            let across = steps.iter().map(|step| (step * dx, 0.));
            let down = steps.iter().map(|step| (0., step * dy));
            let near = std::iter::once((0., 0.)).chain(across).chain(down);
            let near = near.map(|(x, y)| self.grid.pixel_to_world(p.x + x, p.y + y));
            self.points.extend(near.map(Point::from));
        }
        map.back.apply(&mut self.points)?;
        self.looks.clear();
        let mut near = self.points.chunks_exact(1 + 2 * steps.len());
        self.looks.extend(on_map.into_iter().map(|on_map| {
            let Some(near) = on_map.then(|| near.next()).flatten() else {
                return Look {
                    here: [f64::NAN; 3],
                    across: [f64::NAN; 3],
                    down: [f64::NAN; 3],
                };
            };
            let (here, near) = near.split_at(1);
            let here = self.ellipsoid.place(here[0]);
            let (across, down) = near.split_at(steps.len());
            let [across, down] = [across, down].map(|near| {
                let near = near.iter().map(|p| self.ellipsoid.place(*p));
                side(here, &near.collect::<Vec<_>>())
            });
            Look {
                here,
                across: across.map(|v| v / dx),
                down: down.map(|v| v / dy),
            }
        }));
        Ok(())
    }

    /// Whether there is no gap in a map between the nodes of a block, which were looked at last.
    /// They are as far from each other on the ground then as the pixels between them are wide.
    fn has_no_gap(&self, places: &[Point]) -> bool {
        if !matches!(self.way, Way::Map(..)) {
            return true;
        }
        let reaches = |i: usize, j: usize| {
            let (one, other) = (&self.looks[i], &self.looks[j]);
            let pixels = places[j] - places[i];
            let way = [0, 1, 2].map(|k| {
                (one.across[k] + other.across[k]) / 2. * pixels.x
                    + (one.down[k] + other.down[k]) / 2. * pixels.y
            });
            let missing = [0, 1, 2].map(|k| other.here[k] - one.here[k] - way[k]);
            length(missing) <= 1e-3 * length(way)
        };
        (0..NODES * NODES).all(|i| {
            (i % NODES + 1 == NODES || reaches(i, i + 1))
                && (i / NODES + 1 == NODES || reaches(i, i + NODES))
        })
    }

    /// The area of a pixel if it were at each of some places, which are in pixels from the corner
    /// of the raster. NaN if there is nothing. See [`look`](Self::look).
    fn scales(&mut self, places: &[Point], more_neighbors: bool, out: &mut Vec<f64>) -> Result<()> {
        out.clear();
        if let Way::Map(..) = self.way {
            self.look(places, more_neighbors)?;
            out.extend(self.looks.iter().map(|look| {
                let ([a, b, c], [d, e, f]) = (look.across, look.down);
                length([b * f - c * e, c * d - a * f, a * e - b * d])
            }));
            return Ok(());
        }
        let pixel = self.grid.determinant().abs();
        out.extend(places.iter().map(|p| {
            let (_, latitude) = self.grid.pixel_to_world(p.x, p.y);
            if latitude.abs() <= 90. {
                pixel * self.ellipsoid.square_degree(latitude)
            } else {
                f64::NAN
            }
        }));
        Ok(())
    }

    /// Which of some places are on the map or the globe.
    fn are_shown(&mut self, places: &[Point]) -> Result<Vec<bool>> {
        if let Way::Map(map) = &mut self.way {
            return map.shows(&self.grid, places);
        }
        let on_globe = |p: &Point| self.grid.pixel_to_world(p.x, p.y).1.abs() <= 90.;
        Ok(places.iter().map(on_globe).collect())
    }

    /// Write the area of some pixels in a window `[x, y, width, height]` to `out`, which has room
    /// for all of them, row by row. A pixel that is partly on the globe or on the map has the area
    /// that it would have if all of it were, so that a covered part of it can be told by its share.
    /// NaN if there is nothing.
    ///
    /// Wanted are those from one column and row to before another one, `[x0, y0, x1, y1]`, counted
    /// from the corner of the window. What a pixel gets does not depend on either.
    fn measure(
        &mut self,
        [x, y, width, _]: [usize; 4],
        wanted: [usize; 4],
        out: &mut [f64],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let [first, top, last, bottom] = wanted;
        if first >= last || top >= bottom {
            return Ok(());
        }
        if let Way::Rows = self.way {
            for row in top..bottom {
                out[row * width..][first..last].fill(self.area_in_row(y + row));
            }
            return Ok(());
        }
        if self.kept > KEPT {
            self.known.clear();
            self.kept = 0;
        }
        let (columns, rows) = (x + first..x + last, y + top..y + bottom);
        let blocks = |first: usize, last: usize, size: usize| {
            let all = first / BLOCK..=(last - 1) / BLOCK;
            all.map(move |i| [i * BLOCK, ((i + 1) * BLOCK).min(size)])
        };
        let mut left = Vec::new();
        for [y0, y1] in blocks(rows.start, rows.end, self.grid.height) {
            let across = blocks(columns.start, columns.end, self.grid.width);
            left.extend(across.map(|[x0, x1]| [x0, y0, x1, y1]));
        }
        while let Some(block) = left.pop() {
            check_cancel(cancel)?;
            let [x0, y0, x1, y1] = block;
            let columns = x0.max(columns.start)..x1.min(columns.end);
            let rows = y0.max(rows.start)..y1.min(rows.end);
            if columns.is_empty() || rows.is_empty() {
                continue;
            }
            if !self.known.contains_key(&block) {
                let known = self.find_out(block)?;
                self.kept += 16
                    + match &known {
                        Known::Surface(_) => NODES * NODES,
                        Known::Each(areas) => areas.len(),
                        Known::Nothing => 0,
                        Known::Divided(parts) => 4 * parts.len(),
                    };
                self.known.insert(block, known);
            }
            let known = &self.known[&block];
            if let Known::Divided(parts) = known {
                left.extend_from_slice(parts);
                continue;
            }
            // The columns, counted from the first one of the block.
            let part = columns.start - x0..columns.end - x0;
            if let Known::Surface(_) = known
                && self.means[0].len() != x1 - x0
            {
                chebyshev_means(x1 - x0, &mut self.means);
            }
            for row in rows {
                let out = &mut out[(row - y) * width + columns.start - x..][..part.len()];
                match known {
                    Known::Surface(surface) => {
                        let row = chebyshev_mean(row - y0, y1 - y0);
                        let columns = self.means.each_ref().map(|means| &means[part.clone()]);
                        surface.write_row(&row, columns, out);
                    }
                    Known::Each(areas) => {
                        let areas = &areas[(row - y0) * (x1 - x0)..][part.clone()];
                        out.copy_from_slice(areas);
                    }
                    Known::Nothing | Known::Divided(_) => out.fill(f64::NAN),
                }
            }
        }
        Ok(())
    }

    /// Look at a block of a map.
    fn find_out(&mut self, block: [usize; 4]) -> Result<Known> {
        let [x0, y0, x1, y1] = block;
        let (columns, rows) = (x1 - x0, y1 - y0);
        if columns * rows <= FEW {
            let mut areas = self.measure_each(block)?;
            areas.iter_mut().for_each(|area| *area = rounded(*area));
            return Ok(Known::Each(areas));
        }
        let node = |i: usize, first: usize, last: usize| {
            first as f64 + (last - first) as f64 * (chebyshev_node(i) + 1.) / 2.
        };
        let places = (0..NODES * NODES).map(|i| Coord {
            x: node(i % NODES, x0, x1),
            y: node(i / NODES, y0, y1),
        });
        let places: Vec<Point> = places.collect();
        let mut scales = Vec::new();
        self.scales(&places, true, &mut scales)?;
        let nothing = columns.max(rows) <= SMALL && scales.iter().all(|v| v.is_nan());
        if nothing && !self.are_shown(&outline(block))?.contains(&true) {
            return Ok(Known::Nothing);
        }
        let surface = Surface::through(&scales, self.extent(block));
        if let Some(surface) = surface.filter(|_| self.has_no_gap(&places)) {
            return Ok(Known::Surface(Box::new(surface)));
        }
        // Divide what is not much shorter than the other side.
        let halves = |first: usize, last: usize, other: usize| {
            let middle = first.midpoint(last);
            let divide = (last - first) * 2 > other && last - first > 1;
            let halves = [[first, middle], [middle, last]];
            if divide {
                halves.to_vec()
            } else {
                vec![[first, last]]
            }
        };
        let down = halves(y0, y1, columns).into_iter();
        let parts = down.flat_map(|[y0, y1]| {
            let across = halves(x0, x1, rows).into_iter();
            across.map(move |[x0, x1]| [x0, y0, x1, y1])
        });
        Ok(Known::Divided(parts.collect()))
    }

    /// The area of a pixel in a row, if the raster is in degrees.
    fn area_in_row(&self, row: usize) -> f64 {
        let [_, width, _, top, _, height] = self.grid.transform;
        let (middle, height) = (top + height * (row as f64 + 0.5), height.abs());
        let half = height / 2.;
        let belt = if middle.abs() + half <= 90. {
            self.ellipsoid.belt(middle, height)
        } else {
            let [south, north] = [middle - half, middle + half].map(|v| v.clamp(-90., 90.));
            let on_globe = (north - south) / height;
            self.ellipsoid.belt((south + north) / 2., north - south) / on_globe
        };
        width.abs() * belt
    }

    /// The area of each pixel in a small block.
    fn measure_each(&mut self, block: [usize; 4]) -> Result<Vec<f64>> {
        let [x0, y0, x1, y1] = block;
        let columns = x1 - x0;
        let corner = |pixel: usize| Coord {
            x: (x0 + pixel % columns) as f64,
            y: (y0 + pixel / columns) as f64,
        };
        let pixels = 0..columns * (y1 - y0);
        let (mut places, mut scales) = (Vec::new(), Vec::new());
        // The mean of four places is the mean of the pixel if the scale hardly changes in it.
        let [a, b] = [0.5 - 0.5 / 3_f64.sqrt(), 0.5 + 0.5 / 3_f64.sqrt()];
        let four = [(a, a), (b, a), (a, b), (b, b)].map(Point::from);
        places.extend(pixels.clone().flat_map(|i| four.map(|p| corner(i) + p)));
        self.scales(&places, false, &mut scales)?;
        let (mut rest, mut empty) = (Vec::new(), Vec::new());
        let mut found = Vec::with_capacity(pixels.len());
        for (pixel, scales) in scales.chunks_exact(4).enumerate() {
            let mean = scales.iter().sum::<f64>() / 4.;
            if scales.iter().all(|v| v.is_nan()) {
                empty.push(pixel);
            } else if !scales.iter().all(|v| (v - mean).abs() <= 0.01 * mean) {
                // Also if one of them is NaN.
                rest.push(pixel);
            }
            found.push(mean);
        }
        // A small part of these can be on the map all the same.
        let sides = outline([0, 0, 1, 1]);
        places.clear();
        places.extend((empty.iter()).flat_map(|&i| sides.iter().map(move |&p| corner(i) + p)));
        let shown = self.are_shown(&places)?;
        let shown = empty.iter().zip(shown.chunks_exact(sides.len()));
        rest.extend(
            shown
                .filter(|(_, shown)| shown.contains(&true))
                .map(|(&i, _)| i),
        );
        if rest.is_empty() {
            return Ok(found);
        }
        // For the others, places from side to side, of which only some may exist. Their weights
        // are those of Simpson's rule.
        const STEPS: usize = 8;
        let steps = || (0..=STEPS).map(|i| i as f64 / STEPS as f64);
        let grid: Vec<Point> = steps()
            .flat_map(|y| steps().map(move |x| Coord { x, y }))
            .collect();
        let weight = |i: usize| match i {
            0 | STEPS => 1.,
            i if i % 2 == 1 => 4.,
            _ => 2.,
        };
        places.clear();
        places.extend(
            rest.iter()
                .flat_map(|&i| grid.iter().map(move |&p| corner(i) + p)),
        );
        self.scales(&places, false, &mut scales)?;
        for (&pixel, scales) in rest.iter().zip(scales.chunks_exact(grid.len())) {
            let (mut sum, mut weights) = (0., 0.);
            for (i, scale) in scales.iter().enumerate().filter(|s| s.1.is_finite()) {
                let weight = weight(i % (STEPS + 1)) * weight(i / (STEPS + 1));
                sum += scale * weight;
                weights += weight;
            }
            found[pixel] = sum / weights;
        }
        Ok(found)
    }

    /// The longer side of a block, in radii of the planet.
    fn extent(&self, [x0, y0, x1, y1]: [usize; 4]) -> f64 {
        let (columns, rows) = ((x1 - x0) as f64, (y1 - y0) as f64);
        match &self.way {
            Way::Map(map) => (columns / map.steps[0]).max(rows / map.steps[1]) * STEP,
            _ => {
                let [_, a, b, _, d, e] = self.grid.transform;
                let x = a.hypot(d) * columns;
                x.max(b.hypot(e) * rows).to_radians()
            }
        }
    }
}

impl Map {
    /// Which of some places are on the map, and not beyond its edge. There, some projections go
    /// around the Earth once more, so only those places are on the map that the way back and
    /// forth ends at.
    fn shows(&mut self, grid: &Grid, places: &[Point]) -> Result<Vec<bool>> {
        let place = |p: &Point| Point::from(grid.pixel_to_world(p.x, p.y));
        let mut points: Vec<Point> = places.iter().map(place).collect();
        self.back.apply(&mut points)?;
        self.forth.apply(&mut points)?;
        let [_, a, b, _, d, e] = grid.transform;
        let [dx, dy] = self.steps;
        let near = 0.1 * (dx * a.hypot(d)).min(dy * b.hypot(e));
        let is_near = |(p, there): (&Point, &Point)| {
            let way = place(p) - *there;
            way.x.hypot(way.y) <= near
        };
        Ok(places.iter().zip(&points).map(is_near).collect())
    }
}

/// Places on the outline of a block, half a pixel from each other.
fn outline([x0, y0, x1, y1]: [usize; 4]) -> Vec<Point> {
    let steps = |first: usize, last: usize| (2 * first..=2 * last).map(|i| i as f64 / 2.);
    let across = steps(x0, x1).flat_map(|x| [y0, y1].map(|y| Coord { x, y: y as f64 }));
    let down = steps(y0, y1).flat_map(|y| [x0, x1].map(|x| Coord { x: x as f64, y }));
    across.chain(down).collect()
}

fn length([a, b, c]: [f64; 3]) -> f64 {
    a.hypot(b).hypot(c)
}

/// The way to a neighbor on a map, as if the scale here were the same up to there. `near` has the
/// places one step before and after this one, and maybe also those two steps away.
fn side(here: [f64; 3], near: &[[f64; 3]]) -> [f64; 3] {
    let way = |a: [f64; 3], b: [f64; 3]| [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let are_alike = |ways: &[[f64; 3]]| {
        let lengths = ways.iter().map(|way| length(*way));
        let (least, most) = lengths.fold((f64::INFINITY, 0_f64), |(least, most), length| {
            // Unlike `min` and `max`, this keeps NaN.
            let least = if length >= least { least } else { length };
            let most = if length <= most { most } else { length };
            (least, most)
        });
        most - least <= 0.1 * most
    };
    let (before, after) = (near[0], near[1]);
    let (first, second) = (way(before, here), way(here, after));
    if let &[_, _, far_before, far_after] = near
        && are_alike(&[
            way(far_before, before),
            first,
            second,
            way(after, far_after),
        ])
    {
        // Exact if the places lie on a curve of up to the fourth degree.
        let (one, two) = (way(before, after), way(far_before, far_after));
        return [0, 1, 2].map(|i| (8. * one[i] - two[i]) / 12.);
    }
    let (one, other) = (length(first), length(second));
    if are_alike(&[first, second]) {
        [0, 1, 2].map(|i| (first[i] + second[i]) / 2.)
    } else if one < other || other.is_nan() {
        // Where the map ends or has a gap, only one of them is near.
        first
    } else {
        second
    }
}

/// Leave out the last digits, which are the noise of the projection. So the pixels of maps that
/// do not change areas have the same area, and sums do not depend on the order of the pixels.
#[inline(always)]
fn rounded(area: f64) -> f64 {
    const LEFT_OUT: u64 = 1 << (f64::MANTISSA_DIGITS - 1 - DIGITS);
    f64::from_bits((area.to_bits() + LEFT_OUT / 2) & !(LEFT_OUT - 1))
}

/// The place of a node between -1 and 1.
fn chebyshev_node(i: usize) -> f64 {
    -(std::f64::consts::PI * (i as f64 + 0.5) / NODES as f64).cos()
}

/// The first Chebyshev polynomials at a place between -1 and 1.
fn chebyshev(t: f64) -> [f64; NODES] {
    let mut out = [1.; NODES];
    out[1] = t;
    for i in 2..NODES {
        out[i] = 2. * t * out[i - 1] - out[i - 2];
    }
    out
}

/// The mean of each polynomial over one of `count` pixels between -1 and 1.
fn chebyshev_mean(pixel: usize, count: usize) -> [f64; NODES] {
    let half = 1. / count as f64;
    let center = (2 * pixel + 1) as f64 * half - 1.;
    let near = half / 3_f64.sqrt();
    let (a, b) = (chebyshev(center - near), chebyshev(center + near));
    std::array::from_fn(|i| (a[i] + b[i]) / 2.)
}

/// The mean of each polynomial over all of `count` pixels.
fn chebyshev_means(count: usize, out: &mut [Vec<f64>; NODES]) {
    out.iter_mut().for_each(Vec::clear);
    for pixel in 0..count {
        for (out, mean) in out.iter_mut().zip(chebyshev_mean(pixel, count)) {
            out.push(mean);
        }
    }
}

/// A smooth surface through the nodes of a block.
struct Surface {
    /// The factor of each product of two polynomials: first for the rows, then for the columns.
    factors: [[f64; NODES]; NODES],
    /// Those from here on are 0.
    rows: usize,
    columns: usize,
}

impl Surface {
    /// `None` if the nodes are too far apart to tell what is between them. `size` is that of the
    /// block in radii of the planet.
    fn through(values: &[f64], size: f64) -> Option<Self> {
        if !values.iter().all(|v| v.is_finite()) {
            return None;
        }
        let nodes: [[f64; NODES]; NODES] = std::array::from_fn(|i| chebyshev(chebyshev_node(i)));
        let fit = |value: &dyn Fn(usize) -> f64| -> [f64; NODES] {
            std::array::from_fn(|i| {
                let sum: f64 = (0..NODES).map(|k| value(k) * nodes[k][i]).sum();
                sum * if i == 0 { 1. } else { 2. } / NODES as f64
            })
        };
        let along: [[f64; NODES]; NODES] = std::array::from_fn(|j| fit(&|i| values[j * NODES + i]));
        let mut factors = [[0.; NODES]; NODES];
        for column in 0..NODES {
            let down = fit(&|j| along[j][column]);
            for (row, factor) in down.into_iter().enumerate() {
                factors[row][column] = factor;
            }
        }
        // The factors get smaller and smaller, if the nodes are close enough to each other.
        let limit = factors[0][0].abs();
        let most = |row: usize, column: usize| {
            let rest = factors.iter().enumerate().flat_map(|(j, factors)| {
                let first = if j >= row { 0 } else { column };
                &factors[first..]
            });
            rest.fold(0_f64, |most, v| most.max(v.abs()))
        };
        let error = most(NODES - 2, NODES - 2);
        let allowed = if size < 0.01 { NOISE } else { TOLERANCE };
        if error > allowed * limit {
            return None;
        }
        let small = error.max(TOLERANCE / 10. * limit);
        let mut surface = Self {
            factors,
            rows: NODES,
            columns: NODES,
        };
        while surface.rows > 1 && most(surface.rows - 1, NODES) <= small {
            surface.rows -= 1;
        }
        while surface.columns > 1 && most(NODES, surface.columns - 1) <= small {
            surface.columns -= 1;
        }
        Some(surface)
    }

    /// Write the mean over each pixel of a row. Given are the means of the polynomials over that
    /// row, and those over each column.
    fn write_row(&self, row: &[f64; NODES], columns: [&[f64]; NODES], out: &mut [f64]) {
        let along: [f64; NODES] = std::array::from_fn(|column| {
            let factors = self.factors[..self.rows].iter();
            factors.zip(row).map(|(f, row)| f[column] * row).sum()
        });
        match self.columns {
            1 => out.fill(rounded(along[0])),
            2..=4 => add_up_4(&along, columns, out),
            _ => add_up_8(&along, columns, out),
        }
    }
}

wide_vectors! {
    /// The sum of the first four products for each pixel.
    fn add_up_4(factors: &[f64; NODES], columns: [&[f64]; NODES], out: &mut [f64]) {
        add_up::<4>(factors, columns, out);
    }
}

wide_vectors! {
    /// The sum of all products for each pixel.
    fn add_up_8(factors: &[f64; NODES], columns: [&[f64]; NODES], out: &mut [f64]) {
        add_up::<NODES>(factors, columns, out);
    }
}

#[inline(always)]
fn add_up<const COUNT: usize>(factors: &[f64; NODES], columns: [&[f64]; NODES], out: &mut [f64]) {
    let columns: [&[f64]; COUNT] = std::array::from_fn(|i| &columns[i][..out.len()]);
    for (i, out) in out.iter_mut().enumerate() {
        // The first polynomial is 1 everywhere.
        *out = rounded((1..COUNT).fold(factors[0], |sum, k| sum + factors[k] * columns[k][i]));
    }
}

/// The areas of the pixels of a raster, for any number of threads.
pub(crate) struct PixelAreas {
    grid: Grid,
    /// Those that no thread uses at the moment.
    free: Mutex<Vec<Areas>>,
}

/// The areas of the pixels in a window.
struct Areas {
    meter: Meter,
    values: Vec<f64>,
}

impl PixelAreas {
    pub fn new(grid: &Grid) -> Result<Self> {
        let first = Areas {
            meter: Meter::new(grid)?,
            values: Vec::new(),
        };
        Ok(Self {
            grid: grid.clone(),
            free: Mutex::new(vec![first]),
        })
    }

    /// Pass the area of each pixel in a window `[x, y, width, height]` to `use_them`, row by row.
    /// It is NaN if a pixel shows no place on the ground. Only the areas of the wanted pixels are
    /// there: those from one column and row to before another one, `[x0, y0, x1, y1]`, counted from
    /// the corner of the window.
    pub fn with<T>(
        &self,
        window: [usize; 4],
        wanted: [usize; 4],
        cancel: &AtomicBool,
        use_them: impl FnOnce(&[f64]) -> Result<T>,
    ) -> Result<T> {
        let free = || self.free.lock().unwrap_or_else(PoisonError::into_inner);
        let known = free().pop();
        let mut areas = match known {
            Some(areas) => areas,
            None => Areas {
                meter: Meter::new(&self.grid)?,
                values: Vec::new(),
            },
        };
        let Areas { meter, values } = &mut areas;
        if cfg!(debug_assertions) {
            // Nobody may look at the others.
            values.clear();
        }
        values.resize(window[2] * window[3], f64::INFINITY);
        meter.measure(window, wanted, values, cancel)?;
        let done = use_them(values);
        free().push(areas);
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(left: f64, top: f64, pixel: [f64; 2], size: [usize; 2], crs: &str) -> Grid {
        Grid {
            width: size[0],
            height: size[1],
            transform: [left, pixel[0], 0., top, 0., -pixel[1]],
            crs: crs.into(),
        }
    }

    const WGS84: (f64, f64) = (6_378_137., 298.257_223_563);

    /// The areas of all pixels.
    fn areas(grid: &Grid) -> Vec<f64> {
        let areas = PixelAreas::new(grid).unwrap();
        let find = |window: [usize; 4], wanted| {
            let all = |areas: &[f64]| Ok(areas.to_vec());
            let cancel = AtomicBool::new(false);
            areas.with(window, wanted, &cancel, all).unwrap()
        };
        let (width, height) = (grid.width, grid.height);
        let whole = find([0, 0, width, height], [0, 0, width, height]);
        // Each part of the raster is the same as in the whole.
        for (window, wanted) in [
            (
                [0, 0, width, height],
                [width / 5, height / 3, width / 2, height * 2 / 3],
            ),
            (
                [width / 3, height / 4, width / 2, height / 2],
                [0, 0, width / 2, height / 2],
            ),
            ([width - 1, 0, 1, height], [0, 0, 1, height]),
        ] {
            let part = find(window, wanted);
            let ([x, y, columns, _], [x0, y0, x1, y1]) = (window, wanted);
            for row in y0..y1 {
                let found = &part[row * columns..][x0..x1];
                let expected = &whole[(y + row) * width + x..][x0..x1];
                let bits = |areas: &[f64]| areas.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
                assert_eq!(bits(found), bits(expected), "{window:?} {}", grid.crs);
            }
        }
        whole
    }

    fn assert_close(found: f64, expected: f64, tolerance: f64) {
        let error = found / expected - 1.;
        assert!(error.abs() <= tolerance, "{found} {expected} {error:e}");
    }

    /// Square kilometers of the whole Earth.
    const EARTH: f64 = 510_065_621.724;

    #[test]
    fn pixels_in_degrees_add_up_to_the_globe() {
        for (pixel, crs) in [(1., "EPSG:4326"), (0.25, "OGC:CRS84"), (45., "EPSG:4326")] {
            let size = [(360. / pixel) as usize, (180. / pixel) as usize];
            let globe = grid(-180., 90., [pixel; 2], size, crs);
            let total: f64 = areas(&globe).iter().sum();
            assert_close(total * 1e-6, EARTH, 1e-11);
        }
        // Many climate models have a row of pixels around each pole, of which half is beyond it.
        let climate = grid(-1.25, 91.25, [2.5; 2], [144, 73], "EPSG:4326");
        let rows: Vec<f64> = areas(&climate)
            .chunks(144)
            .map(|row| row.iter().sum())
            .collect();
        let total = rows[1..72].iter().sum::<f64>() + (rows[0] + rows[72]) / 2.;
        assert_close(total * 1e-6, EARTH, 1e-11);
        // A sphere, and rows from south to north.
        let sphere = "GEOGCS[\"Moon\",DATUM[\"Moon\",SPHEROID[\"Moon\",1737400,0]],\
                      PRIMEM[\"Greenwich\",0],UNIT[\"degree\",0.0174532925199433]]";
        let moon = grid(0., -90., [10., -10.], [36, 18], sphere);
        let expected = 4. * std::f64::consts::PI * 1_737_400_f64.powi(2);
        assert_close(areas(&moon).iter().sum(), expected, 1e-13);
        // A tiny pixel has the area that the formula for its center gives.
        let tiny = grid(7., 47., [1e-7; 2], [2, 2], "EPSG:4326");
        let expected = Ellipsoid::new(WGS84).square_degree(47.) * 1e-14;
        assert_close(areas(&tiny)[0], expected, 1e-8);
    }

    #[test]
    fn a_rotated_raster_in_degrees_has_the_same_areas() {
        // Turned by 90 degrees, so that rows are columns.
        let plain = grid(0., 90., [5., 5.], [72, 36], "EPSG:4326");
        let turned = Grid {
            width: 36,
            height: 72,
            transform: [0., 0., 5., 90., -5., 0.],
            crs: plain.crs.clone(),
        };
        let (plain, turned) = (areas(&plain), areas(&turned));
        for (i, area) in turned.iter().enumerate() {
            assert_close(*area, plain[i % 36 * 72], 1e-6);
        }
    }

    #[test]
    fn a_map_does_not_change_areas_on_the_ground() {
        // UTM reduces lengths on the central meridian to 0.9996.
        let utm = grid(500_000. - 5., 6_000_000., [10.; 2], [1, 300], "EPSG:32631");
        for area in areas(&utm) {
            assert_close(area, 100. / 0.9996_f64.powi(2), 1e-9);
        }
        // On Web Mercator, each row of pixels lies between two latitudes.
        let radius = WGS84.0;
        let latitude = |y: f64| (y / radius).sinh().atan().to_degrees();
        for pixel in [10., 40_000.] {
            let web = grid(-19e6, 19e6, [pixel; 2], [900, 900], "EPSG:3857");
            let ellipsoid = Ellipsoid::new(WGS84);
            for (row, areas) in areas(&web).chunks(900).enumerate() {
                let top = 19e6 - row as f64 * pixel;
                let width = (pixel / radius).to_degrees();
                let (south, north) = (latitude(top - pixel), latitude(top));
                let expected = width * ellipsoid.belt((south + north) / 2., north - south);
                for area in [areas[0], areas[450], areas[899]] {
                    // A row of 40 km is so high that the scale is not the same within a pixel.
                    assert_close(area, expected, 2e-8);
                }
            }
        }
        // The same places on two maps.
        let zones = [("EPSG:32631", 166_021.), ("EPSG:32632", 833_979.)];
        let [one, _] = zones.map(|(crs, x)| areas(&grid(x, 1000., [1000.; 2], [1, 1], crs))[0]);
        let ellipsoid = Ellipsoid::new(WGS84);
        let known = ellipsoid.square_degree(0.0045);
        assert!(
            one < 1e6 && one > 0.997e6 && known > 1.2e10,
            "{one} {known}"
        );
    }

    #[cfg(feature = "gdal")]
    #[test]
    fn equal_area_maps_have_pixels_of_equal_area() {
        for (crs, left, top) in [
            ("EPSG:3035", 2_600_000., 5_400_000.),
            ("EPSG:5070", -2_300_000., 3_100_000.),
            ("EPSG:6933", -17_000_000., 7_000_000.),
        ] {
            let map = grid(left, top, [10_000.; 2], [400, 300], crs);
            // Not even the last digit is noise.
            assert!(areas(&map).iter().all(|area| *area == 1e8), "{crs}");
        }
        // US survey feet, and longitudes from Paris in grads.
        let feet = grid(2_000_000., 700_000., [1000.; 2], [30, 30], "EPSG:2263");
        let foot = 1200. / 3937.;
        assert_close(areas(&feet)[0], 1e6 * foot * foot, 1e-3);
        let paris = grid(600_000., 2_200_000., [1000.; 2], [30, 30], "EPSG:27572");
        assert_close(areas(&paris)[0], 1e6, 1e-3);
        // Maps of the world with empty corners, gaps, or a pole in the middle.
        for (crs, half) in [
            ("+proj=moll +R=6371000 +units=m", [18_100_000., 9_100_000.]),
            ("+proj=igh +R=6371000 +units=m", [20_100_000., 8_700_000.]),
            (
                "+proj=sinu +R=6371007.181 +units=m",
                [20_100_000., 10_100_000.],
            ),
            ("EPSG:3408", [9_100_000., 9_100_000.]),
        ] {
            let size = half.map(|half| (half / 50_000.) as usize);
            let map = grid(-half[0], half[1], [100_000.; 2], size, crs);
            let areas = areas(&map);
            let known = areas.iter().filter(|area| area.is_finite()).count() as f64;
            let total: f64 = areas.iter().filter(|area| area.is_finite()).sum();
            // All pixels have the same area.
            assert_close(total, known * 1e10, 1e-5);
            assert!(known > 0.6 * areas.len() as f64, "{crs}: {known}");
        }
    }

    #[test]
    fn an_ellipsoid_is_known_in_any_notation() {
        let wgs84 = Ellipsoid::new(WGS84);
        let wkt2 = r#"GEOGCRS["WGS 84",DATUM["World Geodetic System 1984",
            ELLIPSOID["WGS 84",6378137,298.257223563,LENGTHUNIT["metre",1]]],CS[ellipsoidal,2]]"#;
        let wkt1 = r#"GEOGCS["ELLIPSOID[",DATUM["D_WGS_1984",SPHEROID [ "WGS_1984" , 6378137.0 ,
            298.257223563 ]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]"#;
        let json = r#"{"type":"GeographicCRS","datum_ensemble":{"name":"WGS 84","ellipsoid":
            {"name":"WGS 84","semi_major_axis":6378137,"inverse_flattening":298.257223563}}}"#;
        for crs in [
            "EPSG:4326",
            "OGC:CRS84",
            "+proj=longlat +datum=WGS84",
            wkt1,
            wkt2,
            json,
        ] {
            assert_eq!(ellipsoid(crs).unwrap(), wgs84, "{crs}");
        }
        let clarke = ellipsoid("EPSG:4267").unwrap();
        assert_eq!(clarke.radius, 6_378_206.4);
        let sphere = "+proj=longlat +R=6371229 +no_defs";
        assert_eq!(ellipsoid(sphere).unwrap(), Ellipsoid::new((6_371_229., 0.)));
        for crs in [
            "IAU_2015:30100",
            "GEOGCS[\"unknown\"]",
            "{}",
            "+proj=longlat +ellps=xyz",
        ] {
            assert!(ellipsoid(crs).is_err(), "{crs}");
        }
        let local = grid(0., 0., [1.; 2], [2, 2], crate::source::LOCAL_CRS);
        let error = PixelAreas::new(&local).err().unwrap().to_string();
        assert!(error.contains("does not say its CRS"), "{error}");
    }
}
