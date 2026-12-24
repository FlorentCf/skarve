//! Describes the CRS of a GeoTIFF as WKT if its keys have no EPSG code for it.
//!
//! Builds with GDAL ask GDAL instead, which has the whole EPSG dataset at hand.
use crate::geotiff_crs::{GeoKeys, USER_DEFINED};

const MODEL: u16 = 1024;
const CITATION: u16 = 1026;
const GEOGRAPHIC_CRS: u16 = 2048;
const GEOGRAPHIC_CITATION: u16 = 2049;
const DATUM: u16 = 2050;
const PRIME_MERIDIAN: u16 = 2051;
const ANGULAR_UNIT: u16 = 2054;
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

/// The CRS as WKT or EPSG code. `None` if it takes the EPSG dataset to understand the keys.
pub(crate) fn describe(keys: &GeoKeys) -> Option<String> {
    let described = match keys.number(MODEL)? {
        1 => projected(keys),
        2 => geographic(keys).map(|base| match base.code {
            Some(code) => format!("EPSG:{code}"),
            None => base.wkt,
        }),
        _ => None,
    };
    // ArcGIS and GDAL add the WKT of projections that GeoTIFF has no keys for.
    described.or_else(|| {
        let texts = [PROJECTED_CITATION, CITATION].map(|key| keys.text(key));
        let mut wkt = texts.iter().flatten().filter_map(|text| {
            let (_, wkt) = text.split_once("ESRI PE String = ")?;
            Some(wkt.trim_end_matches(['|', ' ']).to_owned())
        });
        wkt.next()
    })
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

struct Geographic {
    wkt: String,
    /// Its EPSG code, if there is one.
    code: Option<u16>,
}

/// The geographic CRS, which a projected one is based on.
fn geographic(keys: &GeoKeys) -> Option<Geographic> {
    if !matches!(keys.number(ANGULAR_UNIT), None | Some(9102 | 9122)) {
        return None; // not in degrees
    }
    let meridian = match (
        keys.double(PRIME_MERIDIAN_LONGITUDE),
        keys.number(PRIME_MERIDIAN),
    ) {
        (Some(longitude), _) => longitude,
        (None, None | Some(8901)) => 0.,
        _ => return None,
    };
    let is_code = |code: &u16| (1..USER_DEFINED).contains(code);
    let code = keys.number(GEOGRAPHIC_CRS).filter(is_code);
    let datum = keys.number(DATUM).filter(is_code);
    let known = SYSTEMS.iter().find(|system| match (code, datum) {
        (Some(code), _) => system.0 == code,
        (None, Some(datum)) => system.1 == datum,
        (None, None) => false,
    });
    if known.is_none() && code.or(datum).is_some() {
        return None; // its prime meridian could be another one
    }
    let code = known.map(|system| system.0).filter(|_| meridian == 0.);

    let citation = keys.text(GEOGRAPHIC_CITATION);
    let number = known.map(|system| system.2).or(keys.number(ELLIPSOID));
    let ellipsoid = ELLIPSOIDS
        .iter()
        .find(|ellipsoid| Some(ellipsoid.0) == number);
    let (ellipsoid, a, inverse_flattening) = match ellipsoid {
        Some(&(_, name, a, inverse_flattening)) => (Some(name), a, inverse_flattening),
        None => {
            let a = keys.double(SEMI_MAJOR_AXIS)?;
            let from_axes = |b: f64| if a - b < 0.1 { 0. } else { a / (a - b) };
            let given = keys.double(INVERSE_FLATTENING).filter(|f| f.is_finite());
            let inverse_flattening = given.or(keys.double(SEMI_MINOR_AXIS).map(from_axes))?;
            (part(citation, "Ellipsoid"), a, inverse_flattening)
        }
    };
    let mut shift = String::new();
    if let (None, Some(numbers)) = (known, keys.doubles(TO_WGS84)) {
        let mut all = [0.; 7];
        let count = numbers.len().min(7);
        all[..count].copy_from_slice(&numbers[..count]);
        shift = format!(",TOWGS84[{}]", all.map(|v| v.to_string()).join(","));
    }
    let name = quoted(part(citation, "GCS Name").or(citation));
    let datum = quoted(known.map(|system| system.3).or(part(citation, "Datum")));
    let ellipsoid = quoted(ellipsoid);
    let place = quoted(part(citation, "Primem").or((meridian == 0.).then_some("Greenwich")));
    let authority = code.map(|code| format!(",AUTHORITY[\"EPSG\",\"{code}\"]"));
    let authority = authority.unwrap_or_default();
    let wkt = format!(
        "GEOGCS[{name},DATUM[{datum},SPHEROID[{ellipsoid},{a},{inverse_flattening}]{shift}],\
         PRIMEM[{place},{meridian}],UNIT[\"degree\",0.0174532925199433]{authority}]"
    );
    Some(Geographic { wkt, code })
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

fn projected(keys: &GeoKeys) -> Option<String> {
    let base = geographic(keys)?;
    let (unit, meters) = match keys.number(LINEAR_UNIT) {
        None | Some(9001) => ("metre", 1.),
        Some(9002) => ("foot", 0.3048),
        Some(9003) => ("US survey foot", 12. / 39.37),
        Some(9036) => ("kilometre", 1000.),
        Some(USER_DEFINED) => ("unknown", keys.double(LINEAR_UNIT_SIZE)?),
        _ => return None,
    };
    let first = |options: &[u16]| options.iter().find_map(|&key| keys.double(key));
    let mut latitude = first(&LATITUDE).unwrap_or(0.);
    let mut longitude = first(&LONGITUDE).unwrap_or(0.);
    let mut easting = first(&EASTING).unwrap_or(0.);
    let mut northing = first(&NORTHING).unwrap_or(0.);
    let mut scale = first(&SCALE).unwrap_or(1.);
    let mut parallels = [PARALLEL_1, PARALLEL_2].map(|key| keys.double(key));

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
                Some(_) if latitude != 0. => return None,
                Some(_) => ("Mercator_2SP", ON_PARALLEL),
                None => ("Mercator_1SP", SCALED),
            }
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
        longitude = keys.double(POLE_LONGITUDE).unwrap_or(longitude);
    }
    let is_utm = method == TRANSVERSE_MERCATOR
        && (latitude, scale, easting, meters) == (0., 0.9996, 500_000., 1.);
    let zone = (longitude + 183.) / 6.;
    if is_utm && base.code == Some(4326) && zone.fract() == 0. && (1. ..=60.).contains(&zone) {
        match northing {
            0. => return Some(format!("EPSG:{}", 32600. + zone)),
            10_000_000. => return Some(format!("EPSG:{}", 32700. + zone)),
            _ => {}
        }
    }

    let value = |name| match name {
        "latitude_of_origin" | "latitude_of_center" => latitude,
        "central_meridian" | "longitude_of_center" => longitude,
        "scale_factor" => scale,
        "standard_parallel_1" => parallels[0].unwrap_or(0.),
        "standard_parallel_2" => parallels[1].unwrap_or(0.),
        "azimuth" => keys.double(AZIMUTH).unwrap_or(0.),
        _ => keys.double(RECTIFIED_GRID_ANGLE).unwrap_or(90.),
    };
    let parameters = parameters.split(' ').map(|name| (name, value(name)));
    let parameters = parameters.chain([("false_easting", easting), ("false_northing", northing)]);
    let parameters = parameters.map(|(name, value)| format!(",PARAMETER[\"{name}\",{value}]"));
    let citation = [PROJECTED_CITATION, CITATION]
        .iter()
        .find_map(|&key| keys.text(key));
    let name = quoted(part(citation, "PCS Name").or(citation));
    Some(format!(
        "PROJCS[{name},{},PROJECTION[\"{projection}\"]{},UNIT[\"{unit}\",{meters}]]",
        base.wkt,
        parameters.collect::<String>()
    ))
}

/// EPSG code, codes of the datum and ellipsoid, and name of the datum of the geographic systems
/// that others are based on most often. Their prime meridian is Greenwich.
const SYSTEMS: [(u16, u16, u16, &str); 139] = [
    (3906, 1031, 7004, "MGI_1901"),
    (4046, 1033, 7019, "Reseau_Geodesique_de_la_RDC_2005"),
    (4120, 6120, 7004, "Greek"),
    (4121, 6121, 7019, "Greek_Geodetic_Reference_System_1987"),
    (4123, 6123, 7022, "Kartastokoordinaattijarjestelma_1966"),
    (4124, 6124, 7004, "Rikets_koordinatsystem_1990"),
    (4128, 6128, 7008, "Madzansua"),
    (4129, 6129, 7008, "Observatario"),
    (4131, 6131, 7015, "Indian_1960"),
    (4141, 6141, 7019, "Israel_1993"),
    (4142, 6142, 7012, "Locodjo_1965"),
    (4144, 6144, 7015, "Kalianpur_1937"),
    (4145, 6145, 7044, "Kalianpur_1962"),
    (4146, 6146, 7045, "Kalianpur_1975"),
    (4147, 6147, 7024, "Hanoi_1972"),
    (4148, 6148, 7030, "Hartebeesthoek94"),
    (4149, 6149, 7004, "CH1903"),
    (4150, 6150, 7004, "CH1903+"),
    (4152, 6152, 7019, "NAD83_High_Accuracy_Reference_Network"),
    (
        4156,
        6156,
        7004,
        "System_of_the_Unified_Trigonometrical_Cadastral_Network",
    ),
    (4159, 6159, 7022, "European_Libyan_Datum_1979"),
    (4162, 6162, 7004, "Korean_Datum_1985"),
    (4163, 6163, 7030, "Yemen_National_Geodetic_Network_1996"),
    (4167, 6167, 7019, "New_Zealand_Geodetic_Datum_2000"),
    (
        4170,
        6170,
        7019,
        "Sistema_de_Referencia_Geocentrico_para_America_del_Sur_1995",
    ),
    (4171, 6171, 7019, "Reseau_Geodesique_Francais_1993_v1"),
    (4173, 6173, 7019, "IRENET95"),
    (4178, 6178, 7024, "Pulkovo_1942_83"),
    (4179, 6179, 7024, "Pulkovo_1942_58"),
    (4181, 6181, 7022, "Luxembourg_Reference_Frame"),
    (4188, 6188, 7001, "OSNI_1952"),
    (4189, 6189, 7019, "Red_Geodesica_Venezolana"),
    (4190, 6190, 7019, "Posiciones_Geodesicas_Argentinas_1998"),
    (4194, 6194, 7022, "Qoornoq_1927"),
    (4200, 6200, 7024, "Pulkovo_1995"),
    (4202, 6202, 7003, "Australian_Geodetic_Datum_1966"),
    (4203, 6203, 7003, "Australian_Geodetic_Datum_1984"),
    (4207, 6207, 7022, "Lisbon_1937"),
    (4209, 6209, 7013, "Arc_1950"),
    (4210, 6210, 7012, "Arc_1960"),
    (4214, 6214, 7024, "Beijing_1954"),
    (4215, 6215, 7022, "Reseau_National_Belge_1950"),
    (4218, 6218, 7022, "Bogota_1975"),
    (4221, 6221, 7022, "Campo_Inchauspe"),
    (4222, 6222, 7013, "Cape"),
    (4230, 6230, 7022, "European_Datum_1950"),
    (4231, 6231, 7022, "European_Datum_1987"),
    (4237, 6237, 7036, "Hungarian_Datum_1972"),
    (4238, 6238, 7021, "Indonesian_Datum_1974"),
    (4240, 6240, 7015, "Indian_1975"),
    (4245, 6245, 7018, "Kertau_1968"),
    (4248, 6248, 7022, "Provisional_South_American_Datum_1956"),
    (
        4258,
        6258,
        7019,
        "European_Terrestrial_Reference_System_1989",
    ),
    (4265, 6265, 7022, "Monte_Mario"),
    (4267, 6267, 7008, "North_American_Datum_1927"),
    (4269, 6269, 7019, "North_American_Datum_1983"),
    (4272, 6272, 7022, "New_Zealand_Geodetic_Datum_1949"),
    (4273, 6273, 7005, "NGO_1948"),
    (4274, 6274, 7022, "Datum_73"),
    (4275, 6275, 7011, "Nouvelle_Triangulation_Francaise"),
    (4277, 6277, 7001, "Ordnance_Survey_of_Great_Britain_1936"),
    (4283, 6283, 7019, "Geocentric_Datum_of_Australia_1994"),
    (4284, 6284, 7024, "Pulkovo_1942"),
    (4289, 6289, 7004, "Amersfoort"),
    (4293, 6293, 7046, "Schwarzeck"),
    (4299, 6299, 7002, "TM65"),
    (4301, 6301, 7004, "Tokyo"),
    (4312, 6312, 7004, "Militar-Geographische_Institut"),
    (4313, 6313, 7022, "Reseau_National_Belge_1972"),
    (4314, 6314, 7004, "Deutsches_Hauptdreiecksnetz"),
    (4322, 6322, 7043, "World_Geodetic_System_1972"),
    (4324, 6324, 7043, "WGS_72_Transit_Broadcast_Ephemeris"),
    (4326, 6326, 7030, "WGS_1984"),
    (4490, 1043, 1024, "China_2000"),
    (4555, 1045, 7024, "New_Beijing"),
    (4603, 6603, 7012, "Grenada_1953"),
    (4604, 6604, 7012, "Montserrat_1958"),
    (4605, 6605, 7012, "St_Kitts_1955"),
    (4608, 6608, 7008, "North_American_Datum_1927_1976"),
    (4609, 6609, 7008, "North_American_Datum_1927_CGQ77"),
    (4610, 6610, 7049, "Xian_1980"),
    (4611, 6611, 7022, "Hong_Kong_1980"),
    (4612, 6612, 7019, "Japanese_Geodetic_Datum_2000"),
    (4613, 6613, 7004, "Gunung_Segara"),
    (4615, 6615, 7022, "Porto_Santo_1936"),
    (4616, 6616, 7022, "Selvagem_Grande"),
    (4617, 6140, 7019, "NAD83_Canadian_Spatial_Reference_System"),
    (4618, 6618, 7050, "South_American_Datum_1969"),
    (4619, 6619, 7019, "SWEREF99"),
    (4657, 6657, 7051, "Reykjavik_1900"),
    (4658, 6658, 7022, "Hjorsey_1955"),
    (4659, 6659, 7019, "Islands_Net_1993"),
    (4661, 6661, 7019, "Latvian_geodetic_coordinate_system_1992"),
    (4669, 6126, 7019, "Lithuania_1994_ETRS89"),
    (4670, 6670, 7019, "Istituto_Geografico_Militaire_1995"),
    (
        4674,
        6674,
        7019,
        "Sistema_de_Referencia_Geocentrico_para_las_AmericaS_2000",
    ),
    (4683, 6683, 7008, "Philippine_Reference_System_1992"),
    (4686, 6686, 7019, "Marco_Geocentrico_Nacional_de_Referencia"),
    (4694, 6694, 7030, "Posiciones_Geodesicas_Argentinas_1994"),
    (4697, 6697, 7012, "IGC_1962_Arc_of_the_6th_Parallel_South"),
    (4737, 6737, 7019, "Korean_Geodetic_Datum_2002"),
    (4742, 6742, 7019, "Geodetic_Datum_of_Malaysia_2000"),
    (4747, 1421, 7019, "Greenland_1996"),
    (4754, 6754, 7022, "Libyan_Geodetic_Datum_2006"),
    (4755, 6755, 7030, "Datum_Geodesi_Nasional_1995"),
    (4756, 6756, 7030, "Vietnam_2000"),
    (
        4759,
        6759,
        7019,
        "NAD83_National_Spatial_Reference_System_2007",
    ),
    (4761, 6761, 7019, "Croatian_Terrestrial_Reference_System"),
    (4765, 6765, 7019, "Slovenia_Geodetic_Datum_1996"),
    (5252, 1057, 7019, "Turkish_National_Reference_Frame"),
    (5264, 1058, 7019, "Bhutan_National_Geodetic_Datum"),
    (5340, 1062, 7030, "Posiciones_Geodesicas_Argentinas_2007"),
    (5365, 1065, 7030, "Costa_Rica_2005"),
    (5451, 1070, 7008, "Ocotepeque_1935"),
    (5524, 1074, 7022, "Corrego_Alegre_1961"),
    (5527, 1075, 7050, "South_American_Datum_1969_96"),
    (5561, 1077, 7024, "Ukraine_2000"),
    (
        6318,
        1116,
        7019,
        "NAD83_National_Spatial_Reference_System_2011",
    ),
    (
        6322,
        1117,
        7019,
        "NAD83_National_Spatial_Reference_System_PA11",
    ),
    (6668, 1128, 7019, "Japanese_Geodetic_Datum_2011"),
    (6706, 1132, 7019, "Rete_Dinamica_Nazionale_2008"),
    (
        6783,
        1133,
        7019,
        "NAD83_Continuously_Operating_Reference_Station_1996",
    ),
    (
        7073,
        1113,
        7019,
        "Reseau_Geodesique_des_Terres_Australes_et_Antarctiques_Francaises_2007",
    ),
    (7683, 1159, 1025, "Geodezicheskaya_Sistema_Koordinat_2011"),
    (7844, 1168, 7019, "Geocentric_Datum_of_Australia_2020"),
    (
        8237,
        1193,
        7019,
        "North_American_Datum_of_1983_CSRS_version_2",
    ),
    (
        8240,
        1194,
        7019,
        "North_American_Datum_of_1983_CSRS_version_3",
    ),
    (
        8246,
        1195,
        7019,
        "North_American_Datum_of_1983_CSRS_version_4",
    ),
    (
        8252,
        1197,
        7019,
        "North_American_Datum_of_1983_CSRS_version_6",
    ),
    (
        8255,
        1198,
        7019,
        "North_American_Datum_of_1983_CSRS_version_7",
    ),
    (
        9470,
        1293,
        7030,
        "Sistem_Referensi_Geospasial_Indonesia_2013",
    ),
    (9777, 1312, 7019, "Reseau_Geodesique_Francais_1993_v2"),
    (9782, 1313, 7019, "Reseau_Geodesique_Francais_1993_v2b"),
    (10284, 1353, 7019, "ETRS89_DREF91_Realization_2016"),
    (
        10414,
        1365,
        7019,
        "North_American_Datum_of_1983_CSRS_version_8",
    ),
    (10690, 1391, 7019, "EUREF-FIN"),
    (10875, 1407, 7019, "ETRS89-NOR_EUREF89"),
    (
        10910,
        1414,
        7019,
        "California_Spatial_Reference_Network_epoch_2025_0_NAD83_2011",
    ),
    (
        10968,
        1422,
        7019,
        "North_American_Terrestrial_Reference_Frame_of_2022",
    ),
];

/// EPSG code, name, semi-major axis in meters and inverse flattening, or 0 for a sphere.
const ELLIPSOIDS: [(u16, &str, f64, f64); 38] = [
    (1024, "CGCS2000", 6_378_137., 298.257222101),
    (1025, "GSK-2011", 6_378_136.5, 298.2564151),
    (7001, "Airy 1830", 6_377_563.396, 299.3249646),
    (7002, "Airy Modified 1849", 6_377_340.189, 299.3249646),
    (7003, "Australian National Spheroid", 6_378_160., 298.25),
    (7004, "Bessel 1841", 6_377_397.155, 299.1528128),
    (7005, "Bessel Modified", 6_377_492.018, 299.1528128),
    (7007, "Clarke 1858", 6_378_293.64520876, 294.260676369261),
    (7008, "Clarke 1866", 6_378_206.4, 294.978698213898),
    (
        7010,
        "Clarke 1880 (Benoit)",
        6_378_300.789,
        293.466315538981,
    ),
    (7011, "Clarke 1880 (IGN)", 6_378_249.2, 293.466021293627),
    (7012, "Clarke 1880 (RGS)", 6_378_249.145, 293.465),
    (7013, "Clarke 1880 (Arc)", 6_378_249.145, 293.4663077),
    (
        7015,
        "Everest 1830 (1937 Adjustment)",
        6_377_276.345,
        300.8017,
    ),
    (
        7016,
        "Everest 1830 (1967 Definition)",
        6_377_298.556,
        300.8017,
    ),
    (7018, "Everest 1830 Modified", 6_377_304.063, 300.8017),
    (7019, "GRS 1980", 6_378_137., 298.257222101),
    (7020, "Helmert 1906", 6_378_200., 298.3),
    (7021, "Indonesian National Spheroid", 6_378_160., 298.247),
    (7022, "International 1924", 6_378_388., 297.),
    (7024, "Krassowsky 1940", 6_378_245., 298.3),
    (7029, "War Office", 6_378_300., 296.),
    (7030, "WGS 84", 6_378_137., 298.257223563),
    (7034, "Clarke 1880", 6_378_249.14480801, 293.466307655636),
    (7036, "GRS 1967", 6_378_160., 298.247167427),
    (7041, "Average Terrestrial System 1977", 6_378_135., 298.257),
    (
        7042,
        "Everest (1830 Definition)",
        6_377_299.36559538,
        300.801725543355,
    ),
    (7043, "WGS 72", 6_378_135., 298.26),
    (
        7044,
        "Everest 1830 (1962 Definition)",
        6_377_301.243,
        300.8017255,
    ),
    (
        7045,
        "Everest 1830 (1975 Definition)",
        6_377_299.151,
        300.8017255,
    ),
    (
        7046,
        "Bessel Namibia (GLM)",
        6_377_483.86528042,
        299.1528128,
    ),
    (7049, "IAG 1975", 6_378_140., 298.257),
    (7050, "GRS 1967 Modified", 6_378_160., 298.25),
    (7051, "Danish 1876", 6_377_019.27, 300.),
    (
        7055,
        "Clarke 1880 (international foot)",
        6_378_306.3696,
        293.466307655635,
    ),
    (7056, "Everest 1830 (RSO 1969)", 6_377_295.664, 300.8017),
    (7057, "International 1924 Authalic Sphere", 6_371_228., 0.),
    (7058, "Hughes 1980", 6_378_273., 298.279411123064),
];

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
            "PROJCS[\"unknown\",GEOGCS[\"unknown\",DATUM[\"North_American_Datum_1983\",\
             SPHEROID[\"GRS 1980\",6378137,298.257222101]],PRIMEM[\"Greenwich\",0],\
             UNIT[\"degree\",0.0174532925199433],AUTHORITY[\"EPSG\",\"4269\"]],\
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

        // The name of a zone is not enough.
        let by_numbers = |scale: f64| {
            let doubles: &[(u16, &[f64])] = &[(3080, &[3.]), (3082, &[500_000.]), (3092, &[scale])];
            let method = [&base[..], &[(3075, 1)]].concat();
            describe(&keys(&method, doubles, &[(1026, "WGS 84 / UTM zone 31N|")])).unwrap()
        };
        assert_eq!(by_numbers(0.9996), "EPSG:32631");
        let other = by_numbers(0.9999);
        assert!(other.starts_with("PROJCS[\"WGS 84 / UTM zone 31N\",GEOGCS["));
        assert_eq!(crate::proj_native::parse_crs(&other), None);
    }

    #[test]
    fn what_needs_the_epsg_dataset_is_left_out() {
        let sphere: &[(u16, &[f64])] = &[(2057, &[6371000.]), (2058, &[6371000.])];
        for (numbers, understood) in [
            (vec![(1024, 2), (2048, 32767)], true),
            (vec![(1024, 2), (2048, 32767), (2054, 9105)], false), // in grads
            (vec![(1024, 2), (2048, 4807)], false),                // from Paris
            (vec![(1024, 2), (2048, 32767), (2051, 8903)], false), // from Paris
            (vec![(1024, 2), (2048, 32767), (2050, 6807)], false),
            (vec![(1024, 1), (2048, 4326), (3075, 24)], true),
            (vec![(1024, 1), (2048, 4326), (3075, 2)], false),
            (
                vec![(1024, 1), (2048, 4326), (3075, 24), (3076, 9084)],
                false,
            ), // in Indian yards
            (vec![(1024, 3), (2048, 4326)], false),
        ] {
            let found = describe(&keys(&numbers, sphere, &[]));
            assert_eq!(found.is_some(), understood, "{numbers:?}: {found:?}");
        }
        // A projection that GeoTIFF has no keys for.
        let wkt = "PROJCS[\"World_Mollweide\",GEOGCS[\"GCS_WGS_1984\"]]";
        let text = format!("ESRI PE String = {wkt}|");
        let mollweide = keys(&[(1024, 32767), (2048, 4326)], &[], &[(3073, &text)]);
        assert_eq!(describe(&mollweide).unwrap(), wkt);
    }
}
