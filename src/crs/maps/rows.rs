//! Maps on which every parallel is a straight line: cylinders, and most maps of the world.
use super::{FRAC_PI_2, Map, PI, Pair, Plan, SAME, Spheroid, root};
use anyhow::{Result, ensure};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_3, FRAC_PI_4, SQRT_2};

/// The scale along a parallel is the same from one end to the other.
struct Rows {
    /// The length of one radian of a parallel, and how far to the north it is.
    row: Box<dyn Fn(f64) -> Pair + Send + Sync>,
    /// `row` needs the latitude, or another angle.
    angle: Option<Angle>,
    /// What `row` needs for a distance to the north, if there is a formula for that.
    back: Option<Box<dyn Fn(f64) -> f64 + Send + Sync>>,
}

/// An angle that is the same everywhere on a parallel.
struct Angle {
    /// What this is at the north pole.
    most: f64,
    /// A sum in proportion to the area from the equator to the parallel.
    sum: fn(f64) -> f64,
    shape: Spheroid,
}

impl Rows {
    fn new(row: impl Fn(f64) -> Pair + Send + Sync + 'static) -> Self {
        Self {
            row: Box::new(row),
            angle: None,
            back: None,
        }
    }

    fn with_angle(self, most: f64, sum: fn(f64) -> f64) -> Self {
        let shape = Spheroid::sphere();
        let angle = Some(Angle { most, sum, shape });
        Self { angle, ..self }
    }

    fn with_back(self, back: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Self {
        let back: Box<dyn Fn(f64) -> f64 + Send + Sync> = Box::new(back);
        Self {
            back: Some(back),
            ..self
        }
    }
}

impl Map for Rows {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let at = self.angle.as_ref().map_or(latitude, |angle| {
            let wanted = angle.shape.authalic(latitude).0 * (angle.sum)(angle.most);
            root(|at| (angle.sum)(at) - wanted, -angle.most, angle.most)
        });
        let (width, y) = (self.row)(at);
        Some((width * longitude, y))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let at = match &self.back {
            Some(back) => back(y),
            None => {
                let most = self.angle.as_ref().map_or(FRAC_PI_2, |angle| angle.most);
                let miss = |at: f64| (self.row)(at).1 - y;
                if !(miss(-most) <= 1e-9 && miss(most) >= -1e-9) {
                    return None;
                }
                root(miss, -most, most)
            }
        };
        let latitude = match &self.angle {
            Some(Angle { most, sum, shape }) => {
                shape.from_area(sum(at) / sum(*most) * shape.whole_area())?
            }
            None => at,
        };
        let longitude = if x == 0. { 0. } else { x / (self.row)(at).0 };
        Some((longitude, latitude))
    }

    fn goes_on(&self) -> bool {
        (self.row)(0.).0 == (self.row)(1.).0
    }
}

/// The value of a polynomial that begins with a constant.
fn polynomial(factors: &[f64], x: f64) -> f64 {
    factors
        .iter()
        .rev()
        .fold(0., |sum, factor| sum * x + factor)
}

/// `None` if a map does not have such parallels.
pub(super) fn make(kind: &str, plan: &Plan) -> Result<Option<Box<dyn Map>>> {
    let (shape, values) = (plan.shape, plan.values);
    ensure!(
        values.lat_ts.abs() < FRAC_PI_2 - SAME || kind == "stere",
        "the parallel with the right scale is a pole"
    );
    let rows = match kind {
        "cea" | "cea_sphere" => {
            let k = shape.parallel(values.lat_ts);
            let whole = shape.whole_area();
            Rows::new(move |at| (k, shape.area(at) / (2. * k))).with_back(move |y| {
                let area = 2. * k * y;
                // Not a latitude if there is not that much area.
                shape.from_area(area).unwrap_or(4. * area / whole)
            })
        }
        "comill" => Rows::new(|at| {
            let square = at * at;
            (1., at * polynomial(&[0.9902, 0.1604, -0.03054], square))
        }),
        "crast" => Rows::new(|at| {
            let width = 0.977_205_023_805_839_8 * (2. * (at * 2. / 3.).cos() - 1.);
            (width, 3.069_980_123_839_465_5 * (at / 3.).sin())
        }),
        "eck1" => {
            let size = 0.921_317_731_923_561_3;
            Rows::new(move |at: f64| (size * (1. - at.abs() / PI), size * at))
        }
        "eck2" => Rows::new(|at: f64| {
            let wide = (4. - 3. * at.abs().sin()).max(0.).sqrt();
            let y = 1.447_202_509_116_535_3 * (2. - wide);
            (0.460_658_865_961_780_64 * wide, y.copysign(at))
        }),
        "eck3" => Rows::new(|at| {
            let round = (1. - (at / FRAC_PI_2).powi(2)).max(0.).sqrt();
            let size = 0.422_238_200_315_771_2;
            (size * (1. + round), 2. * size * at)
        }),
        "eck4" => Rows::new(|at| {
            let width = 0.422_238_200_315_771_2 * (1. + at.cos());
            (width, 1.326_500_428_177_002_3 * at.sin())
        })
        .with_angle(FRAC_PI_2, |at| at + at.sin() * (at.cos() + 2.)),
        "eck5" => Rows::new(|at| {
            let size = 0.441_012_771_724_551_5;
            (size * (1. + at.cos()), 2. * size * at)
        }),
        "eck6" => {
            let size = (2. / (1. + FRAC_PI_2)).sqrt();
            Rows::new(move |at| (size / 2. * (1. + at.cos()), size * at))
                .with_angle(FRAC_PI_2, |at| at + at.sin())
        }
        "eqc" => {
            let (width, first) = (shape.parallel(values.lat_ts), shape.distance(values.lat_0));
            Rows::new(move |at| (width, shape.distance(at) - first))
                .with_back(move |y| shape.from_distance(y + first))
        }
        "eqearth" => {
            const FACTORS: [f64; 5] = [1.340264, -0.081106, 0., 0.000893, 0.003796];
            const SLOPES: [f64; 5] = [1.340264, -3. * 0.081106, 0., 7. * 0.000893, 9. * 0.003796];
            // The radius of a sphere with the same area.
            let size = (shape.whole_area() / 2.).sqrt();
            let mut rows = Rows::new(move |at: f64| {
                let square = at * at;
                let width = at.cos() / (FRAC_PI_3.sin() * polynomial(&SLOPES, square));
                (size * width, size * at * polynomial(&FACTORS, square))
            })
            .with_angle(FRAC_PI_3, f64::sin);
            if let Some(angle) = &mut rows.angle {
                angle.shape = shape;
            }
            rows
        }
        "gall" => Rows::new(|at| (FRAC_1_SQRT_2, (1. + FRAC_1_SQRT_2) * (at / 2.).tan())),
        "loxim" => {
            let first = values.lat_1;
            ensure!(first.cos() > 1e-8, "the parallel in the middle is a pole");
            let ball = Spheroid::sphere();
            Rows::new(move |at: f64| {
                let y = at - first;
                let width = if y.abs() < 1e-8 {
                    first.cos()
                } else if at.abs() > FRAC_PI_2 - 1e-8 {
                    0.
                } else {
                    y / (ball.stretched(at) - ball.stretched(first))
                };
                (width, y)
            })
        }
        "mbtfpq" => Rows::new(|at| {
            let half = (at / 2.).cos();
            let width = 0.312_459_714_103_782_5 * (1. + 2. * at.cos() / half);
            (width, 1.874_758_284_622_695 * (at / 2.).sin())
        })
        .with_angle(FRAC_PI_2, |at| (at / 2.).sin() + at.sin()),
        "merc" | "webmerc" => {
            let shape = if kind == "merc" {
                shape
            } else {
                Spheroid::sphere()
            };
            let k = values.k * shape.parallel(values.lat_ts);
            ensure!(k > 0., "the scale of the map is {k}");
            let north = move |at: f64| {
                if at.abs() < FRAC_PI_2 - SAME {
                    k * shape.stretched(at)
                } else {
                    f64::INFINITY.copysign(at)
                }
            };
            Rows::new(move |at| (k, north(at))).with_back(move |y| shape.from_stretched(y / k))
        }
        "mill" => Rows::new(|at| (1., 1.25 * (0.8 * at).tan().asinh())),
        "moll" => Rows::new(|at| (SQRT_2 / FRAC_PI_2 * at.cos(), SQRT_2 * at.sin()))
            .with_angle(FRAC_PI_2, |at| 2. * at + (2. * at).sin())
            .with_back(|y| (y / SQRT_2).asin()),
        "natearth" => Rows::new(|at| {
            let square = at * at;
            let width = [0.8707, -0.131979, -0.013791, 0., 0., 0.003971, -0.001529];
            let north = [1.007226, 0.015085, 0., -0.044475, 0.028874, -0.005916];
            (polynomial(&width, square), at * polynomial(&north, square))
        }),
        "natearth2" => Rows::new(|at| {
            let square = at * at;
            let twelfth = square.powi(6);
            let more = [-0.04515, 0.05494, -0.02326, 0.00331];
            let width = 0.84719 - 0.13063 * square + twelfth * polynomial(&more, square);
            let north = [-0.02625, 0.01926, -0.00396];
            let north = 1.01183 + square.powi(4) * polynomial(&north, square);
            (width, at * north)
        }),
        "patterson" => Rows::new(|at| {
            let north = [1.0148, 0., 0.23185, -0.14499, 0.02406];
            (1., at * polynomial(&north, at * at))
        }),
        "qua_aut" => Rows::new(|at| {
            let half = at / 2.;
            (at.cos() / half.cos(), 2. * half.sin())
        }),
        "robin" => Rows::new(robinson),
        "sinu" => Rows::new(move |at| (shape.parallel(at), shape.distance(at)))
            .with_back(move |y| shape.from_distance(y)),
        "times" => Rows::new(|at| {
            let tangent = (at / 2.).tan();
            let square = (FRAC_PI_4 * tangent).sin().powi(2);
            (0.74482 - 0.34588 * square, 1.70711 * tangent)
        }),
        "wag4" => {
            let sum = |at: f64| 2. * at + (2. * at).sin();
            let size = (2. * PI * FRAC_PI_3.sin() / sum(FRAC_PI_3)).sqrt();
            let north = size / FRAC_PI_3.sin();
            Rows::new(move |at| (size / FRAC_PI_2 * at.cos(), north * at.sin()))
                .with_angle(FRAC_PI_3, sum)
        }
        "wag5" => {
            let sum = |at: f64| 2. * at + (2. * at).sin();
            let most = root(|at| sum(at) - 3.00896, 0., FRAC_PI_2);
            Rows::new(|at| (0.90977 * at.cos(), 1.65014 * at.sin())).with_angle(most, sum)
        }
        "wink1" => {
            let other = values.lat_ts.cos();
            Rows::new(move |at: f64| ((other + at.cos()) / 2., at))
        }
        "wink2" => {
            let other = values.lat_1.cos();
            Rows::new(move |at: f64| {
                let wanted = PI * at.sin();
                let sum = |angle: f64| 2. * angle + (2. * angle).sin() - wanted;
                let angle = root(sum, -FRAC_PI_2, FRAC_PI_2);
                let y = FRAC_PI_4 * (angle.sin() + at / FRAC_PI_2);
                ((other + angle.cos()) / 2., y)
            })
        }
        _ => return Ok(None),
    };
    Ok(Some(Box::new(rows)))
}

/// A. H. Robinson drew his map by hand, and only wrote down where every fifth parallel is. These
/// are the curves that PROJ draws between them, with its rounded numbers.
fn robinson(latitude: f64) -> Pair {
    static WIDTHS: [[f32; 4]; 19] = [
        [1.0, 2.2199e-17, -7.15515e-05, 3.1103e-06],
        [0.9986, -0.000482243, -2.4897e-05, -1.3309e-06],
        [0.9954, -0.00083103, -4.48605e-05, -9.86701e-07],
        [0.99, -0.00135364, -5.9661e-05, 3.6777e-06],
        [0.9822, -0.00167442, -4.49547e-06, -5.72411e-06],
        [0.973, -0.00214868, -9.03571e-05, 1.8736e-08],
        [0.96, -0.00305085, -9.00761e-05, 1.64917e-06],
        [0.9427, -0.00382792, -6.53386e-05, -2.6154e-06],
        [0.9216, -0.00467746, -0.00010457, 4.81243e-06],
        [0.8962, -0.00536223, -3.23831e-05, -5.43432e-06],
        [0.8679, -0.00609363, -0.000113898, 3.32484e-06],
        [0.835, -0.00698325, -6.40253e-05, 9.34959e-07],
        [0.7986, -0.00755338, -5.00009e-05, 9.35324e-07],
        [0.7597, -0.00798324, -3.5971e-05, -2.27626e-06],
        [0.7186, -0.00851367, -7.01149e-05, -8.6303e-06],
        [0.6732, -0.00986209, -0.000199569, 1.91974e-05],
        [0.6213, -0.010418, 8.83923e-05, 6.24051e-06],
        [0.5722, -0.00906601, 0.000182, 6.24051e-06],
        [0.5322, -0.00677797, 0.000275608, 6.24051e-06],
    ];
    static NORTHS: [[f32; 4]; 19] = [
        [-5.20417e-18, 0.0124, 1.21431e-18, -8.45284e-11],
        [0.062, 0.0124, -1.26793e-09, 4.22642e-10],
        [0.124, 0.0124, 5.07171e-09, -1.60604e-09],
        [0.186, 0.0123999, -1.90189e-08, 6.00152e-09],
        [0.248, 0.0124002, 7.10039e-08, -2.24e-08],
        [0.31, 0.0123992, -2.64997e-07, 8.35986e-08],
        [0.372, 0.0124029, 9.88983e-07, -3.11994e-07],
        [0.434, 0.0123893, -3.69093e-06, -4.35621e-07],
        [0.4958, 0.0123198, -1.02252e-05, -3.45523e-07],
        [0.5571, 0.0121916, -1.54081e-05, -5.82288e-07],
        [0.6176, 0.0119938, -2.41424e-05, -5.25327e-07],
        [0.6769, 0.011713, -3.20223e-05, -5.16405e-07],
        [0.7346, 0.0113541, -3.97684e-05, -6.09052e-07],
        [0.7903, 0.0109107, -4.89042e-05, -1.04739e-06],
        [0.8435, 0.0103431, -6.4615e-05, -1.40374e-09],
        [0.8936, 0.00969686, -6.4636e-05, -8.547e-06],
        [0.9394, 0.00840947, -0.000192841, -4.2106e-06],
        [0.9761, 0.00616527, -0.000256, -4.2106e-06],
        [1.0, 0.00328947, -0.000319159, -4.2106e-06],
    ];
    let degrees = latitude.abs().to_degrees();
    let node = ((degrees / 5. + 1e-15) as usize).min(18);
    let rest = degrees - 5. * node as f64;
    let [width, north] =
        [&WIDTHS, &NORTHS].map(|nodes| polynomial(&nodes[node].map(f64::from), rest));
    (0.8487 * width, (1.3523 * north).copysign(latitude))
}
