//! Grid mappings, with which climate and weather data say what their coordinates mean: lists of
//! attributes as in appendix F of the CF conventions.
use super::{
    Crs, WGS_84_AXES, code,
    datum::scale_factor,
    inverse_flattening,
    tables::{self, FOOT, SURVEY_FOOT, plain},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value};

/// What the `units` of coordinates say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Unit {
    /// How many metres it has.
    Length(f64),
    /// How many degrees it has.
    Angle(f64),
}

impl Unit {
    /// `None` if it is not known, or no unit at all.
    pub fn read(text: &str) -> Option<Self> {
        let text = text.trim().to_lowercase().replace(' ', "_");
        let name = text.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let (number, name) = match text.split_once('_') {
            // Such as `1e-6 rad`, or `100km`.
            Some((number, name)) if number.parse::<f64>().is_ok() => (number, name),
            _ => text.split_at(text.len() - name.len()),
        };
        let times = match number {
            "" => 1.,
            number => number.parse::<f64>().ok()?,
        };
        let (part, name) = Self::part(name);
        let times = times * part;
        let unit = match name {
            "m" | "meter" | "meters" | "metre" | "metres" => Self::Length(times),
            "rad" | "radian" | "radians" => Self::Angle(times.to_degrees()),
            "ft" | "foot" | "feet" | "international_foot" => Self::Length(times * FOOT),
            "us_survey_foot" | "us_survey_feet" => Self::Length(times * SURVEY_FOOT),
            "arc_minute" | "arcminute" | "arcmin" => Self::Angle(times / 60.),
            "arc_second" | "arcsecond" | "arcsec" => Self::Angle(times / 3600.),
            _ => {
                let direction = name
                    .strip_prefix("degrees")
                    .or_else(|| name.strip_prefix("degree"));
                let directions = ["", "e", "n", "east", "north"];
                let direction = direction?.trim_start_matches('_');
                directions
                    .contains(&direction)
                    .then_some(Self::Angle(times))?
            }
        };
        (times > 0. && times.is_finite()).then_some(unit)
    }

    /// Of `km` or `microradian` which part it is of a metre or radian, and what is left.
    fn part(name: &str) -> (f64, &str) {
        const PARTS: [(&str, &str, f64); 8] = [
            ("micro", "u", 1e-6),
            ("micro", "\u{b5}", 1e-6),
            ("micro", "\u{3bc}", 1e-6),
            ("milli", "m", 1e-3),
            ("centi", "c", 1e-2),
            ("deci", "d", 0.1),
            ("hecto", "h", 100.),
            ("kilo", "k", 1000.),
        ];
        for (long, short, part) in PARTS {
            let rest = name.strip_prefix(long).unwrap_or_default();
            if ["meter", "metre", "radian"].contains(&rest.trim_end_matches('s')) {
                return (part, rest);
            }
            let rest = name.strip_prefix(short).unwrap_or_default();
            if ["m", "rad"].contains(&rest) {
                return (part, rest);
            }
        }
        (1., name)
    }
}

/// The CRS as WKT, or its code if it has one. This needs the unit of the coordinates. `None` if
/// the attributes do not name a projection.
pub(crate) fn describe(
    attributes: &Map<String, Value>,
    unit: Option<Unit>,
) -> Option<Result<String>> {
    let all = Attributes(attributes);
    let name = all.text("grid_mapping_name")?.to_ascii_lowercase();
    let wkt = all.wkt(&name, unit).and_then(|wkt| {
        Crs::read(&wkt)?;
        Ok(code(&wkt).unwrap_or(wkt))
    });
    Some(wkt.with_context(|| format!("the grid mapping {name} is not understood")))
}

const DEGREE: &str = "ANGLEUNIT[\"degree\",0.0174532925199433]";
const METRE: &str = "LENGTHUNIT[\"metre\",1]";
const DEGREES: &str = "CS[ellipsoidal,2],AXIS[\"longitude\",east],AXIS[\"latitude\",north],\
                       ANGLEUNIT[\"degree\",0.0174532925199433]";
const METRES: &str = "CS[Cartesian,2],AXIS[\"easting\",east],AXIS[\"northing\",north],\
                      LENGTHUNIT[\"metre\",1]";

const LATITUDE: &str = "Latitude of natural origin";
const LONGITUDE: &str = "Longitude of natural origin";
const SCALE: &str = "Scale factor at natural origin";

/// Parameters of WKT with their values.
type Parameters = Vec<(&'static str, f64)>;

/// A method with its parameters.
fn written(method: &str, parameters: &[(&'static str, f64)]) -> String {
    let parameters = parameters.iter().map(|(name, value)| {
        let lower = name.to_ascii_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
        let unit = match () {
            () if has(&["scale"]) => "SCALEUNIT[\"unity\",1]",
            () if has(&["easting", "northing", "height"]) => METRE,
            () => DEGREE,
        };
        format!(",PARAMETER[\"{name}\",{value},{unit}]")
    });
    let parameters: String = parameters.collect();
    format!("[\"unknown\",METHOD[\"{method}\"]{parameters}]")
}

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

struct Attributes<'a>(&'a Map<String, Value>);

impl<'a> Attributes<'a> {
    fn text(&self, name: &str) -> Option<&'a str> {
        let text = self.0.get(name)?.as_str()?.trim();
        (!text.is_empty()).then_some(text)
    }

    /// What something is called. Many files only say that they do not know it.
    fn name(&self, name: &str) -> Option<&'a str> {
        let unknown = ["undefined", "unknown"];
        self.text(name).filter(|name| !unknown.contains(name))
    }

    /// One or several numbers. Some files have them as text.
    fn numbers(&self, name: &str) -> Result<Option<Vec<f64>>> {
        let read = |text: &str| text.trim().parse::<f64>().ok();
        let number = |value: &Value| value.as_f64().or_else(|| read(value.as_str()?));
        let numbers: Option<Vec<f64>> = match self.0.get(name) {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::Array(values)) => values.iter().map(number).collect(),
            Some(Value::String(text)) => text.split(',').map(read).collect(),
            Some(value) => number(value).map(|value| vec![value]),
        };
        let numbers = numbers.filter(|all| !all.is_empty() && all.iter().all(|v| v.is_finite()));
        let numbers = numbers.with_context(|| format!("its {name} is not a number"))?;
        Ok(Some(numbers))
    }

    /// The first of some attributes that is there.
    fn number(&self, names: &[&str]) -> Result<Option<f64>> {
        for name in names {
            if let Some(numbers) = self.numbers(name)? {
                ensure!(numbers.len() == 1, "its {name} has several numbers");
                return Ok(Some(numbers[0]));
            }
        }
        Ok(None)
    }

    fn needed(&self, names: &[&str]) -> Result<f64> {
        let number = self.number(names)?;
        number.with_context(|| format!("its {} is missing", names[0]))
    }

    fn wkt(&self, name: &str, unit: Option<Unit>) -> Result<String> {
        let base = self.base()?;
        let crs = match name {
            "latitude_longitude" => format!("GEOGCRS[{base},{DEGREES}]"),
            "rotated_latitude_longitude" => {
                let turn = self.number(&["north_pole_grid_longitude"])?.unwrap_or(0.);
                let (latitude, longitude) =
                    ("grid_north_pole_latitude", "grid_north_pole_longitude");
                let parameters = [
                    (
                        "Grid north pole latitude (netCDF CF convention)",
                        self.needed(&[latitude])?,
                    ),
                    (
                        "Grid north pole longitude (netCDF CF convention)",
                        self.needed(&[longitude])?,
                    ),
                    ("North pole grid longitude (netCDF CF convention)", turn),
                ];
                let turned = written("Pole rotation (netCDF CF convention)", &parameters);
                format!(
                    "GEOGCRS[\"unknown\",BASEGEOGCRS[{base}],DERIVINGCONVERSION{turned},{DEGREES}]"
                )
            }
            _ => {
                let (method, parameters) = self.projection(name, unit)?;
                format!(
                    "PROJCRS[{},BASEGEOGCRS[{base}],CONVERSION{},{METRES}]",
                    quoted(self.name("projected_crs_name").unwrap_or("unknown")),
                    written(method, &parameters)
                )
            }
        };
        let Some(shift) = self.numbers("towgs84")? else {
            return Ok(crs);
        };
        // The way to WGS 84.
        let names = [
            "X-axis translation",
            "Y-axis translation",
            "Z-axis translation",
            "X-axis rotation",
            "Y-axis rotation",
            "Z-axis rotation",
            "Scale difference",
        ];
        ensure!(
            [3, 6, 7].contains(&shift.len()),
            "its towgs84 has {} numbers",
            shift.len()
        );
        // Abridged transformations always use metres, arc-seconds and a factor.
        // PROJ reads the last number as a factor even if a unit is supplied.
        let parameters: String = names
            .into_iter()
            .zip(shift)
            .map(|(name, value)| {
                let value = if name == "Scale difference" {
                    scale_factor(value)
                } else {
                    value
                };
                format!(",PARAMETER[\"{name}\",{value}]")
            })
            .collect();
        Ok(format!(
            "BOUNDCRS[SOURCECRS[{crs}],TARGETCRS[GEOGCRS[\"WGS 84\",\
             DATUM[\"World Geodetic System 1984\",ELLIPSOID[\"WGS 84\",6378137,298.257223563]],\
             {DEGREES}]],ABRIDGEDTRANSFORMATION[\"unknown\",\
             METHOD[\"Position Vector transformation (geog2D domain)\"]{parameters}]]"
        ))
    }

    /// The name, the datum and the prime meridian of longitudes and latitudes.
    fn base(&self) -> Result<String> {
        let (a, flattening) = self.ellipsoid()?;
        let names = [
            "geographic_crs_name",
            "horizontal_datum_name",
            "reference_ellipsoid_name",
        ];
        let names = names.map(|name| self.name(name));
        // Nothing else has the ellipsoid of WGS 84.
        let usual = inverse_flattening(WGS_84_AXES);
        let is_usual = a == WGS_84_AXES.0 && (flattening - usual).abs() < 1e-6;
        let is_wgs_84 = is_usual && names[..2] == [None, None] && self.0.get("towgs84").is_none();
        let other = if is_wgs_84 { "WGS 84" } else { "unknown" };
        let [name, datum, ellipsoid] = names.map(|name| quoted(name.unwrap_or(other)));
        let meridian = self.number(&["longitude_of_prime_meridian"])?.unwrap_or(0.);
        let place = if meridian == 0. {
            "Greenwich"
        } else {
            "unknown"
        };
        let place = quoted(self.name("prime_meridian_name").unwrap_or(place));
        Ok(format!(
            "{name},DATUM[{datum},ELLIPSOID[{ellipsoid},{a},{flattening},{METRE}]],\
             PRIMEM[{place},{meridian},{DEGREE}]"
        ))
    }

    /// The longer half axis in metres, and the inverse flattening.
    fn ellipsoid(&self) -> Result<(f64, f64)> {
        let metres = |names: &[&str]| -> Result<Option<f64>> {
            let length = self.number(names)?;
            // Some files have kilometres.
            Ok(length.map(|length| if length < 1e4 { length * 1e3 } else { length }))
        };
        if let Some(a) = metres(&["semi_major_axis", "earth_radius"])? {
            let flattening = self.number(&["inverse_flattening"])?;
            if let Some(f) = flattening {
                ensure!(f >= 0., "its inverse_flattening is negative");
            }
            let flattening = flattening.filter(|number| *number > 0.);
            let b = metres(&["semi_minor_axis"])?.unwrap_or(a);
            return Ok((a, flattening.unwrap_or_else(|| inverse_flattening((a, b)))));
        }
        let names = [
            "horizontal_datum_name",
            "geographic_crs_name",
            "reference_ellipsoid_name",
        ];
        let names: Vec<_> = names.iter().filter_map(|name| self.name(name)).collect();
        let axes = match names.first() {
            // As all other programs do.
            None => WGS_84_AXES,
            Some(first) => {
                let mut known = names
                    .iter()
                    .filter_map(|name| tables::named(&plain(name), |_| true));
                let known = known.next();
                known
                    .with_context(|| format!("the size of the Earth in {first} is not known"))?
                    .axes
            }
        };
        Ok((axes.0, inverse_flattening(axes)))
    }

    /// What WKT calls a projection, with its parameters.
    fn projection(&self, name: &str, unit: Option<Unit>) -> Result<(&'static str, Parameters)> {
        let latitude = || self.needed(&["latitude_of_projection_origin"]);
        // Some files have the name that other projections use for it.
        let longitude = || {
            self.needed(&[
                "longitude_of_projection_origin",
                "longitude_of_central_meridian",
                "straight_vertical_longitude_from_pole",
            ])
        };
        let origin = || -> Result<Parameters> {
            Ok(vec![(LATITUDE, latitude()?), (LONGITUDE, longitude()?)])
        };
        let scale = [
            "scale_factor_at_projection_origin",
            "scale_factor_at_central_meridian",
        ];
        let scale = self.number(&scale)?;
        let scaled = || -> Result<Parameters> {
            Ok([origin()?, vec![(SCALE, scale.unwrap_or(1.))]].concat())
        };
        let height = || self.needed(&["perspective_point_height"]);
        let parallels = self.numbers("standard_parallel")?;
        let parallel = || match parallels.as_deref() {
            Some(&[one]) => Ok(Some(one)),
            None => Ok(None),
            Some(_) => bail!("its standard_parallel has several numbers"),
        };
        // These are in the unit of the coordinates.
        let metres = match unit {
            Some(Unit::Length(metres)) => metres,
            Some(Unit::Angle(degrees)) if name == "geostationary" => {
                degrees.to_radians() * height()?
            }
            _ => 1.,
        };
        let x = self.number(&["false_easting"])?.unwrap_or(0.) * metres;
        let y = self.number(&["false_northing"])?.unwrap_or(0.) * metres;

        let (method, mut parameters) = match name {
            "albers_conical_equal_area" | "lambert_conformal_conic" => {
                let parallels = parallels.context("its standard_parallel is missing")?;
                ensure!(
                    parallels.len() < 3,
                    "its standard_parallel has too many numbers"
                );
                let method = match name.starts_with('a') {
                    true => "Albers Equal Area",
                    false => "Lambert Conic Conformal (2SP)",
                };
                let parameters = vec![
                    ("Latitude of false origin", latitude()?),
                    ("Longitude of false origin", longitude()?),
                    ("Latitude of 1st standard parallel", parallels[0]),
                    (
                        "Latitude of 2nd standard parallel",
                        parallels[parallels.len() - 1],
                    ),
                    ("Easting at false origin", x),
                    ("Northing at false origin", y),
                ];
                return Ok((method, parameters));
            }
            "azimuthal_equidistant" => ("Modified Azimuthal Equidistant", origin()?),
            "lambert_azimuthal_equal_area" => ("Lambert Azimuthal Equal Area", origin()?),
            "orthographic" => ("Orthographic", origin()?),
            "stereographic" => ("Stereographic", scaled()?),
            "transverse_mercator" => ("Transverse Mercator", scaled()?),
            "polar_stereographic" => match parallel()? {
                None => ("Polar Stereographic (variant A)", scaled()?),
                Some(parallel) => {
                    // Some files have the parallel without the sign of the south.
                    let pole = self.number(&["latitude_of_projection_origin"])?;
                    let parallel = parallel.copysign(pole.unwrap_or(parallel));
                    let parameters = vec![
                        ("Latitude of standard parallel", parallel),
                        ("Longitude of origin", longitude()?),
                    ];
                    ("Polar Stereographic (variant B)", parameters)
                }
            },
            "mercator" if scale.is_some() => {
                let parameters = [
                    (LATITUDE, 0.),
                    (LONGITUDE, longitude()?),
                    (SCALE, scale.unwrap_or(1.)),
                ];
                ("Mercator (variant A)", parameters.to_vec())
            }
            "mercator" | "lambert_cylindrical_equal_area" => {
                let method = match name.starts_with('m') {
                    true => "Mercator (variant B)",
                    false => "Lambert Cylindrical Equal Area",
                };
                ensure!(
                    scale.is_none(),
                    "its parallel is not given, but only its scale"
                );
                let parallel = parallel()?.unwrap_or(0.);
                let name = "Latitude of 1st standard parallel";
                (method, vec![(name, parallel), (LONGITUDE, longitude()?)])
            }
            "sinusoidal" => ("Sinusoidal", vec![(LONGITUDE, longitude()?)]),
            "geostationary" => {
                let latitude = self
                    .number(&["latitude_of_projection_origin"])?
                    .unwrap_or(0.);
                ensure!(latitude == 0., "the satellite is not above the equator");
                let axis = |name| self.text(name).map(str::to_ascii_lowercase);
                let sweep = match (axis("sweep_angle_axis"), axis("fixed_angle_axis")) {
                    (Some(axis), _) => axis,
                    (None, Some(axis)) => match axis.as_str() {
                        "x" => "y".to_owned(),
                        "y" => "x".to_owned(),
                        _ => bail!("its fixed_angle_axis is {axis}"),
                    },
                    (None, None) => bail!("its sweep_angle_axis is missing"),
                };
                let method = match sweep.as_str() {
                    "x" => "Geostationary Satellite (Sweep X)",
                    "y" => "Geostationary Satellite (Sweep Y)",
                    _ => bail!("its sweep_angle_axis is {sweep}"),
                };
                (
                    method,
                    vec![(LONGITUDE, longitude()?), ("Satellite Height", height()?)],
                )
            }
            "vertical_perspective" => {
                let parameters = vec![
                    ("Latitude of topocentric origin", latitude()?),
                    ("Longitude of topocentric origin", longitude()?),
                    ("Ellipsoidal height of topocentric origin", 0.),
                    ("Viewpoint height", height()?),
                ];
                ("Vertical Perspective", parameters)
            }
            // This also needs the direction of its axes, for which there is no attribute.
            "oblique_mercator" => bail!("it does not say where its axes point"),
            _ => bail!("no projection has this name"),
        };
        parameters.extend([("False easting", x), ("False northing", y)]);
        Ok((method, parameters))
    }
}

#[cfg(test)]
mod tests {
    use super::{super::Transformation, *};
    use crate::crs::factor;
    use geo::Coord;
    use serde_json::json;

    fn read(attributes: Value, unit: Option<Unit>) -> Result<String> {
        describe(attributes.as_object().unwrap(), unit).unwrap()
    }

    #[test]
    fn climate_data_say_what_their_coordinates_mean() {
        let of = |attributes| read(attributes, None).unwrap();
        assert_eq!(
            of(json!({"grid_mapping_name": "latitude_longitude"})),
            "EPSG:4326"
        );
        let nad83 = json!({
            "grid_mapping_name": "latitude_longitude", "geographic_crs_name": "NAD83",
            "semi_major_axis": 6378137., "inverse_flattening": 298.257222101,
        });
        assert_eq!(of(nad83), "EPSG:4269");
        // The parallel has the wrong sign, as in some files. Numbers can be texts.
        let ice = json!({
            "grid_mapping_name": "Polar_Stereographic", "standard_parallel": "71",
            "straight_vertical_longitude_from_pole": "0.0", "latitude_of_projection_origin": [-90],
        });
        assert_eq!(of(ice), "EPSG:3031");

        // The first is a weather model of the United States, the second one of Europe, and the
        // third a satellite above South America. The expected numbers are those of PROJ.
        let sphere = 6_371_229.;
        let hrrr = json!({
            "grid_mapping_name": "lambert_conformal_conic", "standard_parallel": [38.5, 38.5],
            "longitude_of_central_meridian": 262.5, "latitude_of_projection_origin": 38.5,
            "earth_radius": sphere,
        });
        let rotated = json!({
            "grid_mapping_name": "rotated_latitude_longitude", "grid_north_pole_latitude": 39.25,
            "grid_north_pole_longitude": -162., "earth_radius": sphere / 1000.,
        });
        let goes = json!({
            "grid_mapping_name": "geostationary", "perspective_point_height": 35_786_023.,
            "longitude_of_projection_origin": -75., "sweep_angle_axis": "x",
            "semi_major_axis": 6_378_137., "semi_minor_axis": 6_356_752.31414,
        });
        for (attributes, (x, y), expected) in [
            (hrrr, (-100., 40.), (-213005.6144, 169710.5843)),
            (rotated, (12., 55.), (-3.4473589, 4.3898109)),
            (goes, (-60., -20.), (1523184.4657, -2130217.3581)),
        ] {
            let crs = Crs::read(&of(attributes)).unwrap();
            let base = Crs::read(&crs.base()).unwrap();
            let way = Transformation::new(&base, &crs).unwrap();
            let found = way.apply(Coord { x, y }).unwrap();
            let is_near = |one: f64, other: f64| (one - other).abs() < 1e-3;
            assert!(
                is_near(found.x, expected.0) && is_near(found.y, expected.1),
                "{found:?}"
            );
        }
    }

    #[test]
    fn coordinates_can_have_other_units_than_the_crs() {
        let size = |text: &str| Unit::read(text).unwrap();
        assert_eq!(size("degrees_east"), Unit::Angle(1.));
        assert_eq!(size("Meters"), Unit::Length(1.));
        for text in ["100 km", "100km", "1e2 kilometers", "1e3 hm"] {
            assert_eq!(size(text), Unit::Length(100_000.), "{text}");
        }
        assert_eq!(size("rad"), Unit::Angle(1_f64.to_degrees()));
        for text in [
            "1e-6 rad",
            "microradian",
            "microradians",
            "\u{b5}rad",
            "urad",
        ] {
            assert_eq!(size(text), Unit::Angle(1e-6_f64.to_degrees()), "{text}");
        }
        assert_eq!(size("15 arcsec"), Unit::Angle(15. / 3600.));
        for text in [
            "",
            "1",
            "K",
            "km2",
            "0 m",
            "-1 m",
            "nan m",
            "inf m",
            "degree_celsius",
        ] {
            assert_eq!(Unit::read(text), None, "{text}");
        }
        assert_eq!(Unit::read("seconds since 1970-01-01"), None);

        let km = Some(size("km"));
        let ice = "EPSG:3413";
        assert_eq!(factor(ice, km).unwrap(), 1000.);
        assert_eq!(factor(ice, None).unwrap(), 1.);
        assert_eq!(factor("somewhere", km).unwrap(), 1.);
        // Both kinds of feet are mixed up everywhere.
        assert_eq!(factor("EPSG:2229", Some(size("ft"))).unwrap(), 1.);
        assert!(factor(ice, Some(size("degrees"))).is_err());
        assert!(factor("EPSG:4326", km).is_err());
        let small = Some(size("arcsec"));
        assert_eq!(factor("EPSG:4326", small).unwrap(), 1. / 3600.);
        // Every program calls longitudes in grads `degrees_east`.
        let paris = "EPSG:4807";
        assert_eq!(factor(paris, Some(size("degrees_east"))).unwrap(), 1.);
        let grads = factor(paris, Some(size("rad"))).unwrap();
        assert!((grads - 200. / std::f64::consts::PI).abs() < 1e-12);

        // The offsets of a map are in the unit of the coordinates.
        let map = json!({
            "grid_mapping_name": "lambert_azimuthal_equal_area", "false_easting": 4321,
            "false_northing": 3210, "latitude_of_projection_origin": 52,
            "longitude_of_projection_origin": 10, "geographic_crs_name": "ETRS89",
            "semi_major_axis": 6378137, "inverse_flattening": 298.257222101,
        });
        assert_eq!(read(map, km).unwrap(), "EPSG:3035");
        // Satellites measure angles.
        let goes = json!({
            "grid_mapping_name": "geostationary", "perspective_point_height": 35_786_023.,
            "longitude_of_projection_origin": -75., "fixed_angle_axis": "y",
        });
        let radians = Some(size("radian"));
        let goes = read(goes, radians).unwrap();
        assert!(goes.contains("Sweep X"), "{goes}");
        let height = factor(&goes, radians).unwrap();
        assert!((height - 35_786_023.).abs() < 1e-6, "{height}");
    }

    #[test]
    fn a_grid_mapping_must_say_enough() {
        let nothing = json!({"long_name": "a variable without a meaning"});
        assert!(describe(nothing.as_object().unwrap(), None).is_none());
        for (attributes, fault) in [
            (
                json!({"grid_mapping_name": "albert"}),
                "no projection has this name",
            ),
            (
                json!({"grid_mapping_name": "sinusoidal"}),
                "longitude_of_projection_origin is missing",
            ),
            (
                json!({"grid_mapping_name": "mercator", "longitude_of_projection_origin": "west"}),
                "longitude_of_projection_origin is not a number",
            ),
            (
                json!({"grid_mapping_name": "mercator", "longitude_of_projection_origin": [1, 2]}),
                "longitude_of_projection_origin has several numbers",
            ),
            (
                json!({
                    "grid_mapping_name": "latitude_longitude", "geographic_crs_name": "Atlantis",
                }),
                "the size of the Earth in Atlantis is not known",
            ),
            (
                json!({"grid_mapping_name": "latitude_longitude", "towgs84": [1, 2]}),
                "towgs84 has 2 numbers",
            ),
        ] {
            let error = format!("{:#}", read(attributes, None).unwrap_err());
            assert!(error.ends_with(fault), "{error}");
        }
    }

    #[test]
    fn a_grid_mapping_can_have_its_own_way_to_wgs_84() {
        let attributes = |shift: Value| {
            json!({
                "grid_mapping_name": "latitude_longitude", "horizontal_datum_name": "Atlantis",
                "semi_major_axis": 6377397.155, "inverse_flattening": 299.1528128,
                "towgs84": shift,
            })
        };
        let moved = |shift: Value| {
            let crs = Crs::read(&read(attributes(shift), None).unwrap()).unwrap();
            let way = Transformation::new(&crs, &Crs::read("EPSG:4326").unwrap()).unwrap();
            way.apply(Coord { x: 13., y: 52. }).unwrap()
        };
        let same = "+proj=longlat +ellps=bessel +towgs84=598.1,73.7,418.2,0.202,0.045,-2.455,6.7";
        let same = Transformation::new(&Crs::read(same).unwrap(), &Crs::read("EPSG:4326").unwrap());
        let expected = same.unwrap().apply(Coord { x: 13., y: 52. }).unwrap();
        let found = moved(json!([598.1, 73.7, 418.2, 0.202, 0.045, -2.455, 6.7]));
        let distance = (found.x - expected.x).hypot(found.y - expected.y);
        assert!(
            distance < 1e-9 && (found.x - 13.).abs() > 1e-3,
            "{found:?} {expected:?}"
        );
        // These can also be a text, and only three of them.
        let short = moved(json!("598.1, 73.7, 418.2"));
        assert_ne!(short, found);
        assert_eq!(short, moved(json!([598.1, 73.7, 418.2, 0, 0, 0, 0])));
        let wkt = read(attributes(json!([1, 2, 3, 0, 0, 0, 1.05])), None).unwrap();
        assert!(
            wkt.contains(r#"PARAMETER["Scale difference",1.00000105]"#),
            "{wkt}"
        );
    }
}
