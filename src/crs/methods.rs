//! What definitions call projections and their parameters, and what they mean by them.
use super::{
    maps::{self, MAPS, Values},
    spheroid::Spheroid,
    tables::{FOOT, Projected, SURVEY_FOOT, plain},
};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

/// The projections with their names in the dataset of EPSG, and in the software of Esri, GDAL and
/// PROJ, as `plain` writes them. Those of `MAPS` are names, too.
const METHODS: &[(&str, &str)] = &[
    (
        "aea",
        "albersequalarea albersconicequalarea albersconicalequalarea albers",
    ),
    ("aeqd", "azimuthalequidistant modifiedazimuthalequidistant"),
    ("bonne", "bonnesouthorientated"),
    ("cass", "cassinisoldner cassini"),
    ("cass_hyperbolic", "hyperboliccassinisoldner"),
    (
        "cea",
        "lambertcylindricalequalarea cylindricalequalarea behrmann",
    ),
    ("cea_sphere", "lambertcylindricalequalareaspherical"),
    ("col_urban", "colombiaurban igacplanocartesiano"),
    ("comill", "compactmiller"),
    ("crast", "crasterparabolic"),
    ("eck1", "eckerti"),
    ("eck2", "eckertii"),
    ("eck3", "eckertiii"),
    ("eck4", "eckertiv"),
    ("eck5", "eckertv"),
    ("eck6", "eckertvi"),
    (
        "eqc",
        "equidistantcylindrical equidistantcylindricalspherical equirectangular",
    ),
    ("eqc", "platecarree equidistantcylindricalellipsoidal"),
    ("eqdc", "equidistantconic"),
    ("eqearth", "equalearth"),
    ("gall", "gallstereographic"),
    (
        "geos",
        "geostationarysatellite geostationarysatellitesweepy",
    ),
    ("geos_x", "geostationarysatellitesweepx geosx"),
    ("gnom", "gnomonic gnomonicellipsoidal"),
    ("goode", "goodehomolosine goode"),
    ("guam", "guamprojection"),
    ("hammer", "hammeraitoff"),
    ("igh", "interruptedgoodehomolosine"),
    ("igh_o", "interruptedgoodehomolosineocean"),
    ("krovak", "krovaknorthorientated"),
    ("labrd", "labordeobliquemercator"),
    ("laea", "lambertazimuthalequalarea"),
    ("laea_sphere", "lambertazimuthalequalareaspherical"),
    (
        "lcc",
        "lambertconicconformal1sp lambertconicconformal1spvariantb",
    ),
    (
        "lcc",
        "lambertconicconformal2sp lambertconicconformal2spbelgium",
    ),
    (
        "lcc",
        "lambertconicconformal2spmichigan lambertconicconformalwestorientated",
    ),
    (
        "lcc",
        "lambertconformalconic lambertconformalconic1sp lambertconformalconic2sp",
    ),
    ("lcc", "lambertconformalconic2spbelgium"),
    ("loxim", "loximuthal"),
    ("mbtfpq", "flatpolarquartic"),
    (
        "merc",
        "mercatorvarianta mercatorvariantb mercatorvariantc mercator1spspherical",
    ),
    ("merc", "mercator1sp mercator2sp mercator"),
    ("mill", "millercylindrical"),
    ("mod_krovak", "krovakmodified krovakmodifiednorthorientated"),
    ("moll", "mollweide"),
    ("natearth", "naturalearth"),
    ("natearth2", "naturalearthii"),
    ("nsper", "verticalperspective verticalnearsideperspective"),
    ("nzmg", "newzealandmapgrid"),
    (
        "omerc",
        "hotineobliquemercatorvariantb hotineobliquemercatorazimuthcenter",
    ),
    ("omerc", "rectifiedskeworthomorphiccenter"),
    (
        "omerc_origin",
        "hotineobliquemercator hotineobliquemercatorvarianta",
    ),
    ("omerc_origin", "hotineobliquemercatorazimuthnaturalorigin"),
    ("omerc_origin", "rectifiedskeworthomorphicnaturalorigin"),
    ("omerc_points", "hotineobliquemercatortwopointnaturalorigin"),
    ("omerc_points", "hotineobliquemercatortwopointcenter"),
    ("ortho", "orthographic localorthographic local"),
    ("ortho_sphere", "orthographicspherical"),
    ("poly", "americanpolyconic polyconic"),
    ("qua_aut", "quarticauthalic"),
    ("robin", "robinson"),
    ("sinu", "sinusoidal"),
    ("somerc", "swissobliquecylindrical swissobliquemercator"),
    (
        "stere",
        "stereographic stereographicnorthpole stereographicsouthpole",
    ),
    ("stere", "polarstereographic polarstereographicvarianta"),
    (
        "stere",
        "polarstereographicvariantb polarstereographicvariantc",
    ),
    ("sterea", "obliquestereographic doublestereographic"),
    (
        "tmerc",
        "transversemercator transversemercator3d transversemercatorcomplex",
    ),
    ("tmerc", "transversemercatorsouthorientated gausskruger"),
    ("tpeqd", "twopointequidistant"),
    ("vandg", "vandergrinten vandergrinteni"),
    ("wag4", "wagneriv"),
    ("wag5", "wagnerv"),
    ("wag7", "wagnervii"),
    (
        "webmerc",
        "popularvisualisationpseudomercator mercatorauxiliarysphere",
    ),
    ("wink1", "winkeli"),
    ("wink2", "winkelii"),
    ("wintri", "winkeltripel"),
];

/// Longitudes and latitudes around other poles than those of the Earth, as PROJ, NetCDF files and
/// GRIB files write them.
const TURNED: &[(&str, &str)] = &[
    (
        "proj",
        "projobtranoprojlonglat projobtranoprojlonlat projobtranoprojlatlon",
    ),
    ("proj", "projobtranoprojlatlong"),
    ("netcdf", "polerotationnetcdfcfconvention"),
    ("grib", "polerotationgribconvention"),
];

/// The parameters with their names, in the same way.
const PARAMETERS: &[(&str, &str)] = &[
    (
        "lat_0",
        "lat0 latitudeofnaturalorigin latitudeoffalseorigin latitudeofprojectioncentre",
    ),
    (
        "lat_0",
        "latitudeofprojectioncenter latitudeoftopocentricorigin latitudeoforigin",
    ),
    ("lat_0", "latitudeofcenter latitudeofcentre centralparallel"),
    (
        "lon_0",
        "lon0 lonc longitudeofnaturalorigin longitudeoffalseorigin longitudeoforigin",
    ),
    (
        "lon_0",
        "longitudeofprojectioncentre longitudeofprojectioncenter centralmeridian",
    ),
    (
        "lon_0",
        "longitudeoftopocentricorigin longitudeofcenter longitudeofcentre",
    ),
    ("lat_ts", "latts latitudeofstandardparallel"),
    (
        "lat_1",
        "lat1 latitudeof1ststandardparallel latitudeofpseudostandardparallel",
    ),
    (
        "lat_1",
        "standardparallel1 pseudostandardparallel1 latitudeofpoint1 latitudeof1stpoint",
    ),
    ("lon_1", "lon1 longitudeofpoint1 longitudeof1stpoint"),
    (
        "lat_2",
        "lat2 latitudeof2ndstandardparallel standardparallel2",
    ),
    ("lat_2", "latitudeofpoint2 latitudeof2ndpoint"),
    ("lon_2", "lon2 longitudeofpoint2 longitudeof2ndpoint"),
    (
        "alpha",
        "alpha azi azimuth azimuthatprojectioncentre azimuthatprojectioncenter",
    ),
    ("alpha", "azimuthofinitialline colatitudeofconeaxis"),
    (
        "gamma",
        "gamma rectifiedgridangle anglefromrectifiedtoskewgrid",
    ),
    (
        "k",
        "k k0 scalefactor scalefactoratnaturalorigin scalefactoratprojectioncentre",
    ),
    (
        "k",
        "scalefactoratprojectioncenter scalefactoroninitialline ellipsoidscalingfactor",
    ),
    ("k", "scalefactoronpseudostandardparallel"),
    (
        "h",
        "h h0 satelliteheight height viewpointheight projectionplaneoriginheight",
    ),
    (
        "x_0",
        "x0 falseeasting eastingatfalseorigin eastingatprojectioncentre",
    ),
    ("x_0", "eastingatprojectioncenter"),
    (
        "y_0",
        "y0 falsenorthing northingatfalseorigin northingatprojectioncentre",
    ),
    ("y_0", "northingatprojectioncenter"),
    ("option", "option auxiliaryspheretype"),
    ("x_scale", "xscale"),
    ("y_scale", "yscale"),
    ("turn", "xyplanerotation"),
    // These are for heights.
    ("height", "verticalshift direction"),
    ("ground", "ellipsoidalheightoftopocentricorigin"),
    // The new pole, and what the meridian through it is called.
    ("pole", "olatp gridnorthpolelatitudenetcdfcfconvention"),
    ("pole", "latitudeofthesouthernpolegribconvention"),
    (
        "meridian",
        "olonp northpolegridlongitudenetcdfcfconvention axisrotationgribconvention",
    ),
    ("lon_0", "gridnorthpolelongitudenetcdfcfconvention"),
    ("lon_0", "longitudeofthesouthernpolegribconvention"),
];

/// The projection of a system, and what it is given, as a definition has it.
#[derive(Debug)]
pub(super) struct Conversion {
    pub method: String,
    pub parameters: Vec<Parameter>,
    /// The degrees and the metres in the units of parameters that have none of their own.
    pub angle: f64,
    pub length: f64,
    /// The metres in the unit of the coordinates.
    pub unit: f64,
    /// Where x and y point, if the definition says so.
    pub axes: Option<[u8; 2]>,
}

#[derive(Debug)]
pub(super) struct Parameter {
    pub name: String,
    pub value: f64,
    /// How many radians or metres its own unit has, or by what a factor is to be multiplied.
    pub unit: Option<f64>,
}

/// What a name means in one of the lists above.
fn meaning(list: &[(&'static str, &str)], name: &str) -> Option<&'static str> {
    let known = |names: &str| names.split(' ').any(|known| known == name);
    list.iter()
        .find(|(_, names)| known(names))
        .map(|(key, _)| *key)
}

fn is_near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-9
}

/// The degrees in a unit that has so many radians. Definitions give them with few digits.
pub(super) fn angle(radians: f64) -> f64 {
    let degrees = radians.to_degrees();
    let known = [1., 0.9]
        .into_iter()
        .find(|known| (degrees - known).abs() < 1e-6);
    known.unwrap_or(degrees)
}

/// The metres in a unit, in the same way.
pub(super) fn length(metres: f64) -> f64 {
    let known = [1., SURVEY_FOOT, FOOT].into_iter();
    known
        .min_by(|a, b| (metres - a).abs().total_cmp(&(metres - b).abs()))
        .filter(|known| (metres - known).abs() < 1e-8)
        .unwrap_or(metres)
}

impl Conversion {
    /// The projection with its parameters in the form of the tables. This needs the name of the
    /// system and both half axes of its ellipsoid in metres.
    pub fn read(&self, name: &str, axes: (f64, f64)) -> Result<Projected> {
        let method = plain(&self.method);
        let is = |part: &str| method.contains(part);
        let mut given = self.given(&method)?;
        if let Some(kind) = meaning(TURNED, &method) {
            return self.turned(kind, given);
        }
        // PROJ calls some by its own names, such as `PROJ mill`.
        let own = method.strip_prefix("proj").unwrap_or(&method);
        let maps = || MAPS.iter().find(|(map, _)| plain(map) == own);
        let known = meaning(METHODS, &method).or_else(|| Some(maps()?.0));
        let mut kind = known.with_context(|| self.unknown())?;
        let mut points = self.axes;
        if name_is_web_mercator(name)
            && given.get("lon_0").copied().unwrap_or(0.) == 0.
            && given.get("x_0").copied().unwrap_or(0.) == 0.
            && given.get("y_0").copied().unwrap_or(0.) == 0.
        {
            kind = "webmerc";
            given.clear();
        }
        match kind {
            "goode" => {
                kind = match given.remove("option").unwrap_or(0.) {
                    0. => "goode",
                    1. => "igh",
                    2. => "igh_o",
                    _ => bail!(self.unknown()),
                };
            }
            "webmerc" if axes.0 == axes.1 => {
                // All kinds of spheres that Esri has for this one are the same then.
                given.remove("option");
            }
            "cea" if method == "behrmann" && !given.contains_key("lat_1") => {
                given.entry("lat_ts").or_insert(30.);
            }
            "krovak" | "mod_krovak" => {
                let mut take = |key: &str, usual: f64| given.remove(key).unwrap_or(usual);
                let turn = [take("x_scale", 1.), take("y_scale", 1.), take("turn", 0.)];
                let is_north = is("northorientated") || plain(name).contains("eastnorth");
                points = Some(match (turn, points) {
                    ([-1., 1., 90.], None | Some(EAST_NORTH)) => EAST_NORTH,
                    ([1., 1., 0.], None) if is_north => EAST_NORTH,
                    ([1., 1., 0.], None) => *b"sw",
                    ([1., 1., 0.], Some(points)) => points,
                    _ => bail!("the axes of {name} do not fit its projection"),
                });
                if points == Some(EAST_NORTH) {
                    for key in ["x_0", "y_0"] {
                        given.entry(key).and_modify(|offset| *offset = -*offset);
                    }
                }
            }
            "lcc" => {
                let origin = given.get("lat_0").copied().unwrap_or(0.);
                let one = *given.entry("lat_1").or_insert(origin);
                let two = *given.entry("lat_2").or_insert(one);
                if is("1sp") && !is("variantb") || is("westorientated") {
                    ensure!(one == origin && two == origin, self.unknown());
                }
                if is("belgium") {
                    // It is turned by 29.2985 seconds around the tip of its cone.
                    let share = share_of_cone(axes, one, two);
                    *given.entry("lon_0").or_insert(0.) += 29.2985 / 3600. / share;
                }
            }
            "merc" if method == "mercator1sp" && !given.contains_key("lat_ts") => {
                // Some files have the parallel with the right scale in this place.
                let origin = given.remove("lat_0").unwrap_or(0.);
                if origin != 0. {
                    ensure!(given.get("k").is_none_or(|&k| k == 1.), self.unknown());
                    given.insert("lat_ts", origin);
                }
            }
            "merc" => {
                // PROJ would take one of them only.
                let is_scaled = given.get("k").is_some_and(|&k| k != 1.);
                let is_far = ["lat_ts", "lat_1"]
                    .iter()
                    .any(|key| given.get(key).is_some_and(|&at| at != 0.));
                ensure!(!(is_scaled && is_far), self.unknown());
            }
            "omerc" | "omerc_origin" => {
                let alpha = given.remove("alpha").with_context(|| self.unknown())?;
                let gamma = given.remove("turn").or_else(|| given.remove("gamma"));
                let [alpha, gamma] = [alpha, gamma.unwrap_or(alpha)].map(|a| a.rem_euclid(360.));
                if kind == "omerc" && is_near(alpha, 90.) && is_near(gamma, 90.) {
                    kind = "somerc";
                } else {
                    given.extend([("alpha", alpha), ("gamma", gamma)]);
                }
            }
            "ortho" if method == "orthographic" => {
                // Esri has this one only for a sphere, and other names for its parameters.
                let mut names = self.parameters.iter().map(|given| plain(&given.name));
                if names.any(|name| name == "latitudeofcenter") {
                    kind = "ortho_sphere";
                }
            }
            "stere" => self.polar(&method, axes, &mut given)?,
            _ => {}
        }
        if axes.0 == axes.1 {
            kind = kind.strip_suffix("_sphere").unwrap_or(kind);
        }
        let turned = if is("westorientated") {
            Some(*b"wn")
        } else if is("southorientated") || kind.ends_with("krovak") {
            Some(if kind == "tmerc" { *b"ws" } else { *b"sw" })
        } else {
            None
        };
        let points = match (turned, points) {
            (turned, None) => turned.unwrap_or(EAST_NORTH),
            (Some(turned), Some(points)) => {
                let is_same = points == turned || points == [turned[1], turned[0]];
                let is_north = kind.ends_with("krovak") && points == EAST_NORTH;
                ensure!(
                    is_same || is_north,
                    "the axes of {name} do not fit its projection"
                );
                points
            }
            (None, Some(points)) => {
                // Here, the offsets are to the east and north all the same.
                for (key, side) in [("x_0", b'w'), ("y_0", b's')] {
                    if points.contains(&side) {
                        given.entry(key).and_modify(|offset| *offset = -*offset);
                    }
                }
                points
            }
        };
        Ok(Projected {
            kind,
            values: self.values(kind, given)?,
            unit: self.unit,
            axes: points,
        })
    }

    fn unknown(&self) -> String {
        format!(
            "the projection {:?} with its parameters is not known",
            self.method
        )
    }

    /// The parameters by their short names. Angles are in degrees, offsets in the unit of the
    /// coordinates, and heights in metres.
    fn given(&self, method: &str) -> Result<BTreeMap<&'static str, f64>> {
        let mut given = BTreeMap::new();
        for Parameter { name, value, unit } in &self.parameters {
            let key = match plain(name).as_str() {
                // This one has a latitude for its scale, and another one for its offsets.
                "latitudeofnaturalorigin" if method.ends_with("1spvariantb") => Some("lat_1"),
                name => meaning(PARAMETERS, name),
            };
            let key = key.with_context(|| {
                format!(
                    "the parameter {name:?} of the projection {:?} is not known",
                    self.method
                )
            })?;
            let value = match key {
                "x_0" | "y_0" => {
                    let unit = length(unit.unwrap_or(self.length));
                    if unit == self.unit {
                        *value
                    } else {
                        value * unit / self.unit
                    }
                }
                "h" => value * unit.unwrap_or(self.length),
                "k" | "option" | "x_scale" | "y_scale" => match unit {
                    // Two old systems have parts per million as their unit by mistake.
                    Some(unit) if (value - 1.).abs() > 0.1 => value * unit,
                    _ => *value,
                },
                _ => value * unit.map_or(self.angle, angle),
            };
            // The dataset has had these parts per million as if they were none.
            let is_part = key == "k" && (value * 1e6 - 1.).abs() < 0.1;
            let value = if is_part { value * 1e6 } else { value };
            ensure!(value.is_finite(), "the parameter {name:?} is not a number");
            ensure!(
                key != "ground" || value == 0.,
                "the map would lie above the ground"
            );
            if !["ground", "height"].contains(&key) {
                given.entry(key).or_insert(value);
            }
        }
        Ok(given)
    }

    /// Maps around a pole have either a scale, or a parallel where the scale is right.
    fn polar(
        &self,
        method: &str,
        axes: (f64, f64),
        given: &mut BTreeMap<&'static str, f64>,
    ) -> Result<()> {
        let k = given.get("k").copied().unwrap_or(1.);
        let side = match method {
            "stereographicnorthpole" => Some(90.),
            "stereographicsouthpole" => Some(-90.),
            _ => None,
        };
        let mut origin = given.remove("lat_0").or(side);
        let mut parallel = given.remove("lat_ts").or_else(|| given.remove("lat_1"));
        if method == "polarstereographic" && k == 1. && parallel.is_none() {
            // The same name stands for both kinds in GDAL.
            parallel = origin.take();
        }
        let is_pole = |latitude: f64| is_near(latitude.abs(), 90.);
        let (origin, parallel) = match (origin, parallel) {
            (None, None) if method.starts_with("polar") => bail!(self.unknown()),
            (origin, None) => {
                let origin = origin.unwrap_or(0.);
                let is_right = is_pole(origin) || !method.starts_with("polar");
                ensure!(is_right, self.unknown());
                (origin, 90f64.copysign(origin))
            }
            (origin, Some(parallel)) => {
                let has_origin = origin.is_some();
                let origin = origin.unwrap_or(90f64.copysign(parallel));
                let is_here =
                    is_pole(origin) && (origin * parallel > 0. || (has_origin && parallel == 0.));
                ensure!(is_here && (k == 1. || is_pole(parallel)), self.unknown());
                (90f64.copysign(origin), parallel)
            }
        };
        if method.ends_with("variantc") {
            // Its offsets are for the place where the meridian of the origin meets the parallel.
            let radius = Spheroid::new(axes.0, axes.1).parallel(parallel.to_radians());
            let north = (radius * axes.0 / self.unit).copysign(parallel);
            *given.entry("y_0").or_insert(0.) += (north * 1e6).round() / 1e6;
        }
        given.extend([("lat_0", origin), ("lat_ts", parallel)]);
        Ok(())
    }

    /// Longitudes and latitudes around another pole, in degrees.
    fn turned(&self, kind: &str, given: BTreeMap<&'static str, f64>) -> Result<Projected> {
        let pole = *given.get("pole").with_context(|| self.unknown())?;
        let at = |key: &str| given.get(key).copied().unwrap_or(0.);
        let (meridian, lon_0) = (at("meridian"), at("lon_0"));
        let (lat_0, lon_1, lon_0) = match kind {
            "netcdf" => (pole, meridian, lon_0 + 180.),
            "grib" => (-pole, -meridian, lon_0),
            _ => (pole, meridian, lon_0),
        };
        let is_known = |key: &&str| ["pole", "meridian", "lon_0"].contains(key);
        ensure!(
            given.keys().all(is_known) && lat_0.abs() <= 90.,
            self.unknown()
        );
        Ok(Projected {
            kind: "turned",
            values: Values {
                lat_0,
                lon_0,
                lon_1,
                ..Values::default()
            },
            unit: self.unit,
            axes: EAST_NORTH,
        })
    }

    fn values(&self, kind: &str, mut given: BTreeMap<&'static str, f64>) -> Result<Values> {
        let wanted = maps::keys(kind);
        let is_wanted = |key: &str| wanted.split(' ').any(|wanted| wanted == key);
        for (key, other) in [("lat_ts", "lat_1"), ("lat_1", "lat_0")] {
            // The only parallel of a map has several names.
            if is_wanted(key) && !given.contains_key(key) && !is_wanted(other) {
                given.remove(other).map(|value| given.insert(key, value));
            }
        }
        let mut values = Values::default();
        for (key, value) in given {
            if is_wanted(key) {
                *values.get_mut(key).with_context(|| self.unknown())? = value;
            } else {
                let is_factor = matches!(key, "k" | "x_scale" | "y_scale");
                let is_nothing = value == if is_factor { 1. } else { 0. };
                ensure!(
                    is_nothing,
                    "the projection {:?} has no parameter {key}",
                    self.method
                );
            }
        }
        Ok(values)
    }
}

pub(super) const EAST_NORTH: [u8; 2] = *b"en";

/// Whether this is a name that old versions of GDAL and Esri's software used for the maps of the
/// web, together with another projection.
fn name_is_web_mercator(name: &str) -> bool {
    let name = plain(name);
    name == "wgs84pseudomercator" || name == "wgs1984webmercator"
}

/// How much of a whole turn a conformal cone covers when it lies flat.
fn share_of_cone((a, b): (f64, f64), one: f64, two: f64) -> f64 {
    let shape = Spheroid::new(a, b);
    let [one, two] = [one, two].map(f64::to_radians);
    if (one - two).abs() < 1e-10 {
        return one.sin();
    }
    let scale = |latitude: f64| shape.parallel(latitude).ln();
    (scale(one) - scale(two)) / (shape.stretched(two) - shape.stretched(one))
}
