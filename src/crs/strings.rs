//! Definitions as strings of PROJ, such as `+proj=utm +zone=32 +ellps=GRS80 +units=m`.
use super::{
    datum::{self, WGS_84, WGS_84_AXES},
    definition::{Base, Definition, points},
    methods::{Conversion, Parameter},
    tables::{self, FOOT, SURVEY_FOOT},
};
use anyhow::{Context, Result, bail, ensure};

/// The ellipsoids that PROJ knows by name: the longer half axis in metres, and the shorter one or
/// the inverse flattening.
const ELLIPSOIDS: [(&str, f64, f64); 46] = [
    ("MERIT", 6378137., 298.257),
    ("SGS85", 6378136., 298.257),
    ("GRS80", 6378137., 298.257222101),
    ("IAU76", 6378140., 298.257),
    ("airy", 6377563.396, 299.3249646),
    ("APL4.9", 6378137., 298.25),
    ("NWL9D", 6378145., 298.25),
    ("mod_airy", 6377340.189, 6356034.446),
    ("andrae", 6377104.43, 300.),
    ("danish", 6377019.2563, 300.),
    ("aust_SA", 6378160., 298.25),
    ("GRS67", 6378160., 298.247167427),
    ("GSK2011", 6378136.5, 298.2564151),
    ("bessel", 6377397.155, 299.1528128),
    ("bess_nam", 6377483.865, 299.1528128),
    ("clrk66", 6378206.4, 6356583.8),
    ("clrk80", 6378249.145, 293.4663),
    ("clrk80ign", 6378249.2, 293.4660212936269),
    ("CPM", 6375738.7, 334.29),
    ("delmbr", 6376428., 311.5),
    ("engelis", 6378136.05, 298.2566),
    ("evrst30", 6377276.345, 300.8017),
    ("evrst48", 6377304.063, 300.8017),
    ("evrst56", 6377301.243, 300.8017),
    ("evrst69", 6377295.664, 300.8017),
    ("evrstSS", 6377298.556, 300.8017),
    ("fschr60", 6378166., 298.3),
    ("fschr60m", 6378155., 298.3),
    ("fschr68", 6378150., 298.3),
    ("helmert", 6378200., 298.3),
    ("hough", 6378270., 297.),
    ("intl", 6378388., 297.),
    ("krass", 6378245., 298.3),
    ("kaula", 6378163., 298.24),
    ("lerch", 6378139., 298.257),
    ("mprts", 6397300., 191.),
    ("new_intl", 6378157.5, 6356772.2),
    ("plessis", 6376523., 6355863.),
    ("PZ90", 6378136., 298.25784),
    ("SEasia", 6378155., 6356773.3205),
    ("walbeck", 6376896., 6355834.8467),
    ("WGS60", 6378165., 298.3),
    ("WGS66", 6378145., 298.25),
    ("WGS72", 6378135., 298.26),
    ("WGS84", 6378137., 298.257223563),
    ("sphere", 6370997., 6370997.),
];

/// The datums, with the numbers of their systems in degrees in EPSG's dataset.
const DATUMS: [(&str, u32); 10] = [
    ("WGS84", WGS_84),
    ("GGRS87", 4121),
    ("NAD83", 4269),
    ("NAD27", 4267),
    ("potsdam", 4314),
    ("carthage", 4223),
    ("hermannskogel", 4312),
    ("ire65", 4299),
    ("nzgd49", 4272),
    ("OSGB36", 4277),
];

/// The prime meridians in degrees, minutes and seconds, in the order of their numbers in the
/// dataset of EPSG, but for the last one.
const MERIDIANS: [(&str, &str); 14] = [
    ("greenwich", "0"),
    ("lisbon", "9d07'54.862\"W"),
    ("paris", "2d20'14.025\"E"),
    ("bogota", "74d04'51.3\"W"),
    ("madrid", "3d41'16.58\"W"),
    ("rome", "12d27'8.4\"E"),
    ("bern", "7d26'22.5\"E"),
    ("jakarta", "106d48'27.79\"E"),
    ("ferro", "17d40'W"),
    ("brussels", "4d22'4.71\"E"),
    ("stockholm", "18d3'29.8\"E"),
    ("athens", "23d42'58.815\"E"),
    ("oslo", "10d43'22.5\"E"),
    ("copenhagen", "12d34'40.35\"E"),
];

const UNITS: [(&str, f64); 21] = [
    ("km", 1000.),
    ("m", 1.),
    ("dm", 0.1),
    ("cm", 0.01),
    ("mm", 0.001),
    ("kmi", 1852.),
    ("in", 0.0254),
    ("ft", FOOT),
    ("yd", 0.9144),
    ("mi", 1609.344),
    ("fath", 1.8288),
    ("ch", 20.1168),
    ("link", 0.201168),
    ("us-in", 100. / 3937.),
    ("us-ft", SURVEY_FOOT),
    ("us-yd", 3600. / 3937.),
    ("us-ch", 79200. / 3937.),
    ("us-mi", 6336000. / 3937.),
    ("ind-yd", 0.91439523),
    ("ind-ft", 0.30479841),
    ("ind-ch", 20.11669506),
];

/// What makes no difference for places.
const IGNORED: [&str; 13] = [
    "no_defs",
    "wktext",
    "type",
    "over",
    "lon_wrap",
    "vunits",
    "vto_meter",
    "geoidgrids",
    "geoid_crs",
    "title",
    "approx",
    "algo",
    "tilt",
];

/// The parameters of a string by their names. The first one with a name counts.
struct Words<'a>(Vec<(&'a str, &'a str)>);

impl<'a> Words<'a> {
    fn new(text: &'a str) -> Self {
        let words = text.split_whitespace().map(|word| {
            let word = word.strip_prefix('+').unwrap_or(word);
            word.split_once('=').unwrap_or((word, ""))
        });
        Self(words.filter(|(name, _)| !name.is_empty()).collect())
    }

    /// Take a word away.
    fn take(&mut self, name: &str) -> Option<&'a str> {
        let at = self.0.iter().position(|(known, _)| *known == name)?;
        let value = self.0[at].1;
        self.0.retain(|(known, _)| *known != name);
        Some(value)
    }

    fn has(&mut self, name: &str) -> bool {
        self.take(name).is_some()
    }

    fn number(&mut self, name: &str) -> Result<Option<f64>> {
        let read = |value: &str| {
            let number = value
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite());
            number.with_context(|| format!("+{name}={value} is not a number"))
        };
        self.take(name).map(read).transpose()
    }

    fn degrees(&mut self, name: &str) -> Result<Option<f64>> {
        let read =
            |value| degrees(value).with_context(|| format!("+{name}={value} is not an angle"));
        self.take(name).map(read).transpose()
    }
}

/// An angle such as `9.5`, `9d30'E` or `12d34'40.35"W`.
fn degrees(text: &str) -> Option<f64> {
    let (text, side) = match text.trim_end_matches(['E', 'N', 'e', 'n']) {
        rest if rest.len() < text.len() => (rest, 1.),
        _ => match text.trim_end_matches(['W', 'S', 'w', 's']) {
            rest if rest.len() < text.len() => (rest, -1.),
            _ => (text, 1.),
        },
    };
    let (sign, text) = match text.strip_prefix('-') {
        Some(rest) => (-1., rest),
        None => (1., text.strip_prefix('+').unwrap_or(text)),
    };
    let (mut rest, mut sum) = (text, 0.);
    for (mark, part) in [(['d', 'D', '°'], 1.), (['\''; 3], 60.), (['"'; 3], 3600.)] {
        if let Some((number, after)) = rest.split_once(mark) {
            sum += number.parse::<f64>().ok()? / part;
            rest = after;
        }
    }
    if !rest.is_empty() {
        // Only the last number has no mark.
        ensure_plain(text, rest)?;
        sum += rest.parse::<f64>().ok()?;
    }
    let is_digit = text.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    (is_digit && sum.is_finite()).then_some(side * sign * sum)
}

/// A number without a mark must be all there is.
fn ensure_plain(text: &str, rest: &str) -> Option<()> {
    (text.len() == rest.len()).then_some(())
}

fn known<T: Copy>(list: &[(&str, T)], name: &str) -> Option<T> {
    let mut list = list.iter();
    let found = list.find(|(known, _)| known.eq_ignore_ascii_case(name));
    found.map(|(_, value)| *value)
}

/// A prime meridian in degrees by its number in the dataset of EPSG.
pub(crate) fn meridian(number: u32) -> Option<f64> {
    let number = usize::try_from(number).ok()?;
    let place = number.checked_sub(8901).filter(|place| *place < 13)?;
    degrees(MERIDIANS[place].1)
}

pub(super) fn read(text: &str) -> Result<Definition> {
    let mut words = Words::new(text);
    if let Some(name) = words.take("init") {
        words.0.retain(|(name, _)| !IGNORED.contains(name));
        ensure!(words.0.is_empty(), "there is more than +init={name}");
        let (authority, code) = name.split_once(':').context("+init= has no code")?;
        let number = super::names::number(authority, code);
        let known = number.and_then(Definition::numbered);
        return known.with_context(|| format!("{name} is not known"));
    }
    let kind = words.take("proj").context("it has no +proj=")?;
    let null = words
        .0
        .iter()
        .any(|(name, value)| (*name, *value) == ("nadgrids", "@null"));
    // PROJ writes the map of a sphere on an ellipsoid like this.
    let is_sphere = kind == "ortho" && words.0.contains(&("f", "0"));
    if is_sphere {
        words.take("f");
    }
    let mut base = base(&mut words, kind)?;
    if null {
        // This is how it is said that a sphere has the longitudes and latitudes of WGS 84.
        base.shift = None;
    }
    let conversion = match kind {
        "longlat" | "latlong" | "lonlat" | "latlon" => {
            let is_moved = words.degrees("lon_0")?.is_some_and(|middle| middle != 0.);
            ensure!(
                !is_moved,
                "longitudes from another middle are not supported"
            );
            if let Some(axes) = words.take("axis") {
                ensure!(
                    !axes
                        .bytes()
                        .any(|b| matches!(b.to_ascii_lowercase(), b'w' | b's')),
                    "its axes point to the west or south (+axis={axes})"
                );
            }
            for name in ["units", "to_meter"] {
                words.take(name);
            }
            None
        }
        _ => Some(conversion(
            if is_sphere { "ortho_sphere" } else { kind },
            &mut words,
        )?),
    };
    words.0.retain(|(name, _)| !IGNORED.contains(name));
    if let Some((name, _)) = words.0.first() {
        bail!("the parameter +{name} is not known for +proj={kind}");
    }
    let mut definition = Definition {
        name: String::new(),
        number: None,
        base,
        conversion,
    };
    let is_sphere = definition.base.axes == (WGS_84_AXES.0, WGS_84_AXES.0);
    if null && is_sphere && kind == "merc" {
        // The maps of the web, as GDAL and PROJ write them.
        let conversion = definition.conversion.as_mut();
        conversion.context("a projection")?.method = "webmerc".to_owned();
        definition.base = Base::wgs_84();
    }
    Ok(definition)
}

impl Base {
    fn wgs_84() -> Self {
        Self {
            number: Some(WGS_84),
            axes: WGS_84_AXES,
            unit: 1.,
            ..Self::default()
        }
    }
}

impl Definition {
    /// Whether this is a map of the web on WGS 84.
    pub fn is_web_mercator(&self) -> bool {
        self.conversion
            .as_ref()
            .is_some_and(|conversion| conversion.method == "webmerc")
    }
}

/// The datum, or what is known about the ellipsoid and the way to WGS 84.
fn base(words: &mut Words, kind: &str) -> Result<Base> {
    let mut base = Base::wgs_84();
    base.number = None;
    let datum = words.take("datum");
    let ellipsoid = words.take("ellps");
    if let Some(datum) = datum {
        let number = known(&DATUMS, datum).with_context(|| format!("unknown +datum={datum}"))?;
        base.number = Some(number);
        base.axes = tables::geographic(number)
            .context("a datum is missing")?
            .axes;
    } else if let Some(name) = ellipsoid {
        let find = |list: &[(&str, f64, f64)]| {
            let found = list
                .iter()
                .find(|(known, ..)| known.eq_ignore_ascii_case(name));
            found.map(|&(_, a, second)| tables::half_axes(a, second))
        };
        base.axes = find(&ELLIPSOIDS).with_context(|| format!("unknown +ellps={name}"))?;
    } else if ["krovak", "mod_krovak"].contains(&kind) {
        base.axes = tables::half_axes(6377397.155, 299.1528128);
    }
    let mut own = |name| words.number(name);
    let (radius, a) = (own("R")?, own("a")?);
    let (b, rf) = (own("b")?, own("rf")?);
    let (f, es) = (own("f")?, own("es")?);
    // `+f=0` stands for the formulas of a sphere in some projections, which is not the same.
    ensure!(f != Some(0.) || a.is_some(), "+f=0 is not supported here");
    if let Some(radius) = radius {
        base.axes = (radius, radius);
        base.number = None;
    } else if [a, b, rf, f, es].iter().any(Option::is_some) {
        let ratio = base.axes.1 / base.axes.0;
        let is_known = datum.is_some() || ellipsoid.is_some();
        let a = a.unwrap_or(base.axes.0);
        let b = match (rf, f, es, b) {
            (Some(rf), ..) if rf == 0. => a,
            (Some(rf), ..) => a - a / rf,
            (_, Some(f), ..) => a - a * f,
            (_, _, Some(es), _) => a * (1. - es).sqrt(),
            (_, _, _, Some(b)) => b,
            _ if is_known => a * ratio,
            _ => a,
        };
        if base.number.is_some() && (a, b) != base.axes {
            base.number = None;
        }
        base.axes = (a, b);
    }
    if let Some(meridian) = words.take("pm") {
        let text = known(&MERIDIANS, meridian).unwrap_or(meridian);
        base.meridian = degrees(text).with_context(|| format!("unknown +pm={meridian}"))?;
    }
    if let Some(numbers) = words.take("towgs84") {
        let numbers = numbers
            .split(',')
            .map(|number| number.trim().parse::<f64>());
        let numbers = numbers.collect::<Result<Vec<_>, _>>();
        let shift = numbers
            .ok()
            .and_then(|numbers| datum::numbers(&numbers))
            .context("+towgs84= has other numbers")?;
        base.shift = Some(shift);
        if base.number.is_some() && (base.number != Some(WGS_84) || shift != [0.; 7]) {
            // Whoever adds a shift wants to have it.
            base.number = None;
        }
    }
    if let Some(grids) = words.take("nadgrids") {
        // The grids of NAD27 are what PROJ writes for the datum.
        let is_known = grids == "@null" || base.number.is_some();
        ensure!(is_known, "+nadgrids={grids} is not supported");
    }
    Ok(base)
}

/// The projection with its parameters, which are always in degrees and metres.
fn conversion(kind: &str, words: &mut Words) -> Result<Conversion> {
    let unit = match words.take("units") {
        Some(name) => {
            words.take("to_meter");
            known(&UNITS, name).with_context(|| format!("unknown +units={name}"))?
        }
        None => words.number("to_meter")?.unwrap_or(1.),
    };
    ensure!(
        unit > 0. && unit.is_finite(),
        "the unit +to_meter={unit} is impossible"
    );
    let axes = match words.take("axis") {
        Some(axes) => {
            let name = |letter| match letter {
                b'e' => "east",
                b'n' => "north",
                b'w' => "west",
                b's' => "south",
                _ => "",
            };
            let names: Vec<_> = axes.bytes().map(name).collect();
            Some(points(&names).with_context(|| format!("unknown +axis={axes}"))?)
        }
        None => None,
    };
    let mut method = kind;
    // Values that a projection has if the string has no others.
    let mut usual: Vec<(&str, f64)> = Vec::new();
    match kind {
        "etmerc" => method = "tmerc",
        "utm" => {
            method = "tmerc";
            let zone = words.number("zone")?.context("+proj=utm needs +zone=")?;
            ensure!(
                (1. ..=60.).contains(&zone) && zone.fract() == 0.,
                "unknown +zone={zone}"
            );
            let north = if words.has("south") { 1e7 } else { 0. };
            words
                .0
                .retain(|(name, _)| !["lat_0", "lon_0", "k", "k_0", "x_0", "y_0"].contains(name));
            usual = vec![
                ("lon_0", zone * 6. - 183.),
                ("k", 0.9996),
                ("x_0", 5e5),
                ("y_0", north),
            ];
        }
        "ups" => {
            method = "stere";
            let pole = if words.has("south") { -90. } else { 90. };
            usual = vec![("lat_0", pole), ("k", 0.994), ("x_0", 2e6), ("y_0", 2e6)];
        }
        "stere" => usual = vec![("lat_0", 0.)],
        "cass" if words.has("hyperbolic") => method = "cass_hyperbolic",
        "aeqd" if words.has("guam") => method = "guam",
        "geos" => match words.take("sweep") {
            Some("x") => method = "geos_x",
            Some("y") | None => {}
            Some(other) => bail!("unknown +sweep={other}"),
        },
        "laea" if words.has("R_A") => method = "laea_sphere",
        "cea" if words.has("R_A") => method = "cea_sphere",
        // These two always have the formulas for a sphere with the area of the Earth.
        "mill" | "vandg" => {
            words.take("R_A");
        }
        "merc" => {
            words.take("lat_0");
        }
        "lcc" => {
            let at = |name| {
                words
                    .0
                    .iter()
                    .find(|(known, _)| *known == name)
                    .map(|(_, at)| *at)
            };
            let is_one = at("lat_2").is_none();
            // PROJ has two ways to read a string without them, and these do not agree.
            let is_clear = !is_one || at("lat_1").is_none() || at("lat_0").is_some();
            ensure!(is_clear, "+proj=lcc needs +lat_0= or +lat_2=");
        }
        "wintri" => {
            let is_there = words.0.iter().any(|(name, _)| *name == "lat_1");
            ensure!(is_there, "+proj=wintri needs +lat_1=");
        }
        "omerc" if words.has("no_uoff") | words.has("no_off") => method = "omerc_origin",
        "omerc" if words.0.iter().any(|(name, _)| *name == "lat_1") => method = "omerc_points",
        "krovak" | "mod_krovak" => {
            usual = vec![
                ("lat_0", 49.5),
                ("lon_0", 24.8333333333333),
                ("alpha", 30.2881397527778),
                ("lat_1", 78.5),
                ("k", 0.9999),
            ];
        }
        "ob_tran" => {
            let what = words.take("o_proj").unwrap_or_default();
            let is_plain = ["longlat", "latlong", "lonlat", "latlon"].contains(&what);
            ensure!(is_plain, "+o_proj={what} is not supported");
            method = "PROJ ob_tran o_proj=longlat";
        }
        _ => {}
    }
    let is_czech = kind.ends_with("krovak") && words.has("czech");
    let axes = if is_czech {
        Some(*b"ws")
    } else if kind.ends_with("krovak") {
        axes.or(Some(*b"en"))
    } else {
        axes
    };
    let mut parameters = Vec::new();
    let mut add = |name: &str, value| {
        parameters.push(Parameter {
            name: name.to_owned(),
            value,
            unit: None,
        });
    };
    const ANGLES: [&str; 14] = [
        "lat_0", "lon_0", "lonc", "lat_ts", "lat_1", "lon_1", "lat_2", "lon_2", "alpha", "azi",
        "gamma", "o_lat_p", "o_lon_p", "lon_c",
    ];
    for name in ANGLES {
        if let Some(value) = words.degrees(name)? {
            add(name, value);
        }
    }
    for name in ["k_0", "k", "h", "h_0", "x_0", "y_0"] {
        if let Some(value) = words.number(name)? {
            add(name, value);
        }
    }
    for (name, value) in usual {
        add(name, value);
    }
    let unit = if kind == "ob_tran" {
        1f64.to_radians()
    } else {
        unit
    };
    Ok(Conversion {
        method: method.to_owned(),
        parameters,
        angle: 1.,
        length: 1.,
        unit,
        axes,
    })
}
