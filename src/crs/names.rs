//! What CRSs are called: `EPSG:4326`, `urn:ogc:def:crs:EPSG::4326` and so on.
use super::{Crs, datum::WGS_84};

/// The authority and the code in a name.
pub(crate) fn authority_and_code(name: &str) -> Option<(&str, &str)> {
    let name = name.trim();
    if ["WGS84", "WGS 84"]
        .iter()
        .any(|known| name.eq_ignore_ascii_case(known))
    {
        return Some(("OGC", "CRS84"));
    }
    if ["CRS84", "CRS83", "CRS27"]
        .iter()
        .any(|known| name.eq_ignore_ascii_case(known))
    {
        return Some(("OGC", name));
    }
    if name.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return None;
    }
    let (authority, code) =
        if let Some(rest) = after(name, &["urn:ogc:def:crs", "urn:x-ogc:def:crs"]) {
            // `:EPSG:9.8:4326`, or for a CRS with heights `,crs:EPSG::27700,crs:EPSG::5701`.
            let first = rest.strip_prefix(',').map_or(rest, |parts| {
                let parts = parts.split(',').next().unwrap_or("");
                parts.get(3..).unwrap_or("")
            });
            let mut words = first.strip_prefix(':')?.split(':');
            (words.next()?, words.next_back()?)
        } else if let Some((_, rest)) = split(name, "opengis.net/def/crs/") {
            let mut words = rest.trim_end_matches('/').split('/');
            (words.next()?, words.next_back()?)
        } else if let Some((_, code)) = split(name, "opengis.net/gml/srs/epsg.xml#") {
            ("EPSG", code)
        } else if let Some((_, rest)) = split(name, "spatialreference.org/ref/") {
            let mut words = rest.split('/');
            (words.next()?, words.next()?)
        } else {
            let name = after(name, &["+init=", "init="]).unwrap_or(name);
            let is_number = !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit());
            // Only a number is one of EPSG.
            let named = is_number
                .then_some(("EPSG", name))
                .or_else(|| name.split_once(':'));
            let (authority, code) = named?;
            (authority, code.strip_prefix(':').unwrap_or(code))
        };
    // With a numeric vertical CRS code for heights after a plus sign.
    let code = match code.split_once('+') {
        Some((horizontal, vertical))
            if !vertical.is_empty() && vertical.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            horizontal
        }
        Some(_) => return None,
        None => code,
    };
    let (authority, code) = (authority.trim(), code.trim());
    let known = ["EPSG", "ESRI", "OGC", "CRS"];
    let is_known = known
        .iter()
        .any(|known| authority.eq_ignore_ascii_case(known));
    (is_known && !code.is_empty()).then_some((authority, code))
}

/// What comes after one of some beginnings.
fn after<'a>(text: &'a str, starts: &[&str]) -> Option<&'a str> {
    starts.iter().find_map(|start| {
        let is_there = text.get(..start.len())?.eq_ignore_ascii_case(start);
        is_there.then(|| &text[start.len()..])
    })
}

/// The parts of the address of a definition on the web.
fn split<'a>(text: &'a str, middle: &str) -> Option<(&'a str, &'a str)> {
    let (before, rest) = text.split_once(middle)?;
    let is_web = ["http://www.", "https://www.", "http://", "https://"].contains(&before);
    is_web.then_some((before, rest))
}

/// The number of a CRS in the tables. Many programs say EPSG for the numbers of Esri. Both have
/// a CRS with the number 4812, and only that of EPSG is in the tables.
pub(super) fn number(authority: &str, code: &str) -> Option<u32> {
    let is = |known: &str| authority.eq_ignore_ascii_case(known);
    if is("OGC") || is("CRS") {
        let code = code.to_ascii_uppercase();
        return match code.strip_prefix("CRS").unwrap_or(&code) {
            "84" | "84H" => Some(WGS_84),
            "83" => Some(4269),
            "27" => Some(4267),
            _ => None,
        };
    }
    let code = code.trim().parse().ok()?;
    let is_other = is("ESRI") && code == 4812;
    ((is("EPSG") || is("ESRI")) && !is_other).then_some(code)
}

impl Crs {
    /// `None` if this is no name of a CRS in the tables.
    pub(super) fn named(name: &str) -> Option<Self> {
        let (authority, code) = authority_and_code(name)?;
        Self::of_number(number(authority, code)?)
    }
}

#[test]
fn a_crs_has_many_names() {
    let same = [
        "EPSG:2154",
        "epsg:2154",
        " EPSG:2154 ",
        "EPSG::2154",
        "+init=epsg:2154",
        "init=EPSG:2154",
        "urn:ogc:def:crs:EPSG::2154",
        "urn:ogc:def:crs:EPSG:9.8.1:2154",
        "urn:x-ogc:def:crs:EPSG:2154",
        "urn:ogc:def:crs,crs:EPSG::2154,crs:EPSG::5720",
        "http://www.opengis.net/def/crs/EPSG/0/2154",
        "https://www.opengis.net/def/crs/EPSG/0/2154/",
        "http://www.opengis.net/gml/srs/epsg.xml#2154",
        "https://spatialreference.org/ref/epsg/2154/",
        "EPSG:2154+5720",
        "2154",
    ];
    for name in same {
        let (authority, code) = authority_and_code(name).expect(name);
        assert!(
            authority.eq_ignore_ascii_case("EPSG") && code == "2154",
            "{name}"
        );
        assert_eq!(number(authority, code), Some(2154), "{name}");
    }
    let wgs_84 = [
        "WGS84",
        "wgs 84",
        "CRS84",
        "OGC:CRS84",
        "OGC:84",
        "EPSG:4326",
        "CRS:84",
    ];
    let others = [
        "urn:ogc:def:crs:OGC:1.3:CRS84",
        "http://www.opengis.net/def/crs/OGC/1.3/CRS84",
    ];
    for name in wgs_84.into_iter().chain(others) {
        let (authority, code) = authority_and_code(name).expect(name);
        assert_eq!(number(authority, code), Some(WGS_84), "{name}");
    }
    let others = [
        "",
        ":",
        "EPSG",
        "EPSG:",
        "TEST:1",
        "é:4326",
        "urn:ogc:def:crs",
        "ESRI:4812",
    ];
    for name in others.into_iter().chain(["21 54", "-2154"]) {
        let found = authority_and_code(name).and_then(|(authority, code)| number(authority, code));
        assert_eq!(found, None, "{name}");
    }
}
