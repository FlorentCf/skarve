//! Two opinions besides our own: that of PROJ, which `scripts/crs_checks.py` writes to `tests`,
//! and the worked examples in the description of the methods by IOGP, its Guidance Note 7-2.
use super::{maps::MAPS, *};
use serde_json::json;

fn read(text: &str) -> Crs {
    Crs::read(text).unwrap_or_else(|error| panic!("{text}: {error:#}"))
}

fn moved(from: &Crs, to: &Crs, x: f64, y: f64) -> Coord {
    let way = Transformation::new(from, to).unwrap();
    way.apply(Coord { x, y }).unwrap()
}

/// How many metres two places are apart.
fn distance(crs: &Crs, one: Coord, other: Coord) -> f64 {
    let (mut east, mut north) = (one.x - other.x, one.y - other.y);
    if let Some(map) = &crs.map {
        return east.hypot(north) * map.unit;
    }
    east = within_half_a_turn(east * crs.unit) * (one.y * crs.unit).to_radians().cos();
    north *= crs.unit;
    east.hypot(north) * 111_320.
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|line| !line.starts_with('#'))
}

#[test]
fn places_are_where_proj_finds_them() {
    let mut kinds = std::collections::BTreeSet::new();
    for line in lines(include_str!("tests/points.txt")) {
        let (codes, places) = line.split_at(line.match_indices(' ').nth(1).unwrap().0);
        let [from, to] = [0, 1].map(|at| {
            let number = codes.split(' ').nth(at).unwrap().parse().unwrap();
            Crs::of_number(number).unwrap()
        });
        let numbers: Vec<f64> = places
            .split_whitespace()
            .map(|word| word.parse().unwrap())
            .collect();
        let [here, there] = [0, 2].map(|at| Coord {
            x: numbers[at],
            y: numbers[at + 1],
        });
        let kind = to.map.map_or("shift", |map| map.kind);
        let most = match kind {
            // PROJ has the size of the sphere for these from a series that ends early.
            "cea_sphere" | "laea_sphere" | "mill" | "vandg" => 1e-3,
            // The tables have the metres of a shift with four digits.
            "shift" => 2e-4,
            _ => 3e-5,
        };
        let far = distance(&to, moved(&from, &to, here.x, here.y), there);
        let back = distance(&from, moved(&to, &from, there.x, there.y), here);
        assert!(far < most && back < most, "{kind} {far} {back}: {line}");
        kinds.insert(kind);
    }
    // PROJ has these two, but does not find them by the number of a system.
    for (map, x, y, there_x, there_y) in [
        ("ESRI:54044", 20., 30., 1993046.337149, 3313267.823252),
        ("ESRI:54044", -72., 41.4, -6274730.484226, 4705731.417543),
        (
            "+proj=omerc +lat_0=20 +lat_1=-10 +lon_1=5 +lat_2=30 +lon_2=-30 +k=0.9996 +x_0=1000 \
             +y_0=2000 +ellps=WGS84",
            20.,
            30.,
            4086191.913089,
            1668771.784627,
        ),
    ] {
        let [from, to] = ["EPSG:4326", map].map(read);
        let [here, there] = [(x, y), (there_x, there_y)].map(Coord::from);
        let far = distance(&to, moved(&from, &to, x, y), there);
        let back = distance(&from, moved(&to, &from, there_x, there_y), here);
        assert!(far < 1e-5 && back < 1e-5, "{map}: {far} {back}");
        kinds.insert(to.map.unwrap().kind);
    }
    let all = MAPS.map(|(kind, _)| kind);
    assert_eq!(kinds.len(), all.len() + 1, "{kinds:?}");
    assert!(all.iter().all(|kind| kinds.contains(kind)), "{kinds:?}");
}

#[test]
fn the_examples_of_the_guidance_note_come_out() {
    // Degrees, minutes and seconds.
    let angle = |[degrees, minutes, seconds]: [f64; 3]| {
        let size = degrees.abs() + minutes / 60. + seconds / 3600.;
        size.copysign(degrees)
    };
    let sphere = "+proj=merc +R=6371007";
    let ortho = "+proj=ortho +ellps=WGS84 +lat_0=55 +lon_0=5";
    let half = [0., 30., 0.];
    for (from, to, longitude, latitude, x, y) in [
        // Lambert's cone with two parallels, with one, as in Belgium, and as in Michigan.
        (
            "EPSG:4267",
            "EPSG:32040",
            [-96., 0., 0.],
            [28., 30., 0.],
            2963503.91,
            254759.80,
        ),
        (
            "EPSG:4242",
            "EPSG:24200",
            [-76., 56., 37.26],
            [17., 55., 55.80],
            255966.58,
            142493.51,
        ),
        (
            "EPSG:4313",
            "EPSG:31300",
            [5., 48., 26.533],
            [50., 40., 46.461],
            251763.20,
            153034.13,
        ),
        (
            "EPSG:4267",
            "EPSG:6201",
            [-83., 10., 0.],
            [43., 45., 0.],
            2308335.75,
            160210.48,
        ),
        // Krovak's, that points to the south and west, to the north and east, and is modified.
        (
            "EPSG:4156",
            "EPSG:2065",
            [16., 50., 59.179],
            [50., 12., 32.442],
            1050538.63,
            568991.00,
        ),
        (
            "EPSG:4156",
            "EPSG:5514",
            [16., 50., 59.179],
            [50., 12., 32.442],
            -568991.00,
            -1050538.63,
        ),
        (
            "EPSG:5228",
            "EPSG:5516",
            [16., 50., 59.179],
            [50., 12., 32.442],
            -5568990.91,
            -6050538.71,
        ),
        // Mercator's with a scale, with a parallel, on a sphere, and that of the web.
        (
            "EPSG:4257",
            "EPSG:3002",
            [120., 0., 0.],
            [-3., 0., 0.],
            5009726.58,
            569150.82,
        ),
        (
            "EPSG:4284",
            "EPSG:3388",
            [53., 0., 0.],
            [53., 0., 0.],
            165704.29,
            5171848.07,
        ),
        (
            "+R=6371007",
            sphere,
            [-100., 20., 0.],
            [24., 22., 54.433],
            -11156569.90,
            2796869.94,
        ),
        (
            "EPSG:4326",
            "EPSG:3857",
            [-100., 20., 0.],
            [24., 22., 54.433],
            -11169055.58,
            2800000.00,
        ),
        // Cassini and Soldner's, and its hyperbolic one.
        (
            "EPSG:4302",
            "EPSG:30200",
            [-62., 0., 0.],
            [10., 0., 0.],
            66644.94,
            82536.22,
        ),
        (
            "EPSG:4748",
            "EPSG:3139",
            [179., 59., 39.6115],
            [-16., 50., 29.2435],
            1601528.90,
            1336966.01,
        ),
        // The transverse one, also to the south.
        (
            "EPSG:4277",
            "EPSG:27700",
            half,
            [50., 30., 0.],
            577274.99,
            69740.50,
        ),
        (
            "EPSG:4148",
            "EPSG:2053",
            [28., 16., 57.479],
            [-25., 43., 55.302],
            71984.49,
            2847342.74,
        ),
        // Oblique ones: Hotine's and Laborde's.
        (
            "EPSG:4298",
            "EPSG:29873",
            [115., 48., 19.8196],
            [5., 23., 14.1129],
            679245.73,
            596562.78,
        ),
        (
            "EPSG:4297",
            "EPSG:8441",
            [44., 27., 27.260],
            [-16., 11., 23.280],
            188333.848,
            1098841.091,
        ),
        // Stereographic ones: oblique, and at a pole with a scale, a parallel, and an offset there.
        (
            "EPSG:4289",
            "EPSG:28992",
            [6., 0., 0.],
            [53., 0., 0.],
            196105.283,
            557057.739,
        ),
        (
            "EPSG:4326",
            "EPSG:5041",
            [44., 0., 0.],
            [73., 0., 0.],
            3320416.75,
            632668.43,
        ),
        (
            "EPSG:4326",
            "EPSG:3032",
            [120., 0., 0.],
            [-75., 0., 0.],
            7255380.79,
            7053389.56,
        ),
        (
            "EPSG:4636",
            "EPSG:2985",
            [140., 4., 17.040],
            [-66., 36., 18.820],
            303169.52,
            244055.72,
        ),
        // The one with equal areas, and those with equal distances.
        (
            "EPSG:4258",
            "EPSG:3035",
            [5., 0., 0.],
            [50., 0., 0.],
            3962799.45,
            2999718.85,
        ),
        (
            "EPSG:4675",
            "EPSG:3993",
            [144., 38., 7.19265],
            [13., 20., 20.53846],
            37712.48,
            35242.00,
        ),
        (
            "EPSG:4675",
            "EPSG:3295",
            [138., 11., 34.908],
            [9., 35., 47.493],
            42665.90,
            65509.82,
        ),
        (
            "EPSG:4326",
            "EPSG:4087",
            [10., 0., 0.],
            [55., 0., 0.],
            1113194.91,
            6097230.31,
        ),
        // A city in the mountains, and the Earth from far away.
        (
            "EPSG:4686",
            "EPSG:6247",
            [-74., 15., 0.],
            [4., 48., 0.],
            80859.033,
            122543.174,
        ),
        (
            "EPSG:4326",
            ortho,
            [2., 7., 46.38],
            [53., 48., 33.82],
            -189011.711,
            -128640.567,
        ),
    ] {
        let from = read(&from.replace("+R", "+proj=longlat +R"));
        let there = moved(&from, &read(to), angle(longitude), angle(latitude));
        let far = (there.x - x).hypot(there.y - y);
        assert!(far < 0.012, "{to}: {there:?} is {far} away");
    }
}

#[test]
fn a_definition_is_the_system_that_it_describes() {
    let mut notations = std::collections::BTreeMap::new();
    for line in lines(include_str!("tests/notations.txt")) {
        let mut words = line.splitn(3, ' ');
        let [number, notation, text] = [(); 3].map(|()| words.next().unwrap());
        let listed = Crs::of_number(number.parse().unwrap()).unwrap();
        let crs = read(text);
        assert!(crs.is_same(&listed) && listed.is_same(&crs), "{line}");
        // Several numbers may stand for the same system. No name of a datum is no code.
        match crs.code() {
            Some(code) => assert!(read(&code).is_same(&listed), "{code}: {line}"),
            None => assert!(crs.datum.is_unknown(), "{line}"),
        }
        *notations.entry(notation).or_insert(0) += 1;
    }
    assert_eq!(notations.len(), 4);
    assert!(notations.values().all(|count| *count > 50), "{notations:?}");
}

/// The script and the engine must mean the same parameters.
#[test]
fn the_parameters_in_the_table_are_those_of_the_maps() {
    let text = include_str!("projected.txt");
    let head = text.lines().filter_map(|line| line.strip_prefix("#   "));
    let listed: Vec<_> = head.filter_map(|line| line.split_once(' ')).collect();
    assert_eq!(listed, MAPS);
}

#[test]
fn some_systems_are_right_where_proj_is_not() {
    let there = |from: &str, to: &str, x, y| moved(&read(from), &read(to), x, y);
    let is_near = |one: Coord, other: Coord, most: f64| {
        let far = (one.x - other.x).hypot(one.y - other.y);
        assert!(far < most, "{one:?} {other:?}");
    };
    // PROJ forgets to turn the older one of the maps of Belgium, and is 745 m away. Both have
    // other digits.
    let [old, new] = ["EPSG:31300", "EPSG:31370"].map(|to| there("EPSG:4313", to, 4.35, 50.85));
    is_near(old, new, 0.1);
    // It takes a scale for millionths, so that all of San Francisco is one point.
    let place = there("EPSG:6318", "EPSG:6996", -122.4, 37.8);
    is_near(place, there("EPSG:6318", "EPSG:7131", -122.4, 37.8), 1e-6);
    assert!((place.x - 48000.).abs() > 4000.);
    // EPSG's numbers for Kosovo are 1.6 km off, and one of its ways for Thailand 190 m. Here the
    // ways of the neighbours lead to about the same place: Serbia, North Macedonia and Cambodia.
    for (from, x, y, shift, most) in [
        (
            "EPSG:3906",
            21.17,
            42.66,
            "577.88,165.22,391.18,4.9145,-0.94729,-13.05098,7.78664",
            2.,
        ),
        (
            "EPSG:3906",
            21.17,
            42.66,
            "521.748,229.489,590.921,4.029,4.488,-15.521,-9.78",
            2.,
        ),
        ("EPSG:4240", 100.5, 13.75, "204.64,834.74,293.8", 20.),
    ] {
        let ellps = if from == "EPSG:3906" {
            "bessel"
        } else {
            "evrst30"
        };
        let neighbour = format!("+proj=longlat +ellps={ellps} +towgs84={shift}");
        let wgs_84 = read("EPSG:4326");
        let [one, other] = [from, &neighbour].map(|from| moved(&read(from), &wgs_84, x, y));
        let far = distance(&wgs_84, one, other);
        assert!(far < most, "{from}: {far}");
    }
}

#[test]
fn a_crs_in_degrees_is_known_in_any_notation() {
    let wkt1 = r#"GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563]],
        PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433]]"#;
    let mars = r#"GEOGCS["GCS_Mars_2000",DATUM["D_Mars_2000",SPHEROID["Mars_2000_IAU_IAG",
        3396190.0,169.8944472236118]],PRIMEM["Reference_Meridian",0.0],
        UNIT["Degree",0.0174532925199433]]"#;
    let paris = r#"GEOGCRS["NTF (Paris)",DATUM["Nouvelle Triangulation Francaise (Paris)",
        ELLIPSOID["Clarke 1880 (IGN)",6378249.2,293.466021293627,LENGTHUNIT["metre",1]]],
        PRIMEM["Paris",2.5969213,ANGLEUNIT["grad",0.015707963267949]],CS[ellipsoidal,2],
        AXIS["geodetic latitude (Lat)",north,ORDER[1],ANGLEUNIT["UNIT",SIZE]],
        AXIS["geodetic longitude (Lon)",east,ORDER[2],ANGLEUNIT["UNIT",SIZE]]]"#;
    let geocentric = r#"GEODCRS["WGS 84",DATUM["World Geodetic System 1984",ELLIPSOID["WGS 84",
        6378137,298.257223563,LENGTHUNIT["metre",1]]],PRIMEM["Greenwich",0,
        ANGLEUNIT["degree",0.0174532925199433]],CS[Cartesian,3],
        AXIS["(X)",geocentricX,ORDER[1],LENGTHUNIT["metre",1]]]"#;
    let in_grads = paris.replace("UNIT\",SIZE", "grad\",0.015707963267949");
    let in_degrees = paris.replace("UNIT\",SIZE", "degree (of arc)\",0.0174532925199433");
    let compound =
        format!(r#"COMPD_CS["WGS 84 + EGM2008",{wkt1},VERT_CS["EGM2008",UNIT["metre",1]]]"#);
    let projected = format!(
        r#"PROJCS["UTM",{wkt1},PROJECTION["Transverse_Mercator"],PARAMETER["scale_factor",0.9996],
        UNIT["metre",1]]"#
    );
    let json = |kind: &str, unit: &str| {
        json!({
            "type": kind,
            "datum": {"name": "World Geodetic System 1984", "ellipsoid":
                {"semi_major_axis": 6378137, "inverse_flattening": 298.257223563}},
            "coordinate_system": {"subtype": "ellipsoidal", "axis": [{"unit": unit}, {"unit": unit}]},
        })
    };
    let several = json!({"type": "CompoundCRS", "components": [json("GeographicCRS", "degree")]});
    for crs in [
        "EPSG:4326",
        "epsg:4979",
        "EPSG::4269",
        "EPSG:9518",
        " EPSG:4258 ",
        "+init=epsg:4326",
        "urn:ogc:def:crs:EPSG::4326",
        "http://www.opengis.net/def/crs/EPSG/0/4326",
        "OGC:CRS84",
        "CRS84",
        "urn:ogc:def:crs:OGC:1.3:CRS84",
        "WGS84",
        "NAD27",
        "+proj=longlat +a=6371229 +no_defs",
        "+proj=latlong +datum=WGS84",
        "+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +lon_0=18 +to_meter=0.0174532925199433",
        wkt1,
        mars,
        &in_degrees,
        &compound,
        &json("GeographicCRS", "degree").to_string(),
        &several.to_string(),
    ] {
        assert!(are_degrees(crs), "{crs}");
    }
    for crs in [
        "",
        "EPSG:32631",
        "EPSG:3857",
        "EPSG:4807",
        "EPSG:4978",
        "EPSG:900913",
        "EPSG:x",
        "EPSG:1",
        "ESRI:54009",
        "GEOGCS",
        "Ångström und Größe",
        "+proj=utm +zone=31",
        "+proj=ob_tran +o_proj=moll",
        &in_grads,
        geocentric,
        &projected,
        "{",
        &json("GeographicCRS", "grad").to_string(),
        &json("ProjectedCRS", "metre").to_string(),
    ] {
        assert!(!are_degrees(crs), "{crs}");
    }
}

#[test]
fn an_ellipsoid_is_known_in_any_notation() {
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
        assert_eq!(read(crs).axes(), WGS_84_AXES, "{crs}");
    }
    assert_eq!(read("EPSG:4267").axes().0, 6_378_206.4);
    let sphere = "+proj=longlat +R=6371229 +no_defs";
    assert_eq!(read(sphere).axes(), (6_371_229., 6_371_229.));
    for crs in [
        "IAU_2015:30100",
        "GEOGCS[\"unknown\"]",
        "{}",
        "+proj=longlat +ellps=xyz",
    ] {
        assert!(Crs::read(crs).is_err(), "{crs}");
    }
}

#[test]
fn others_are_asked_if_grids_may_tell_more() {
    let may_be_better = |from: &str, to: &str| {
        let [from, to] = [from, to].map(|crs| Crs::read(crs).unwrap());
        Transformation::new(&from, &to).unwrap().may_be_better
    };
    // Old datums, also if nothing or the same is known about them, Australia, which moves, and the
    // US, where some states have grids.
    for (from, to) in [
        ("EPSG:4277", "EPSG:4326"),
        ("EPSG:4326", "EPSG:31467"),
        ("EPSG:21781", "EPSG:2056"),
        ("EPSG:4801", "EPSG:4150"),
        ("EPSG:4122", "EPSG:4326"),
        ("EPSG:4283", "EPSG:7844"),
        ("EPSG:4326", "EPSG:5070"),
        ("+proj=longlat +ellps=bessel +towgs84=1,2,3", "EPSG:4277"),
    ] {
        assert!(may_be_better(from, to), "{from} {to}");
        assert!(may_be_better(to, from), "{to} {from}");
    }
    // The same datum, today's datums, shifts that somebody has given, and wrong entries of others.
    for (from, to) in [
        ("EPSG:4801", "EPSG:21781"),
        ("EPSG:4326", "EPSG:25832"),
        ("EPSG:4326", "EPSG:2154"),
        ("+proj=longlat +ellps=bessel +towgs84=1,2,3", "EPSG:4326"),
        ("EPSG:4326", "EPSG:3909"),
    ] {
        assert!(!may_be_better(from, to), "{from} {to}");
        assert!(!may_be_better(to, from), "{to} {from}");
    }
}

#[test]
fn esri_lo_grids_point_west_and_south() {
    // The Cape and Hartebeesthoek94 definitions from Esri express the direction of
    // both axes with a scale of -1. EPSG expresses it with the axes themselves.
    for zone in 0..10 {
        for (esri, epsg) in [
            (102470 + zone, 22275 + 2 * zone),
            (102480 + zone, 2046 + zone),
        ] {
            let lo = read(&format!("ESRI:{esri}"));
            assert!(lo.is_same(&read(&format!("EPSG:{epsg}"))), "{esri}");
        }
    }
    let text = r#"PROJCS["Cape_Lo15",GEOGCS["GCS_Cape",DATUM["D_Cape",
        SPHEROID["Clarke_1880_Arc",6378249.145,293.4663077]],PRIMEM["Greenwich",0],
        UNIT["Degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],
        PARAMETER["Central_Meridian",15],PARAMETER["Scale_Factor",-1],UNIT["Meter",1]]"#;
    let cape = read("EPSG:4222");
    let lo = read(text);
    assert!(lo.is_same(&read("ESRI:102470")));
    let point = moved(&cape, &lo, 14.5, -23.4);
    // PROJ 9.8.1, with +axis=wsu.
    let expected = Coord::from((51110.764509539, 2588708.8457899434));
    assert!(distance(&lo, point, expected) < 1e-5);
    let back = moved(&lo, &cape, expected.x, expected.y);
    assert!(distance(&cape, back, Coord::from((14.5, -23.4))) < 1e-5);
    let other = read(&text.replace("Meridian\",15", "Meridian\",14"));
    assert!(Transformation::new(&cape, &other).is_err());
}

#[test]
fn edge_cases_and_audited_crs_fixes() {
    let wgs84 = read("EPSG:4326");

    // 1. CRITICAL: Helmert Scale difference in (0.9, 1.1) ppm must not be treated as a factor near 1.
    let ed50_wkt = r#"BOUNDCRS[
        SOURCECRS[GEOGCRS["ED50 Turkey",DATUM["Unknown",ELLIPSOID["International 1924",6378388,297]],CS[ellipsoidal,2],AXIS["lat",north],AXIS["lon",east],ANGLEUNIT["degree",0.0174532925199433]]],
        TARGETCRS[GEOGCRS["WGS 84",DATUM["WGS 84",ELLIPSOID["WGS 84",6378137,298.257223563]],CS[ellipsoidal,2],AXIS["lat",north],AXIS["lon",east],ANGLEUNIT["degree",0.0174532925199433]]],
        ABRIDGEDTRANSFORMATION["ED50 to WGS84",METHOD["Position Vector transformation (geog2D domain)"],
            PARAMETER["X-axis translation",-84.1,LENGTHUNIT["metre",1]],
            PARAMETER["Y-axis translation",-101.8,LENGTHUNIT["metre",1]],
            PARAMETER["Z-axis translation",-129.7,LENGTHUNIT["metre",1]],
            PARAMETER["X-axis rotation",0,ANGLEUNIT["arc-second",4.84813681109536e-06]],
            PARAMETER["Y-axis rotation",0,ANGLEUNIT["arc-second",4.84813681109536e-06]],
            PARAMETER["Z-axis rotation",0.468,ANGLEUNIT["arc-second",4.84813681109536e-06]],
            PARAMETER["Scale difference",1.05,SCALEUNIT["parts per million",1e-06]]]]"#;
    let ed50_proj = "+proj=longlat +ellps=intl +towgs84=-84.1,-101.8,-129.7,0,0,0.468,1.05";
    let p_wkt = moved(&read(ed50_wkt), &wgs84, 32., 39.);
    let p_proj = moved(&read(ed50_proj), &wgs84, 32., 39.);
    assert!(
        distance(&wgs84, p_wkt, p_proj) < 1e-6,
        "{p_wkt:?} {p_proj:?}"
    );
    // PROJ exports WKT2 ABRIDGEDTRANSFORMATION with a factor and no SCALEUNIT.
    for (ppm, factor, y) in [
        (1.05, 1.00000105, 38.998997498036644),
        (0., 1., 38.99899769559631),
        (-12., 0.999988, 38.998999953450515),
    ] {
        let explicit = read(&ed50_wkt.replace("1.05,", &format!("{ppm},")));
        let abridged = read(&ed50_wkt.replace(
            r#"1.05,SCALEUNIT["parts per million",1e-06]"#,
            &format!(r#"{factor},ID["EPSG",8611]"#),
        ));
        let point = moved(&abridged, &wgs84, 32., 39.);
        assert!((point.y - y).abs() < 1e-10, "{factor} {point:?}");
        assert!(abridged.is_same(&explicit), "{factor} {ppm}");
    }

    // 2. Non-finite inputs must never invert to valid Earth coordinates.
    for crs in [
        "ESRI:54030", // robin
        "EPSG:3395",  // merc
        "EPSG:3857",  // webmerc
        "EPSG:2056",  // somerc
        "+proj=poly +ellps=WGS84",
        "ESRI:54029", // vandg
    ] {
        let way = Transformation::new(&read(crs), &wgs84).unwrap();
        for bad in [
            Coord { x: 0., y: f64::NAN },
            Coord { x: f64::NAN, y: 0. },
            Coord {
                x: 0.,
                y: f64::INFINITY,
            },
            Coord {
                x: 0.,
                y: f64::NEG_INFINITY,
            },
        ] {
            assert!(way.apply(bad).is_none(), "{crs} accepted {bad:?}");
        }
    }

    // 3. Hotine omerc with alpha=±90° at lat_0=40° must succeed and round-trip.
    for omerc in [
        "+proj=omerc +lat_0=40 +lonc=10 +alpha=90 +gamma=0 +k=0.9996 +ellps=WGS84",
        "+proj=omerc +lat_0=40 +lonc=10 +alpha=-90 +gamma=-90 +k=0.9996 +ellps=WGS84",
        "+proj=omerc +lat_0=40 +lonc=10 +alpha=90 +gamma=90 +no_uoff +k=0.9996 +ellps=WGS84",
    ] {
        let crs = read(omerc);
        let fwd = moved(&wgs84, &crs, 11., 41.);
        let back = moved(&crs, &wgs84, fwd.x, fwd.y);
        assert!(
            distance(&wgs84, back, Coord { x: 11., y: 41. }) < 1e-6,
            "{omerc}"
        );
    }

    // 4. Impossible omerc two-point geometry must fail closed.
    assert!(
        Crs::read(
            "+proj=omerc +lat_0=40 +lat_1=-10 +lon_1=0 +lat_2=20 +lon_2=60 +k=0.9996 +ellps=WGS84"
        )
        .and_then(|crs| Transformation::new(&wgs84, &crs))
        .is_err()
    );

    // 5. +init=epsg:CODE with trailing parameters must fail closed.
    for bad in [
        "+init=epsg:32631 +units=km",
        "+init=epsg:4326 +towgs84=500,500,500",
        "+init=epsg:32631 +x_0=100000",
    ] {
        assert!(Crs::read(bad).is_err(), "{bad} should fail");
    }

    // 6. LCC with lat_2 = ±90° must fail closed.
    for bad in [
        "+proj=lcc +lat_1=45 +lat_2=90 +lat_0=45 +lon_0=0 +ellps=WGS84",
        "+proj=lcc +lat_1=45 +lat_2=-90 +lat_0=45 +lon_0=0 +ellps=WGS84",
    ] {
        assert!(
            Crs::read(bad)
                .and_then(|crs| Transformation::new(&wgs84, &crs))
                .is_err(),
            "{bad}"
        );
    }

    // 7. Turned::inverse must reject |y| > 90°.
    let rotated =
        read("+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +lon_0=18 +to_meter=0.0174532925199433");
    let inv_rot = Transformation::new(&rotated, &wgs84).unwrap();
    assert!(inv_rot.apply(Coord { x: 0., y: 100. }).is_none());

    // 8. Ellipsoidal Gnomonic inverse must work at the North Pole.
    let gnom = read("+proj=gnom +lat_0=80 +lon_0=0 +ellps=WGS84");
    let pole = moved(&wgs84, &gnom, 0., 90.);
    let back = moved(&gnom, &wgs84, pole.x, pole.y);
    assert!(
        distance(&wgs84, back, Coord { x: 0., y: 90. }) < 1e-4,
        "{back:?}"
    );

    // 9. Bonne inverse must reject out-of-domain points on the polar radius circle.
    let bonne = read("+proj=bonne +lat_1=45 +R=6371000");
    let inv_bonne = Transformation::new(&bonne, &read("+proj=longlat +R=6371000")).unwrap();
    assert!(
        inv_bonne
            .apply(Coord {
                x: 1_367_228.3,
                y: 6_371_000.0
            })
            .is_none()
    );

    // 10. Antipodal TwoPoints, non-positive k, bad axis/to_meter, west GEOGCRS with ID must fail closed.
    for bad in [
        "+proj=tpeqd +lat_1=30 +lon_1=0 +lat_2=-30 +lon_2=180 +R=6371000",
        "+proj=tmerc +k=0 +ellps=WGS84",
        "+proj=tmerc +k=-1 +ellps=WGS84",
        "+proj=longlat +axis=wsu",
        "+proj=tmerc +to_meter=0 +ellps=WGS84",
        r#"GEOGCRS["West",DATUM["WGS 84",ELLIPSOID["WGS 84",6378137,298.257223563]],CS[ellipsoidal,2],AXIS["lon",west],AXIS["lat",north],ID["EPSG",4326]]"#,
    ] {
        assert!(
            Crs::read(bad)
                .and_then(|crs| Transformation::new(&wgs84, &crs))
                .is_err(),
            "{bad}"
        );
    }

    // 11. Polar stereographic with lat_0=90, lat_ts=0 must work.
    let pstere = read("+proj=stere +lat_0=90 +lat_ts=0 +ellps=WGS84");
    let p = moved(&wgs84, &pstere, 10., 70.);
    let b = moved(&pstere, &wgs84, p.x, p.y);
    assert!(distance(&wgs84, b, Coord { x: 10., y: 70. }) < 1e-5);

    // 12. +ellps=WGS84 +rf=0 produces a sphere; +datum=WGS84 +towgs84=100,200,300 shifts.
    let sph = read("+proj=longlat +ellps=WGS84 +rf=0");
    assert_eq!(sph.axes(), (WGS_84_AXES.0, WGS_84_AXES.0));
    let shifted = read("+proj=longlat +datum=WGS84 +towgs84=100,200,300");
    let moved_pt = moved(&shifted, &wgs84, 10., 50.);
    assert!(distance(&wgs84, moved_pt, Coord { x: 10., y: 50. }) > 100.);

    // 13. PROJJSON datum_ensemble with sibling prime_meridian must preserve Paris meridian.
    let ensemble_paris = json!({
        "type": "GeographicCRS",
        "name": "Paris Ensemble",
        "datum_ensemble": {
            "name": "Custom Ensemble",
            "ellipsoid": {"name": "WGS 84", "semi_major_axis": 6378137, "inverse_flattening": 298.257223563}
        },
        "prime_meridian": {"name": "Paris", "longitude": 2.33722917},
        "coordinate_system": {"subtype": "ellipsoidal", "axis": [{"unit": "degree"}, {"unit": "degree"}]}
    })
    .to_string();
    assert!((read(&ensemble_paris).meridian - 2.33722917).abs() < 1e-9);

    // 14. CF grid_mapping with WGS84 ellipsoid + towgs84 must honor towgs84.
    let gm = json!({"grid_mapping_name": "latitude_longitude", "towgs84": [500, 100, 200]});
    let gm_wkt = grid_mapping::describe(gm.as_object().unwrap(), None)
        .unwrap()
        .unwrap();
    let gm_pt = moved(&read(&gm_wkt), &wgs84, 10., 50.);
    assert!(distance(&wgs84, gm_pt, Coord { x: 10., y: 50. }) > 100.);
}
