//! Describes the CRS of a GeoTIFF as WKT if its keys have no EPSG code for it.
use crate::{
    crs::{self, Geographic},
    geotiff_crs::{GeoKeys, USER_DEFINED},
};

const MODEL: u16 = 1024;
const CITATION: u16 = 1026;
const GEOGRAPHIC_CRS: u16 = 2048;
const GEOGRAPHIC_CITATION: u16 = 2049;
const DATUM: u16 = 2050;
const PRIME_MERIDIAN: u16 = 2051;
const ANGULAR_UNIT: u16 = 2054;
const ANGULAR_UNIT_SIZE: u16 = 2055;
const ELLIPSOID: u16 = 2056;
const SEMI_MAJOR_AXIS: u16 = 2057;
const SEMI_MINOR_AXIS: u16 = 2058;
const INVERSE_FLATTENING: u16 = 2059;
const PRIME_MERIDIAN_LONGITUDE: u16 = 2061;
const TO_WGS84: u16 = 2062;
const PROJECTED_CITATION: u16 = 3073;
const PROJECTION: u16 = 3074;
const METHOD: u16 = 3075;
const LINEAR_UNIT: u16 = 3076;
const LINEAR_UNIT_SIZE: u16 = 3077;
const PARALLEL_1: u16 = 3078;
const PARALLEL_2: u16 = 3079;
const RECTIFIED_GRID_ANGLE: u16 = 3096;
const AZIMUTH: u16 = 3094;
/// Files use the keys of the natural origin, the false origin or the center as they like.
const LONGITUDE: [u16; 3] = [3080, 3084, 3088];
const LATITUDE: [u16; 3] = [3081, 3085, 3089];
const EASTING: [u16; 3] = [3082, 3090, 3086];
const NORTHING: [u16; 3] = [3083, 3091, 3087];
const SCALE: [u16; 2] = [3092, 3093];
const POLE_LONGITUDE: u16 = 3095;

/// The CRS as WKT, or its code if it has one. `None` if the keys are not understood.
pub(crate) fn describe(keys: &GeoKeys) -> Option<String> {
    let described = match keys.number(MODEL)? {
        1 => projected(keys),
        2 => geographic(keys, false).map(|(wkt, _)| wkt),
        _ => None,
    }
    .filter(|wkt| crs::Crs::read(wkt).is_ok());
    // ArcGIS and GDAL add the WKT of projections that GeoTIFF has no keys for.
    let noted = || {
        let texts = [PROJECTED_CITATION, CITATION].map(|key| keys.text(key));
        let mut wkt = texts.iter().flatten().filter_map(|text| {
            let (_, wkt) = text.split_once("ESRI PE String = ")?;
            Some(wkt.trim_end_matches(['|', ' ']).to_owned())
        });
        wkt.next()
    };
    let wkt = described.or_else(noted)?;
    Some(crs::code(&wkt).unwrap_or(wkt))
}

/// The linear unit of a projected GeoTIFF in metres, if specified and known.
pub(crate) fn linear_unit_meters(keys: &GeoKeys) -> Option<f64> {
    match keys.number(LINEAR_UNIT) {
        None => Some(1.),
        Some(USER_DEFINED) => keys
            .double(LINEAR_UNIT_SIZE)
            .filter(|m| m.is_finite() && *m > 0.),
        Some(code) => UNITS.iter().find(|unit| unit.0 == code).map(|unit| unit.2),
    }
}

/// A text of the file as a name in the WKT.
fn quoted(text: Option<&str>) -> String {
    let text = text.map_or("", |text| text.trim_matches(['|', ' ']));
    let is_name = !text.is_empty() && !text.contains(" = ") && !text.contains(char::is_control);
    let text = if is_name { text } else { "unknown" };
    format!("\"{}\"", text.replace('"', "'"))
}

/// The part of a text such as `GCS Name = NAD83|Primem = Greenwich||`.
fn part<'a>(text: Option<&'a str>, name: &str) -> Option<&'a str> {
    let mut parts = text?.split('|').filter_map(|part| part.split_once(" = "));
    parts.find(|part| part.0.trim() == name).map(|part| part.1)
}

/// The ellipsoids in the dataset of EPSG that a file may name by number: the longer half axis in
/// metres, and the shorter one or the inverse flattening.
const ELLIPSOIDS: [(u16, f64, f64); 39] = [
    (1024, 6378137., 298.257222101),
    (1025, 6378136.5, 298.2564151),
    (7001, 6377563.396, 299.3249646),
    (7002, 6377340.189, 299.3249646),
    (7003, 6378160., 298.25),
    (7004, 6377397.155, 299.1528128),
    (7005, 6377492.018, 299.1528128),
    (7006, 6377483.865, 299.1528128),
    (7008, 6378206.4, 6356583.8),
    (7010, 6378300.789, 6356566.435),
    (7011, 6378249.2, 6356515.),
    (7012, 6378249.145, 293.465),
    (7013, 6378249.145, 293.4663077),
    (7014, 6378249.2, 293.46598),
    (7015, 6377276.345, 300.8017),
    (7016, 6377298.556, 300.8017),
    (7018, 6377304.063, 300.8017),
    (7019, 6378137., 298.257222101),
    (7020, 6378200., 298.3),
    (7021, 6378160., 298.247),
    (7022, 6378388., 297.),
    (7024, 6378245., 298.3),
    (7025, 6378145., 298.25),
    (7029, 6378300., 296.),
    (7030, 6378137., 298.257223563),
    (7034, 6378249.144808011, 6356514.966204134),
    (7035, 6371000., 0.),
    (7036, 6378160., 298.247167427),
    (7041, 6378135., 298.257),
    (7043, 6378135., 298.26),
    (7044, 6377301.243, 300.8017255),
    (7045, 6377299.151, 300.8017255),
    (7046, 6377397.155, 299.1528128),
    (7047, 6370997., 0.),
    (7048, 6371007., 0.),
    (7049, 6378140., 298.257),
    (7050, 6378160., 298.25),
    (7053, 6378270., 297.),
    (7058, 6378273., 6356889.449),
];

/// The half axes of the ellipsoid that the file names itself.
fn own_axes(keys: &GeoKeys) -> Option<(f64, f64)> {
    let number = keys.number(ELLIPSOID);
    if let Some((_, a, second)) = ELLIPSOIDS.iter().find(|known| Some(known.0) == number) {
        return Some(crs::half_axes(*a, *second));
    }
    let a = keys
        .double(SEMI_MAJOR_AXIS)
        .filter(|a| a.is_finite() && *a > 0.)?;
    let b = match keys.double(INVERSE_FLATTENING) {
        Some(f) if f == 0. => Some(a),
        Some(f) if f.is_finite() && f > 1. => Some(a - a / f),
        Some(_) => return None,
        None => keys.double(SEMI_MINOR_AXIS),
    }?;
    if !(b.is_finite() && 0. < b && b <= a + 0.1) {
        return None;
    }
    Some((a, if (a - b).abs() < 0.1 { a } else { b }))
}

/// The CRS with the longitudes and latitudes of the file, or those that its map is based on. The
/// latter are in degrees. Also returns the degrees in the unit of all angles in the file.
fn geographic(keys: &GeoKeys, is_map: bool) -> Option<(String, f64)> {
    let code_in = |key| {
        let code = keys.number(key).map(u32::from);
        code.filter(|code| (1..u32::from(USER_DEFINED)).contains(code))
    };
    let mut code = code_in(GEOGRAPHIC_CRS);
    let mut known = match (code, code_in(DATUM)) {
        (Some(code), _) => Some(Geographic::of_code(code)?),
        (None, Some(datum)) => Some(Geographic::of_datum(datum)?),
        (None, None) => None,
    };
    let axes = own_axes(keys);
    let is_near = |one: (f64, f64), other: (f64, f64)| {
        (one.0 - other.0).abs() < 1. && (one.1 - other.1).abs() < 1.
    };
    if let (Some(system), Some(axes)) = (known, axes)
        && !is_near(system.axes, axes)
    {
        // Something else is meant. Some names stand for other systems than they used to.
        (known, code) = (None, None);
    }
    let (a, b) = known.map(|system| system.axes).or(axes)?;
    let unit = match keys.number(ANGULAR_UNIT) {
        None => {
            let known = known.filter(|_| code.is_some());
            known.map_or(1., |system| system.unit)
        }
        Some(9102 | 9122) => 1.,
        Some(9101) => 1_f64.to_degrees(),
        Some(9103) => 1. / 60.,
        Some(9104) => 1. / 3600.,
        Some(9105 | 9106) => 0.9,
        Some(USER_DEFINED) => keys.double(ANGULAR_UNIT_SIZE)?.to_degrees(),
        _ => return None,
    };
    let own_meridian = match (
        keys.double(PRIME_MERIDIAN_LONGITUDE),
        code_in(PRIME_MERIDIAN),
    ) {
        (Some(longitude), _) => Some(longitude * unit),
        (None, Some(number)) => Some(crs::meridian(number)?),
        (None, None) => None,
    };
    let meridian = match (known, own_meridian) {
        // The number of a datum also stands for its prime meridian. GDAL writes a wrong longitude
        // for that if the file has grads.
        (Some(system), _) if code.is_none() && system.meridian != 0. => {
            if own_meridian == Some(0.) {
                return None;
            }
            system.meridian
        }
        (_, Some(longitude)) => longitude,
        (known, None) => known.map_or(0., |system| system.meridian),
    };
    let citation = keys.text(GEOGRAPHIC_CITATION);
    let mut more = String::new();
    if let (None, Some(numbers)) = (known, keys.doubles(TO_WGS84)) {
        let mut all = [0.; 7];
        let count = numbers.len().min(7);
        all[..count].copy_from_slice(&numbers[..count]);
        more = format!(",TOWGS84[{}]", all.map(|v| v.to_string()).join(","));
    }
    let number = known
        .map(|system| system.datum)
        .filter(|number| *number != 0);
    let number = number
        .map(|number| crs::authority(number))
        .unwrap_or_default();
    let name = quoted(part(citation, "GCS Name").or(citation));
    let datum = quoted(part(citation, "Datum"));
    let ellipsoid = quoted(part(citation, "Ellipsoid"));
    let flattening = crs::inverse_flattening((a, b));
    let place = quoted(part(citation, "Primem").or((meridian == 0.).then_some("Greenwich")));
    let written = if is_map { 1. } else { unit };
    let (unit_name, size) = match written {
        1. => ("degree", 0.0174532925199433),
        0.9 => ("grad", 0.015707963267949),
        _ => ("unknown", written.to_radians()),
    };
    // All of it has a code if nothing is different.
    let code = code.filter(|_| {
        known.is_some_and(|system| (system.unit, system.meridian) == (written, meridian))
    });
    let code = code.map(crs::authority).unwrap_or_default();
    let wkt = format!(
        "GEOGCS[{name},DATUM[{datum},SPHEROID[{ellipsoid},{a},{flattening}]{more}{number}],\
         PRIMEM[{place},{meridian}],UNIT[\"{unit_name}\",{size}]{code}]"
    );
    Some((wkt, unit))
}

const AT_ORIGIN: &str = "latitude_of_origin central_meridian";
const SCALED: &str = "latitude_of_origin central_meridian scale_factor";
const AT_CENTER: &str = "latitude_of_center longitude_of_center";
const CONIC: &str =
    "latitude_of_center longitude_of_center standard_parallel_1 standard_parallel_2";
const OBLIQUE: &str =
    "latitude_of_center longitude_of_center azimuth rectified_grid_angle scale_factor";
/// The number of a projection in a GeoTIFF, and its name and parameters in WKT. False easting and
/// northing come after them.
const METHODS: [(u16, &str, &str); 23] = [
    (1, "Transverse_Mercator", SCALED),
    (3, "Hotine_Oblique_Mercator", OBLIQUE),
    (8, "Lambert_Conformal_Conic_2SP", TWO_PARALLELS),
    (9, "Lambert_Conformal_Conic_1SP", SCALED),
    (10, "Lambert_Azimuthal_Equal_Area", AT_CENTER),
    (11, "Albers_Conic_Equal_Area", CONIC),
    (12, "Azimuthal_Equidistant", AT_CENTER),
    (13, "Equidistant_Conic", CONIC),
    (14, "Stereographic", SCALED),
    (15, "Polar_Stereographic", SCALED),
    (16, "Oblique_Stereographic", SCALED),
    (18, "Cassini_Soldner", AT_ORIGIN),
    (19, "Gnomonic", AT_ORIGIN),
    (20, "Miller_Cylindrical", "longitude_of_center"),
    (21, "Orthographic", AT_ORIGIN),
    (22, "Polyconic", AT_ORIGIN),
    (23, "Robinson", "longitude_of_center"),
    (24, "Sinusoidal", "longitude_of_center"),
    (25, "VanDerGrinten", "central_meridian"),
    (26, "New_Zealand_Map_Grid", AT_ORIGIN),
    (27, "Transverse_Mercator_South_Orientated", SCALED),
    (28, "Cylindrical_Equal_Area", ON_PARALLEL),
    (9815, "Hotine_Oblique_Mercator_Azimuth_Center", OBLIQUE),
];
const TWO_PARALLELS: &str =
    "latitude_of_origin central_meridian standard_parallel_1 standard_parallel_2";
const ON_PARALLEL: &str = "standard_parallel_1 central_meridian";
const TRANSVERSE_MERCATOR: u16 = 1;
const MERCATOR: u16 = 7;
const POLAR_STEREOGRAPHIC: u16 = 15;
const EQUIRECTANGULAR: u16 = 17;

/// The code of a unit of lengths, its name, and how many metres it has.
const UNITS: [(u16, &str, f64); 17] = [
    (9001, "metre", 1.),
    (9002, "foot", 0.3048),
    (9003, "US survey foot", 12. / 39.37),
    (9005, "Clarke's foot", 0.3047972654),
    (9014, "fathom", 1.8288),
    (9030, "nautical mile", 1852.),
    (9031, "German legal metre", 1.0000135965),
    (9036, "kilometre", 1000.),
    (9037, "Clarke's yard", 0.9143917962),
    (9040, "British yard (Sears 1922)", 0.9143984146160287),
    (9041, "British foot (Sears 1922)", 0.3047994715386762),
    (9042, "British chain (Sears 1922)", 20.116765121552632),
    (9080, "Indian foot", 0.30479951024814694),
    (9084, "Indian yard", 0.9143985307444408),
    (9093, "Statute mile", 1609.344),
    (9094, "Gold Coast foot", 0.3047997101815088),
    (9096, "yard", 0.9144),
];

fn projected(keys: &GeoKeys) -> Option<String> {
    let (base, degree) = geographic(keys, true)?;
    let (unit, meters) = match keys.number(LINEAR_UNIT) {
        None => ("metre", 1.),
        Some(USER_DEFINED) => ("unknown", keys.double(LINEAR_UNIT_SIZE)?),
        Some(code) => {
            let unit = UNITS.iter().find(|unit| unit.0 == code)?;
            (unit.1, unit.2)
        }
    };
    let angle = |key| keys.double(key).map(|angle| angle * degree);
    let mut latitude = LATITUDE.into_iter().find_map(angle).unwrap_or(0.);
    let mut longitude = LONGITUDE.into_iter().find_map(angle).unwrap_or(0.);
    let first = |options: &[u16]| options.iter().find_map(|&key| keys.double(key));
    let mut easting = first(&EASTING).unwrap_or(0.);
    let mut northing = first(&NORTHING).unwrap_or(0.);
    let mut scale = first(&SCALE).unwrap_or(1.);
    let mut parallels = [PARALLEL_1, PARALLEL_2].map(angle);

    let method = match (keys.number(METHOD), keys.number(PROJECTION)) {
        (Some(method), _) => method,
        // The code of a UTM zone in the north or south.
        (None, Some(code @ (16001..=16060 | 16101..=16160))) => {
            latitude = 0.;
            longitude = f64::from(code % 100) * 6. - 183.;
            easting = 500_000. / meters;
            northing = if code < 16100 {
                0.
            } else {
                10_000_000. / meters
            };
            scale = 0.9996;
            TRANSVERSE_MERCATOR
        }
        _ => return None,
    };
    let (projection, parameters) = match method {
        MERCATOR => {
            if parallels[0].is_none() && latitude != 0. && scale == 1. {
                parallels[0] = Some(std::mem::take(&mut latitude)); // written by old software
            }
            match parallels[0] {
                Some(_) if latitude != 0. || scale != 1. => return None,
                Some(_) => ("Mercator_2SP", ON_PARALLEL),
                None => ("Mercator_1SP", SCALED),
            }
        }
        POLAR_STEREOGRAPHIC if scale == 1. && parallels[0].is_some() => {
            let p = parallels[0].unwrap();
            if (latitude.abs() - 90.).abs() <= 1e-8 && latitude * p < 0. {
                return None;
            }
            latitude = p;
            ("Polar_Stereographic", AT_ORIGIN)
        }
        POLAR_STEREOGRAPHIC if scale == 1. && (latitude.abs() - 90.).abs() > 1e-8 => {
            // The scale is right at this latitude and not at the pole.
            ("Polar_Stereographic", AT_ORIGIN)
        }
        EQUIRECTANGULAR if latitude == 0. => ("Equirectangular", ON_PARALLEL),
        _ => {
            let method = METHODS.iter().find(|known| known.0 == method)?;
            (method.1, method.2)
        }
    };
    if method == POLAR_STEREOGRAPHIC {
        longitude = angle(POLE_LONGITUDE).unwrap_or(longitude);
    }

    let azimuth = angle(AZIMUTH).unwrap_or(0.);
    let value = |name| match name {
        "latitude_of_origin" | "latitude_of_center" => latitude,
        "central_meridian" | "longitude_of_center" => longitude,
        "scale_factor" => scale,
        "standard_parallel_1" => parallels[0].unwrap_or(0.),
        "standard_parallel_2" => parallels[1].unwrap_or(0.),
        "azimuth" => azimuth,
        _ => angle(RECTIFIED_GRID_ANGLE).unwrap_or(azimuth),
    };
    let parameters = parameters.split(' ').map(|name| (name, value(name)));
    let parameters = parameters.chain([("false_easting", easting), ("false_northing", northing)]);
    let parameters = parameters.map(|(name, value)| format!(",PARAMETER[\"{name}\",{value}]"));
    let citation = [PROJECTED_CITATION, CITATION]
        .iter()
        .find_map(|&key| keys.text(key));
    let name = quoted(part(citation, "PCS Name").or(citation));
    Some(format!(
        "PROJCS[{name},{base},PROJECTION[\"{projection}\"]{},UNIT[\"{unit}\",{meters}]]",
        parameters.collect::<String>()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keys with a number, several doubles or a text each.
    fn keys(numbers: &[(u16, u16)], doubles: &[(u16, &[f64])], texts: &[(u16, &str)]) -> GeoKeys {
        let mut keys = GeoKeys {
            directory: vec![
                1,
                1,
                0,
                (numbers.len() + doubles.len() + texts.len()) as u16,
            ],
            doubles: Vec::new(),
            text: String::new(),
        };
        for &(key, number) in numbers {
            keys.directory.extend([key, 0, 1, number]);
        }
        for &(key, values) in doubles {
            let start = keys.doubles.len() as u16;
            keys.directory
                .extend([key, 34736, values.len() as u16, start]);
            keys.doubles.extend(values);
        }
        for &(key, text) in texts {
            let start = keys.text.len() as u16;
            keys.directory
                .extend([key, 34737, text.len() as u16, start]);
            keys.text.push_str(text);
        }
        keys
    }

    #[test]
    fn projections_without_a_code_become_wkt() {
        // The land surface products of MODIS, on a sphere.
        let unknown = "GCS Name = unknown|Datum = unknown|Ellipsoid = unknown|Primem = Greenwich||";
        let modis = keys(
            &[
                (1024, 1),
                (2048, 32767),
                (2050, 32767),
                (2054, 9102),
                (2056, 32767),
                (3072, 32767),
                (3074, 32767),
                (3075, 24),
                (3076, 9001),
            ],
            &[
                (2057, &[6371007.181]),
                (2058, &[6371007.181]),
                (2061, &[0.]),
                (3082, &[0.]),
                (3083, &[0.]),
                (3088, &[0.]),
            ],
            &[(1026, "MODIS|"), (2049, unknown)],
        );
        assert_eq!(
            describe(&modis).unwrap(),
            "PROJCS[\"MODIS\",GEOGCS[\"unknown\",DATUM[\"unknown\",SPHEROID[\"unknown\",6371007.181,0]],\
             PRIMEM[\"Greenwich\",0],UNIT[\"degree\",0.0174532925199433]],PROJECTION[\"Sinusoidal\"],\
             PARAMETER[\"longitude_of_center\",0],PARAMETER[\"false_easting\",0],\
             PARAMETER[\"false_northing\",0],UNIT[\"metre\",1]]"
        );

        // The land cover of the United States, on NAD83.
        let albers = keys(
            &[
                (1024, 1),
                (2048, 4269),
                (3072, 32767),
                (3074, 32767),
                (3075, 11),
                (3076, 9003),
            ],
            &[
                (3078, &[29.5]),
                (3079, &[45.5]),
                (3080, &[-96.]),
                (3081, &[23.]),
                (3082, &[1.5]),
                (3083, &[0.]),
            ],
            &[],
        );
        assert_eq!(
            describe(&albers).unwrap(),
            "PROJCS[\"unknown\",GEOGCS[\"unknown\",DATUM[\"unknown\",\
             SPHEROID[\"unknown\",6378137,298.257222101],AUTHORITY[\"EPSG\",\"6269\"]],\
             PRIMEM[\"Greenwich\",0],UNIT[\"degree\",0.0174532925199433],\
             AUTHORITY[\"EPSG\",\"4269\"]],\
             PROJECTION[\"Albers_Conic_Equal_Area\"],PARAMETER[\"latitude_of_center\",23],\
             PARAMETER[\"longitude_of_center\",-96],PARAMETER[\"standard_parallel_1\",29.5],\
             PARAMETER[\"standard_parallel_2\",45.5],PARAMETER[\"false_easting\",1.5],\
             PARAMETER[\"false_northing\",0],UNIT[\"US survey foot\",0.30480060960121924]]"
        );
    }

    #[test]
    fn known_systems_get_their_code() {
        let base = [(1024, 1), (2048, 32767), (2050, 6326), (3072, 32767)];
        let by_code = |code| keys(&[&base[..], &[(3074, code)]].concat(), &[], &[]);
        assert_eq!(describe(&by_code(16031)).unwrap(), "EPSG:32631");
        assert_eq!(describe(&by_code(16102)).unwrap(), "EPSG:32702");
        assert_eq!(describe(&by_code(16262)), None);
        let geographic = keys(&[(1024, 2), (2048, 32767), (2050, 6258)], &[], &[]);
        assert_eq!(describe(&geographic).unwrap(), "EPSG:4258");
        // Longitudes from Paris, once in grads and once in degrees.
        let paris = keys(&[(1024, 2), (2048, 4807)], &[], &[]);
        assert_eq!(describe(&paris).unwrap(), "EPSG:4807");
        let paris = keys(&[(1024, 2), (2048, 4807), (2054, 9102)], &[], &[]);
        let paris = describe(&paris).unwrap();
        assert!(
            paris.starts_with("GEOGCS[") && !paris.contains("\"4807\""),
            "{paris}"
        );

        // The name of a zone is not enough.
        let by_numbers = |scale: f64| {
            let doubles: &[(u16, &[f64])] = &[(3080, &[3.]), (3082, &[500_000.]), (3092, &[scale])];
            let method = [&base[..], &[(3075, 1)]].concat();
            describe(&keys(&method, doubles, &[(1026, "WGS 84 / UTM zone 31N|")])).unwrap()
        };
        assert_eq!(by_numbers(0.9996), "EPSG:32631");
        let other = by_numbers(0.9999);
        assert!(other.starts_with("PROJCS[\"WGS 84 / UTM zone 31N\",GEOGCS["));
        assert_eq!(crs::code(&other), None);

        // The map of France, whose base has no code in the file.
        let doubles: &[(u16, &[f64])] = &[
            (3078, &[49.]),
            (3079, &[44.]),
            (3082, &[700_000.]),
            (3083, &[6_600_000.]),
            (3084, &[3.]),
            (3085, &[46.5]),
            (3086, &[700_000.]),
            (3087, &[6_600_000.]),
        ];
        let datum = [
            (1024, 1),
            (2048, 32767),
            (2050, 6171),
            (3072, 32767),
            (3075, 8),
        ];
        assert_eq!(describe(&keys(&datum, doubles, &[])).unwrap(), "EPSG:2154");
    }

    #[test]
    fn what_nobody_can_know_is_left_out() {
        let sphere: &[(u16, &[f64])] = &[(2057, &[6371000.]), (2058, &[6371000.])];
        let nothing: &[(u16, &[f64])] = &[];
        for (axes, numbers, understood) in [
            (sphere, vec![(1024, 2), (2048, 32767)], true),
            (nothing, vec![(1024, 2), (2048, 32767)], false),
            (nothing, vec![(1024, 2), (2048, 32767), (2056, 7004)], true),
            (nothing, vec![(1024, 2), (2048, 32767), (2056, 7099)], false),
            (nothing, vec![(1024, 2), (2048, 31999)], false),
            // In grads, and with minutes and seconds as digits.
            (sphere, vec![(1024, 2), (2048, 32767), (2054, 9105)], true),
            (sphere, vec![(1024, 2), (2048, 32767), (2054, 9107)], false),
            // From Paris, and from nowhere.
            (sphere, vec![(1024, 2), (2048, 32767), (2051, 8903)], true),
            (sphere, vec![(1024, 2), (2048, 32767), (2051, 8950)], false),
            // The number of this datum means Paris, too.
            (nothing, vec![(1024, 2), (2048, 32767), (2050, 6807)], true),
            (
                nothing,
                vec![(1024, 2), (2048, 32767), (2050, 6807), (2051, 8901)],
                false,
            ),
            (nothing, vec![(1024, 1), (2048, 4326), (3075, 24)], true),
            (nothing, vec![(1024, 1), (2048, 4326), (3075, 2)], false),
            // In Indian yards, and in degrees.
            (
                nothing,
                vec![(1024, 1), (2048, 4326), (3075, 24), (3076, 9084)],
                true,
            ),
            (
                nothing,
                vec![(1024, 1), (2048, 4326), (3075, 24), (3076, 9102)],
                false,
            ),
            (nothing, vec![(1024, 3), (2048, 4326)], false),
        ] {
            let found = describe(&keys(&numbers, axes, &[]));
            assert_eq!(found.is_some(), understood, "{numbers:?}: {found:?}");
            // The engine must understand its own words.
            if let Some(found) = found {
                assert!(crs::Crs::read(&found).is_ok(), "{found}");
            }
        }

        // As GDAL writes it: the longitude of Paris in degrees, but multiplied as if in grads.
        let paris: &[(u16, &[f64])] = &[
            (2057, &[6378249.2]),
            (2059, &[293.466021293627]),
            (2061, &[0.03671310995113854]),
            (3080, &[0.]),
            (3081, &[51.99999999999999]),
            (3082, &[600000.]),
            (3083, &[200000.]),
            (3092, &[0.99987742]),
        ];
        let numbers = [
            (1024, 1),
            (2048, 32767),
            (2050, 6807),
            (2054, 9105),
            (3072, 32767),
            (3075, 9),
        ];
        assert_eq!(describe(&keys(&numbers, paris, &[])).unwrap(), "EPSG:27562");
        // The name of this datum once stood for one on the ellipsoid of Clarke.
        let numbers = [(1024, 2), (2048, 32767), (2050, 6702)];
        assert_eq!(describe(&keys(&numbers, &[], &[])).unwrap(), "EPSG:4702");
        let clarke: &[(u16, &[f64])] = &[(2057, &[6378249.145]), (2059, &[293.465])];
        let old = describe(&keys(&numbers, clarke, &[])).unwrap();
        assert!(
            old.contains("6378249.145,293.465]]") && !old.contains("AUTHORITY"),
            "{old}"
        );

        // A projection that GeoTIFF has no keys for.
        let wkt = "PROJCS[\"World_Mollweide\",GEOGCS[\"GCS_WGS_1984\"]]";
        let text = format!("ESRI PE String = {wkt}|");
        let mollweide = keys(&[(1024, 32767), (2048, 4326)], &[], &[(3073, &text)]);
        assert_eq!(describe(&mollweide).unwrap(), wkt);
    }

    #[test]
    fn the_ellipsoids_are_about_as_large_as_the_earth() {
        for (number, a, second) in ELLIPSOIDS {
            let (a, b) = crs::half_axes(a, second);
            assert!(6_355_000. < b && b <= a && a < 6_379_000., "{number}");
        }
        let numbers = ELLIPSOIDS.map(|ellipsoid| ellipsoid.0);
        assert!(numbers.is_sorted());
        let numbers = UNITS.map(|unit| unit.0);
        assert!(numbers.is_sorted());
    }

    #[test]
    fn geotiff_overrides_and_edge_cases() {
        // 1. find_crs must NOT short-circuit to EPSG:4807 (grads) when 2054=9102 (degrees) overrides it.
        let paris_deg = keys(&[(1024, 2), (2048, 4807), (2054, 9102)], &[], &[]);
        let found = crate::geotiff_crs::find_crs(None, Some(&paris_deg), None)
            .unwrap()
            .unwrap();
        assert!(
            found.starts_with("GEOGCS[") && !found.contains("\"4807\""),
            "{found}"
        );

        // 2. find_crs must NOT short-circuit to EPSG:32631 (m) when 3076=9036 (km) overrides linear unit,
        // while keeping EPSG:32631 when 3076=9001 (m) matches.
        let utm_m = keys(&[(1024, 1), (3072, 32631), (3076, 9001)], &[], &[]);
        assert_eq!(
            crate::geotiff_crs::find_crs(None, Some(&utm_m), None)
                .unwrap()
                .as_deref(),
            Some("EPSG:32631")
        );
        let utm_km = keys(&[(1024, 1), (3072, 32631), (3076, 9036)], &[], &[]);
        let found_km = crate::geotiff_crs::find_crs(None, Some(&utm_km), None)
            .ok()
            .flatten();
        assert_ne!(found_km.as_deref(), Some("EPSG:32631"));

        // 3. Large INVERSE_FLATTENING (> a/2) must not be treated as semi-minor axis; prolate must fail.
        let near_sphere = keys(
            &[(1024, 2), (2048, 32767)],
            &[(2057, &[6378137.]), (2059, &[5_000_000.])],
            &[],
        );
        let wkt = describe(&near_sphere).unwrap();
        assert!(crs::Crs::read(&wkt).unwrap().axes().1 > 6_378_130., "{wkt}");
        let prolate = keys(
            &[(1024, 2), (2048, 32767)],
            &[(2057, &[6378137.]), (2058, &[6390000.])],
            &[],
        );
        assert!(describe(&prolate).is_none());

        // 4. Polar Stereographic Variant B with lat_0=90 and std_parallel_1=71 must resolve to EPSG:3995.
        let pstere = keys(
            &[(1024, 1), (2048, 4326), (3072, 32767), (3075, 15)],
            &[(3081, &[90.]), (3078, &[71.]), (3092, &[1.])],
            &[],
        );
        assert_eq!(describe(&pstere).as_deref(), Some("EPSG:3995"));

        // 5. CT_ObliqueMercator without key 3096 must default rectified_grid_angle to azimuth (30), not 90.
        let omerc = keys(
            &[(1024, 1), (2048, 4326), (3072, 32767), (3075, 3)],
            &[
                (3089, &[40.]),
                (3088, &[10.]),
                (3094, &[30.]),
                (3092, &[0.9996]),
            ],
            &[],
        );
        let wkt = describe(&omerc).unwrap();
        assert!(wkt.contains("\"rectified_grid_angle\",30"), "{wkt}");
    }
}
