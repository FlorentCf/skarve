//! Pure-Rust high-accuracy CRS normalization and WGS84 ellipsoidal projection engine.
//!
//! Provides thread-safe, zero-FFI coordinate transformations across:
//! - Geographic WGS84 in Skarve's traditional GIS `(lon, lat)` axis order
//!   (`EPSG:4326`, `OGC:CRS84`, `CRS:84`, `WGS84`)
//! - Spherical Web Mercator (`EPSG:3857` / `EPSG:900913`, radius `a = 6_378_137.0 m`)
//! - All 120 WGS84 Universal Transverse Mercator zones:
//!   `EPSG:32601`..=`EPSG:32660` (UTM North 1..60) and
//!   `EPSG:32701`..=`EPSG:32760` (UTM South 1..60)
//!
//! Ellipsoidal UTM forward and inverse projections use Krüger's 6th-order `n`-series
//! (Karney 2011 formulation), achieving sub-0.01 mm (`< 1e-5 m`) agreement with PROJ
//! across the full UTM zone width.

use anyhow::{Result, ensure};

/// WGS84 semi-major axis in meters.
const WGS84_A: f64 = 6_378_137.0;
/// WGS84 flattening `f = 1 / 298.257223563`.
const WGS84_F: f64 = 1.0 / 298.257_223_563;
/// WGS84 third flattening `n = f / (2 - f)`.
const WGS84_N: f64 = WGS84_F / (2.0 - WGS84_F);
/// WGS84 first eccentricity squared `e^2 = f * (2 - f)`.
const WGS84_E2: f64 = WGS84_F * (2.0 - WGS84_F);

/// UTM central meridian scale factor.
const UTM_K0: f64 = 0.9996;
/// UTM false easting in meters.
const UTM_FALSE_EASTING: f64 = 500_000.0;
/// UTM Southern Hemisphere false northing in meters.
const UTM_SOUTH_FALSE_NORTHING: f64 = 10_000_000.0;

/// Maximum valid Web Mercator latitude in degrees (`atan(sinh(pi)) * 180 / pi`).
pub const MAX_WEBMERCATOR_LAT_DEG: f64 = 85.051_128_78;
/// Maximum admitted UTM latitude in degrees (covers standard `[-80, 84]` with polar margin).
pub const MAX_UTM_LAT_DEG: f64 = 84.5;
/// Maximum admitted longitude offset from a UTM zone's central meridian in radians (`45 deg`).
const MAX_UTM_DLON_RAD: f64 = std::f64::consts::FRAC_PI_4;
/// Maximum admitted `|E - 500_000|` in meters for inverse UTM validation.
const MAX_UTM_EASTING_OFFSET_M: f64 = 4_500_000.0;
/// Maximum admitted `|N - N0|` in meters for inverse UTM validation.
const MAX_UTM_NORTHING_OFFSET_M: f64 = 10_000_000.0;

/// Maximum CRS definition byte length accepted by the parser.
const MAX_CRS_DEFINITION_BYTES: usize = 16_384;

const fn rectifying_radius_wgs84() -> f64 {
    let n = WGS84_N;
    let n2 = n * n;
    let n4 = n2 * n2;
    let n6 = n4 * n2;
    (WGS84_A / (1.0 + n)) * (1.0 + 0.25 * n2 + (1.0 / 64.0) * n4 + (1.0 / 256.0) * n6)
}

/// Krüger 6th-order forward series coefficients `alpha_1 .. alpha_6` (Karney 2011 Eq. 35).
const fn kruger_alpha_wgs84() -> [f64; 6] {
    let n = WGS84_N;
    let n2 = n * n;
    let n3 = n2 * n;
    let n4 = n2 * n2;
    let n5 = n4 * n;
    let n6 = n3 * n3;
    [
        (1.0 / 2.0) * n - (2.0 / 3.0) * n2 + (5.0 / 16.0) * n3 + (41.0 / 180.0) * n4
            - (127.0 / 288.0) * n5
            + (7891.0 / 37_800.0) * n6,
        (13.0 / 48.0) * n2 - (3.0 / 5.0) * n3 + (557.0 / 1440.0) * n4 + (281.0 / 630.0) * n5
            - (1_983_433.0 / 1_935_360.0) * n6,
        (61.0 / 240.0) * n3 - (103.0 / 140.0) * n4
            + (15_061.0 / 26_880.0) * n5
            + (167_603.0 / 181_440.0) * n6,
        (49_561.0 / 161_280.0) * n4 - (179.0 / 168.0) * n5 + (6_601_661.0 / 7_257_600.0) * n6,
        (34_729.0 / 80_640.0) * n5 - (3_418_889.0 / 1_995_840.0) * n6,
        (212_378_941.0 / 319_334_400.0) * n6,
    ]
}

/// Krüger 6th-order inverse series coefficients `beta_1 .. beta_6` (Karney 2011 Eq. 36).
const fn kruger_beta_wgs84() -> [f64; 6] {
    let n = WGS84_N;
    let n2 = n * n;
    let n3 = n2 * n;
    let n4 = n2 * n2;
    let n5 = n4 * n;
    let n6 = n3 * n3;
    [
        (1.0 / 2.0) * n - (2.0 / 3.0) * n2 + (37.0 / 96.0) * n3
            - (1.0 / 360.0) * n4
            - (81.0 / 512.0) * n5
            + (96_199.0 / 604_800.0) * n6,
        (1.0 / 48.0) * n2 + (1.0 / 15.0) * n3 - (437.0 / 1440.0) * n4 + (46.0 / 105.0) * n5
            - (1_118_711.0 / 3_870_720.0) * n6,
        (17.0 / 480.0) * n3 - (37.0 / 840.0) * n4 - (209.0 / 4480.0) * n5
            + (5569.0 / 90_720.0) * n6,
        (4397.0 / 161_280.0) * n4 - (11.0 / 504.0) * n5 - (830_251.0 / 7_257_600.0) * n6,
        (4583.0 / 161_280.0) * n5 - (108_847.0 / 3_991_680.0) * n6,
        (20_648_693.0 / 638_668_800.0) * n6,
    ]
}

const WGS84_RECTIFYING_A: f64 = rectifying_radius_wgs84();
const UTM_K0_A: f64 = UTM_K0 * WGS84_RECTIFYING_A;
const KRUGER_ALPHA: [f64; 6] = kruger_alpha_wgs84();
const KRUGER_BETA: [f64; 6] = kruger_beta_wgs84();

/// Normalized CRS variants supported by the pure-Rust projection engine.
///
/// All geographic coordinates follow Skarve's traditional GIS `(lon, lat)` axis order
/// matching `AxisMappingStrategy::TraditionalGisOrder` in `crate::geometry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NativeCrs {
    /// WGS84 geographic `(lon_deg, lat_deg)` (`EPSG:4326`, `OGC:CRS84`, `CRS:84`, `WGS84`).
    Wgs84Geographic,
    /// WGS84 Pseudo-Mercator / Web Mercator `(x_m, y_m)` (`EPSG:3857`, `EPSG:900913`).
    WebMercator,
    /// WGS84 UTM zone `1..=60` in Northern (`EPSG:32601..=32660`) or Southern (`EPSG:32701..=32760`) Hemisphere.
    UtmWgs84 { zone: u8, north: bool },
}

impl NativeCrs {
    /// Canonical authority code (`"EPSG:4326"`, `"EPSG:3857"`, `"EPSG:326XX"`, `"EPSG:327XX"`).
    pub fn canonical_code(self) -> String {
        format!("EPSG:{}", self.epsg_code())
    }

    /// Canonical numeric EPSG code.
    #[inline]
    pub const fn epsg_code(self) -> u32 {
        match self {
            Self::Wgs84Geographic => 4326,
            Self::WebMercator => 3857,
            Self::UtmWgs84 { zone, north: true } => 32600 + zone as u32,
            Self::UtmWgs84 { zone, north: false } => 32700 + zone as u32,
        }
    }

    /// Returns `true` for geographic `(lon, lat)` CRS definitions.
    #[inline]
    pub const fn is_geographic(self) -> bool {
        matches!(self, Self::Wgs84Geographic)
    }

    /// Returns `true` for planar projected `(easting, northing)` CRS definitions.
    #[inline]
    pub const fn is_projected(self) -> bool {
        !self.is_geographic()
    }

    #[inline]
    fn from_epsg_code(code: u32) -> Option<Self> {
        match code {
            4326 => Some(Self::Wgs84Geographic),
            3857 | 900_913 => Some(Self::WebMercator),
            32601..=32660 => Some(Self::UtmWgs84 {
                zone: (code - 32600) as u8,
                north: true,
            }),
            32701..=32760 => Some(Self::UtmWgs84 {
                zone: (code - 32700) as u8,
                north: false,
            }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WktKind {
    Geographic,
    Projected,
}

/// Parse and normalize a CRS definition (authority code, OGC URN/URI, PROJ string,
/// ProjJSON, or OGC WKT1/WKT2) into a [`NativeCrs`] if supported.
pub fn parse_crs(crs: &str) -> Option<NativeCrs> {
    if crs.len() > MAX_CRS_DEFINITION_BYTES {
        return None;
    }
    let trimmed = crs.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(parsed) = parse_authority_or_alias(trimmed) {
        return Some(parsed);
    }
    if trimmed.starts_with('+') || trimmed.contains("+proj=") {
        return parse_proj_string(trimmed);
    }
    if trimmed.starts_with('{') {
        return parse_projjson(trimmed);
    }
    parse_wkt_crs(trimmed)
}

/// Return the canonical `"EPSG:XXXX"` identifier for a recognized CRS string.
pub fn canonical_crs(crs: &str) -> Option<String> {
    parse_crs(crs).map(NativeCrs::canonical_code)
}

/// Compare two CRS strings for equivalence under Skarve's traditional GIS `(x, y)` axis order.
/// Returns `None` if either CRS is outside the native pure-Rust registry.
pub fn crs_equivalent(src_crs: &str, dst_crs: &str) -> Option<bool> {
    let a = parse_crs(src_crs)?;
    let b = parse_crs(dst_crs)?;
    Some(a == b)
}

/// Returns `true` when both `src_crs` and `dst_crs` are recognized by the pure-Rust engine.
pub fn can_transform(src_crs: &str, dst_crs: &str) -> bool {
    parse_crs(src_crs).is_some() && parse_crs(dst_crs).is_some()
}

/// Transform a single 2D coordinate `(x, y)` from `src_crs` to `dst_crs`.
pub fn transform_point(src_crs: &str, dst_crs: &str, x: f64, y: f64) -> Result<(f64, f64)> {
    let mut xs = [x];
    let mut ys = [y];
    transform_coords_in_place(src_crs, dst_crs, &mut xs, &mut ys)?;
    Ok((xs[0], ys[0]))
}

/// Transform slices `(xs, ys)` in place from `src_crs` into `dst_crs` via
/// `src -> WGS84 (lon_rad, lat_rad) -> dst`.
///
/// Fails closed on unrecognized CRS definitions, mismatched slice lengths,
/// non-finite inputs or outputs, or out-of-domain coordinates
/// (`|lat| > 85.05112878` for `EPSG:3857`, `|lat| > 84.5` for UTM).
pub fn transform_coords_in_place(
    src_crs: &str,
    dst_crs: &str,
    xs: &mut [f64],
    ys: &mut [f64],
) -> Result<()> {
    ensure!(
        xs.len() == ys.len(),
        "coordinate slice length mismatch ({} vs {})",
        xs.len(),
        ys.len()
    );
    let src = parse_crs(src_crs).ok_or_else(|| {
        anyhow::anyhow!("unsupported source CRS for native projection: {src_crs}")
    })?;
    let dst = parse_crs(dst_crs).ok_or_else(|| {
        anyhow::anyhow!("unsupported target CRS for native projection: {dst_crs}")
    })?;

    if src == dst {
        for (&x, &y) in xs.iter().zip(ys.iter()) {
            validate_domain_in_crs(src, x, y)?;
        }
        return Ok(());
    }

    let e_wgs84 = WGS84_E2.sqrt();
    for (x, y) in xs.iter_mut().zip(ys.iter_mut()) {
        let xin = *x;
        let yin = *y;
        ensure!(
            xin.is_finite() && yin.is_finite(),
            "nonfinite input coordinate"
        );

        let (lon_rad, lat_rad) = match src {
            NativeCrs::Wgs84Geographic => {
                ensure!(
                    (-90.0..=90.0).contains(&yin) && (-360.0..=360.0).contains(&xin),
                    "geographic coordinate ({xin}, {yin}) out of valid WGS84 domain"
                );
                (xin.to_radians(), yin.to_radians())
            }
            NativeCrs::WebMercator => web_mercator_inverse(xin, yin)?,
            NativeCrs::UtmWgs84 { zone, north } => {
                utm_wgs84_inverse(zone, north, xin, yin, e_wgs84)?
            }
        };

        ensure!(
            lon_rad.is_finite() && lat_rad.is_finite(),
            "intermediate WGS84 coordinate is nonfinite"
        );

        let (xout, yout) = match dst {
            NativeCrs::Wgs84Geographic => {
                let lat_deg = lat_rad.to_degrees();
                ensure!(
                    (-90.0..=90.0).contains(&lat_deg),
                    "reprojected latitude {lat_deg} exceeds [-90, 90]"
                );
                let lon_deg = normalize_lon_deg(lon_rad.to_degrees());
                (lon_deg, lat_deg)
            }
            NativeCrs::WebMercator => web_mercator_forward(lon_rad, lat_rad)?,
            NativeCrs::UtmWgs84 { zone, north } => {
                utm_wgs84_forward(zone, north, lon_rad, lat_rad, e_wgs84)?
            }
        };

        ensure!(
            xout.is_finite() && yout.is_finite(),
            "reprojected coordinate is nonfinite"
        );
        *x = xout;
        *y = yout;
    }
    Ok(())
}

fn validate_domain_in_crs(crs: NativeCrs, x: f64, y: f64) -> Result<()> {
    ensure!(x.is_finite() && y.is_finite(), "nonfinite input coordinate");
    match crs {
        NativeCrs::Wgs84Geographic => {
            ensure!(
                (-90.0..=90.0).contains(&y) && (-360.0..=360.0).contains(&x),
                "geographic coordinate ({x}, {y}) out of valid WGS84 domain"
            );
        }
        NativeCrs::WebMercator => {
            let _ = web_mercator_inverse(x, y)?;
        }
        NativeCrs::UtmWgs84 { zone, north } => {
            let _ = utm_wgs84_inverse(zone, north, x, y, WGS84_E2.sqrt())?;
        }
    }
    Ok(())
}

#[inline]
fn normalize_lon_deg(lon_deg: f64) -> f64 {
    if (-180.0..=180.0).contains(&lon_deg) {
        lon_deg
    } else {
        let wrapped = (lon_deg + 180.0).rem_euclid(360.0) - 180.0;
        if wrapped == -180.0 && lon_deg > 0.0 {
            180.0
        } else {
            wrapped
        }
    }
}

#[inline]
fn wrap_dlon_rad(dlon: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    if (-PI..=PI).contains(&dlon) {
        dlon
    } else {
        (dlon + PI).rem_euclid(TAU) - PI
    }
}

#[inline]
fn web_mercator_forward(lon_rad: f64, lat_rad: f64) -> Result<(f64, f64)> {
    let lat_deg = lat_rad.to_degrees();
    ensure!(
        lat_deg.abs() <= MAX_WEBMERCATOR_LAT_DEG,
        "latitude {lat_deg} exceeds EPSG:3857 domain (|lat| <= {MAX_WEBMERCATOR_LAT_DEG})"
    );
    let lon_wrapped = wrap_dlon_rad(lon_rad);
    let x = WGS84_A * lon_wrapped;
    let y = WGS84_A * lat_rad.tan().asinh();
    ensure!(
        x.is_finite() && y.is_finite(),
        "nonfinite Web Mercator projection result"
    );
    Ok((x, y))
}

#[inline]
fn web_mercator_inverse(x: f64, y: f64) -> Result<(f64, f64)> {
    let max_extent = WGS84_A * std::f64::consts::PI;
    // Admit tiny sub-millimeter rounding around the +/- 20037508.342789244 m boundary,
    // then strictly enforce |lat_deg| <= MAX_WEBMERCATOR_LAT_DEG.
    ensure!(
        x.abs() <= max_extent * 2.0 && y.abs() <= max_extent + 1.0,
        "EPSG:3857 coordinate ({x}, {y}) exceeds Web Mercator domain"
    );
    let lon_rad = x / WGS84_A;
    let lat_rad = (y / WGS84_A).sinh().atan();
    let lat_deg = lat_rad.to_degrees();
    ensure!(
        lat_deg.is_finite() && lat_deg.abs() <= MAX_WEBMERCATOR_LAT_DEG,
        "EPSG:3857 northing {y} maps to out-of-domain latitude {lat_deg}"
    );
    Ok((lon_rad, lat_rad))
}

#[inline]
fn utm_central_meridian_rad(zone: u8) -> f64 {
    ((6 * (zone as i32) - 183) as f64).to_radians()
}

/// Conformal tangent `tau' = tan(chi)` from geodetic tangent `tau = tan(phi)`.
#[inline]
fn geodetic_tau_to_conformal_tau(tau: f64, e: f64) -> f64 {
    let hypot_tau = 1.0_f64.hypot(tau);
    let sin_phi = tau / hypot_tau;
    let sigma = (e * (e * sin_phi).atanh()).sinh();
    tau * 1.0_f64.hypot(sigma) - sigma * hypot_tau
}

/// Krüger 6th-order Transverse Mercator forward projection on WGS84.
fn utm_wgs84_forward(
    zone: u8,
    north: bool,
    lon_rad: f64,
    lat_rad: f64,
    e: f64,
) -> Result<(f64, f64)> {
    ensure!((1..=60).contains(&zone), "invalid UTM zone {zone}");
    let lat_deg = lat_rad.to_degrees();
    ensure!(
        lat_deg.abs() <= MAX_UTM_LAT_DEG,
        "latitude {lat_deg} exceeds UTM domain (|lat| <= {MAX_UTM_LAT_DEG})"
    );
    let lon0 = utm_central_meridian_rad(zone);
    let dlon = wrap_dlon_rad(lon_rad - lon0);
    ensure!(
        dlon.abs() <= MAX_UTM_DLON_RAD,
        "longitude offset {:.4} deg exceeds UTM zone {zone} domain",
        dlon.to_degrees()
    );

    let tau = lat_rad.tan();
    let tau_prime = geodetic_tau_to_conformal_tau(tau, e);

    let (sin_dlon, cos_dlon) = dlon.sin_cos();
    let xi_prime = tau_prime.atan2(cos_dlon);
    let eta_prime = (sin_dlon / tau_prime.hypot(cos_dlon)).asinh();

    let mut xi = xi_prime;
    let mut eta = eta_prime;
    for (idx, &alpha) in KRUGER_ALPHA.iter().enumerate() {
        let two_j = 2.0 * ((idx + 1) as f64);
        let (sin_2j_xi, cos_2j_xi) = (two_j * xi_prime).sin_cos();
        let two_j_eta = two_j * eta_prime;
        let sinh_2j_eta = two_j_eta.sinh();
        let cosh_2j_eta = 1.0_f64.hypot(sinh_2j_eta);
        xi += alpha * sin_2j_xi * cosh_2j_eta;
        eta += alpha * cos_2j_xi * sinh_2j_eta;
    }

    let false_northing = if north { 0.0 } else { UTM_SOUTH_FALSE_NORTHING };
    let easting = UTM_FALSE_EASTING + UTM_K0_A * eta;
    let northing = false_northing + UTM_K0_A * xi;
    ensure!(
        easting.is_finite() && northing.is_finite(),
        "nonfinite UTM forward projection result"
    );
    Ok((easting, northing))
}

/// Krüger 6th-order Transverse Mercator inverse projection on WGS84.
fn utm_wgs84_inverse(
    zone: u8,
    north: bool,
    easting: f64,
    northing: f64,
    e: f64,
) -> Result<(f64, f64)> {
    ensure!((1..=60).contains(&zone), "invalid UTM zone {zone}");
    let false_northing = if north { 0.0 } else { UTM_SOUTH_FALSE_NORTHING };
    let dx = easting - UTM_FALSE_EASTING;
    let dy = northing - false_northing;
    ensure!(
        dx.abs() <= MAX_UTM_EASTING_OFFSET_M && dy.abs() <= MAX_UTM_NORTHING_OFFSET_M,
        "UTM coordinate ({easting}, {northing}) exceeds valid zone {zone} domain"
    );

    let xi = dy / UTM_K0_A;
    let eta = dx / UTM_K0_A;

    let mut xi_prime = xi;
    let mut eta_prime = eta;
    for (idx, &beta) in KRUGER_BETA.iter().enumerate() {
        let two_j = 2.0 * ((idx + 1) as f64);
        let (sin_2j_xi, cos_2j_xi) = (two_j * xi).sin_cos();
        let two_j_eta = two_j * eta;
        let sinh_2j_eta = two_j_eta.sinh();
        let cosh_2j_eta = 1.0_f64.hypot(sinh_2j_eta);
        xi_prime -= beta * sin_2j_xi * cosh_2j_eta;
        eta_prime -= beta * cos_2j_xi * sinh_2j_eta;
    }

    let sinh_eta_p = eta_prime.sinh();
    let (sin_xi_p, cos_xi_p) = xi_prime.sin_cos();
    let tau_prime = sin_xi_p / sinh_eta_p.hypot(cos_xi_p);
    let dlon = sinh_eta_p.atan2(cos_xi_p);
    ensure!(
        dlon.abs() <= MAX_UTM_DLON_RAD + 1e-6,
        "UTM coordinate ({easting}, {northing}) maps outside zone {zone} longitude domain"
    );

    // Invert tau'(tau) = tau_prime via Newton-Raphson (Karney 2011 Eqs. 19-21).
    let one_minus_e2 = 1.0 - WGS84_E2;
    let mut tau = tau_prime;
    for _ in 0..8 {
        let tau_i_prime = geodetic_tau_to_conformal_tau(tau, e);
        let diff = tau_prime - tau_i_prime;
        let d_tau = (diff / 1.0_f64.hypot(tau_i_prime))
            * ((1.0 + one_minus_e2 * tau * tau) / (one_minus_e2 * 1.0_f64.hypot(tau)));
        tau += d_tau;
        if d_tau.abs() <= 1e-15 * (1.0 + tau.abs()) {
            break;
        }
    }

    let lat_rad = tau.atan();
    let lat_deg = lat_rad.to_degrees();
    ensure!(
        lat_deg.is_finite() && lat_deg.abs() <= MAX_UTM_LAT_DEG,
        "UTM coordinate ({easting}, {northing}) maps to out-of-domain latitude {lat_deg}"
    );
    let lon_rad = utm_central_meridian_rad(zone) + dlon;
    Ok((lon_rad, lat_rad))
}

fn parse_authority_or_alias(s: &str) -> Option<NativeCrs> {
    if s.eq_ignore_ascii_case("WGS84")
        || s.eq_ignore_ascii_case("WGS 84")
        || s.eq_ignore_ascii_case("OGC:CRS84")
        || s.eq_ignore_ascii_case("CRS:84")
        || s.eq_ignore_ascii_case("CRS84")
    {
        return Some(NativeCrs::Wgs84Geographic);
    }

    if let Some(rest) = strip_ascii_prefix_ci(s, "EPSG:") {
        let code_str = rest.strip_prefix(':').unwrap_or(rest).trim();
        let code = code_str.parse::<u32>().ok()?;
        return NativeCrs::from_epsg_code(code);
    }

    // OGC URNs, e.g. `urn:ogc:def:crs:EPSG::4326`, `urn:ogc:def:crs:EPSG:9.9:32631`,
    // `urn:ogc:def:crs:OGC:1.3:CRS84`, `urn:ogc:def:crs:OGC::CRS84`.
    if let Some(rest) = strip_ascii_prefix_ci(s, "urn:ogc:def:crs:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() == 3 {
            let auth = parts[0].trim();
            let code = parts[2].trim();
            if auth.eq_ignore_ascii_case("OGC")
                && (code.eq_ignore_ascii_case("CRS84") || code == "84")
            {
                return Some(NativeCrs::Wgs84Geographic);
            }
            if auth.eq_ignore_ascii_case("EPSG") {
                return NativeCrs::from_epsg_code(code.parse::<u32>().ok()?);
            }
        }
        return None;
    }

    // OGC HTTP/HTTPS CRS URIs, e.g. `http://www.opengis.net/def/crs/EPSG/0/32631`
    // or `http://www.opengis.net/def/crs/OGC/1.3/CRS84`.
    let uri_rest = strip_ascii_prefix_ci(s, "https://www.opengis.net/def/crs/")
        .or_else(|| strip_ascii_prefix_ci(s, "http://www.opengis.net/def/crs/"));
    if let Some(rest) = uri_rest {
        let parts: Vec<&str> = rest.trim_end_matches('/').split('/').collect();
        if parts.len() == 3 {
            let auth = parts[0].trim();
            let code = parts[2].trim();
            if auth.eq_ignore_ascii_case("OGC")
                && (code.eq_ignore_ascii_case("CRS84") || code == "84")
            {
                return Some(NativeCrs::Wgs84Geographic);
            }
            if auth.eq_ignore_ascii_case("EPSG") {
                return NativeCrs::from_epsg_code(code.parse::<u32>().ok()?);
            }
        }
        return None;
    }

    None
}

fn parse_proj_string(s: &str) -> Option<NativeCrs> {
    let mut proj: Option<&str> = None;
    let mut zone: Option<u8> = None;
    let mut south = false;
    let mut datum: Option<&str> = None;
    let mut ellps: Option<&str> = None;
    let mut a_param: Option<f64> = None;
    let mut b_param: Option<f64> = None;
    let mut k_param: Option<f64> = None;
    let mut x0_param: Option<f64> = None;
    let mut y0_param: Option<f64> = None;

    for raw_tok in s.split_whitespace() {
        let tok = raw_tok.strip_prefix('+').unwrap_or(raw_tok);
        if tok.is_empty() || tok.eq_ignore_ascii_case("no_defs") || tok.eq_ignore_ascii_case("over")
        {
            continue;
        }
        if tok.eq_ignore_ascii_case("south") {
            south = true;
            continue;
        }
        let (k, v) = tok.split_once('=')?;
        if k.eq_ignore_ascii_case("proj") {
            proj = Some(v);
        } else if k.eq_ignore_ascii_case("zone") {
            zone = Some(v.parse::<u8>().ok()?);
        } else if k.eq_ignore_ascii_case("datum") {
            datum = Some(v);
        } else if k.eq_ignore_ascii_case("ellps") {
            ellps = Some(v);
        } else if k.eq_ignore_ascii_case("a") {
            a_param = Some(v.parse::<f64>().ok()?);
        } else if k.eq_ignore_ascii_case("b") {
            b_param = Some(v.parse::<f64>().ok()?);
        } else if k.eq_ignore_ascii_case("k") || k.eq_ignore_ascii_case("k_0") {
            k_param = Some(v.parse::<f64>().ok()?);
        } else if k.eq_ignore_ascii_case("x_0") {
            x0_param = Some(v.parse::<f64>().ok()?);
        } else if k.eq_ignore_ascii_case("y_0") {
            y0_param = Some(v.parse::<f64>().ok()?);
        } else if k.eq_ignore_ascii_case("units") {
            if !v.eq_ignore_ascii_case("m") {
                return None;
            }
        } else if k.eq_ignore_ascii_case("nadgrids") {
            if !v.eq_ignore_ascii_case("@null") {
                return None;
            }
        } else if k.eq_ignore_ascii_case("lat_ts") || k.eq_ignore_ascii_case("lon_0") {
            let val = v.parse::<f64>().ok()?;
            if val != 0.0 {
                return None;
            }
        } else if k.eq_ignore_ascii_case("type") {
            // `+type=crs` is standard in PROJ strings.
            continue;
        } else {
            return None;
        }
    }

    let proj_name = proj?;
    let is_wgs84_datum = datum.is_none_or(|d| d.eq_ignore_ascii_case("WGS84"))
        && ellps.is_none_or(|e| e.eq_ignore_ascii_case("WGS84"));

    if proj_name.eq_ignore_ascii_case("longlat") || proj_name.eq_ignore_ascii_case("latlong") {
        if is_wgs84_datum
            && (datum.is_some() || ellps.is_some())
            && a_param.is_none()
            && b_param.is_none()
            && zone.is_none()
        {
            return Some(NativeCrs::Wgs84Geographic);
        }
        return None;
    }

    if proj_name.eq_ignore_ascii_case("webmerc") || proj_name.eq_ignore_ascii_case("merc") {
        let valid_sphere = if proj_name.eq_ignore_ascii_case("webmerc") {
            is_wgs84_datum
                && a_param.is_none_or(|a| (a - WGS84_A).abs() < 1e-6)
                && b_param.is_none_or(|b| (b - WGS84_A).abs() < 1e-6)
        } else {
            a_param.is_some_and(|a| (a - WGS84_A).abs() < 1e-6)
                && b_param.is_some_and(|b| (b - WGS84_A).abs() < 1e-6)
        };
        if valid_sphere
            && k_param.is_none_or(|k| (k - 1.0).abs() < 1e-12)
            && x0_param.is_none_or(|x0| x0 == 0.0)
            && y0_param.is_none_or(|y0| y0 == 0.0)
        {
            return Some(NativeCrs::WebMercator);
        }
        return None;
    }

    if proj_name.eq_ignore_ascii_case("utm") {
        let z = zone?;
        if (1..=60).contains(&z)
            && is_wgs84_datum
            && a_param.is_none()
            && b_param.is_none()
            && k_param.is_none_or(|k| (k - UTM_K0).abs() < 1e-12)
            && x0_param.is_none_or(|x0| x0 == UTM_FALSE_EASTING)
            && y0_param.is_none()
        {
            return Some(NativeCrs::UtmWgs84 {
                zone: z,
                north: !south,
            });
        }
    }

    None
}

fn parse_projjson(s: &str) -> Option<NativeCrs> {
    let val: serde_json::Value = serde_json::from_str(s).ok()?;
    let obj = val.as_object()?;
    let id = obj.get("id")?.as_object()?;
    let auth = id.get("authority")?.as_str()?;
    let crs = if auth.eq_ignore_ascii_case("OGC") {
        let code = id.get("code")?.as_str()?;
        if code.eq_ignore_ascii_case("CRS84") {
            NativeCrs::Wgs84Geographic
        } else {
            return None;
        }
    } else if auth.eq_ignore_ascii_case("EPSG") {
        let code_u32 = match id.get("code")? {
            serde_json::Value::Number(n) => n.as_u64().and_then(|v| u32::try_from(v).ok())?,
            serde_json::Value::String(st) => st.trim().parse::<u32>().ok()?,
            _ => return None,
        };
        NativeCrs::from_epsg_code(code_u32)?
    } else {
        return None;
    };

    if let Some(kind) = obj.get("type").and_then(serde_json::Value::as_str) {
        if kind.eq_ignore_ascii_case("GeographicCRS") && !crs.is_geographic() {
            return None;
        }
        if kind.eq_ignore_ascii_case("ProjectedCRS") && !crs.is_projected() {
            return None;
        }
    }
    Some(crs)
}

/// Quotes-aware OGC WKT1 / WKT2 parser extracting ONLY root-level (depth 1)
/// `AUTHORITY["EPSG","XXXX"]` / `ID["EPSG",XXXX]` tags and verifying consistency
/// with the outer WKT keyword (`GEOGCS`/`GEOGCRS` vs `PROJCS`/`PROJCRS`).
fn parse_wkt_crs(wkt: &str) -> Option<NativeCrs> {
    let open_pos = wkt.find(['[', '('])?;
    let outer_kw = wkt[..open_pos].trim();
    let kind = if outer_kw.eq_ignore_ascii_case("GEOGCS")
        || outer_kw.eq_ignore_ascii_case("GEOGCRS")
        || outer_kw.eq_ignore_ascii_case("GEOGRAPHICCRS")
        || outer_kw.eq_ignore_ascii_case("BASEGEOGCRS")
    {
        WktKind::Geographic
    } else if outer_kw.eq_ignore_ascii_case("PROJCS")
        || outer_kw.eq_ignore_ascii_case("PROJCRS")
        || outer_kw.eq_ignore_ascii_case("PROJECTEDCRS")
    {
        WktKind::Projected
    } else {
        return None;
    };

    let bytes = wkt.as_bytes();
    let mut depth = 0usize;
    let mut in_quotes = false;
    let mut i = 0usize;
    let mut root_name: Option<String> = None;
    let mut root_authorities: Vec<(String, String)> = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                    i += 2;
                    continue;
                }
                in_quotes = false;
            }
            i += 1;
            continue;
        }

        match b {
            b'"' => {
                if depth == 1 && root_name.is_none() {
                    if let Some((lit, next_i)) = read_wkt_quoted_string(wkt, i) {
                        root_name = Some(lit);
                        i = next_i;
                        continue;
                    }
                }
                in_quotes = true;
                i += 1;
            }
            b'[' | b'(' => {
                depth += 1;
                i += 1;
            }
            b']' | b')' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                i += 1;
                if depth == 0 {
                    // Reject trailing non-whitespace tokens after the root WKT node closes.
                    if !wkt[i..].trim().is_empty() {
                        return None;
                    }
                    break;
                }
            }
            _ if depth == 1 && b.is_ascii_alphabetic() => {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let kw = &wkt[start..i];
                let mut j = i;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len()
                    && (bytes[j] == b'[' || bytes[j] == b'(')
                    && (kw.eq_ignore_ascii_case("AUTHORITY") || kw.eq_ignore_ascii_case("ID"))
                {
                    let (node_body, end_j) = extract_balanced_wkt_node(wkt, j)?;
                    if let Some(pair) = parse_wkt_authority_args(node_body) {
                        root_authorities.push(pair);
                    }
                    i = end_j;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    if depth != 0 {
        return None;
    }

    // Prefer the tail root-level AUTHORITY / ID tag when present; fail closed if a root
    // authority exists and identifies an unsupported CRS!
    if let Some((auth, code)) = root_authorities.last() {
        let parsed = if auth.eq_ignore_ascii_case("OGC")
            && (code.eq_ignore_ascii_case("CRS84") || code == "84")
        {
            NativeCrs::Wgs84Geographic
        } else if auth.eq_ignore_ascii_case("EPSG") {
            NativeCrs::from_epsg_code(code.parse::<u32>().ok()?)?
        } else {
            return None;
        };
        return match (kind, parsed.is_geographic()) {
            (WktKind::Geographic, true) | (WktKind::Projected, false) => Some(parsed),
            _ => None,
        };
    }

    // Fallback for authority-less standard WGS84 WKT1/WKT2 strings when datum is explicitly WGS84.
    let name = root_name?;
    let upper_wkt = wkt.to_ascii_uppercase();
    let has_wgs84_datum = upper_wkt.contains("\"WGS_1984\"")
        || upper_wkt.contains("\"WGS 84\"")
        || upper_wkt.contains("\"WORLD GEODETIC SYSTEM 1984\"")
        || upper_wkt.contains("\"D_WGS_1984\"");
    // Not only the names, also the numbers must be right.
    let compact: String = upper_wkt.split_whitespace().collect();
    let compact = compact.replace('(', "[").replace(')', "]");
    let has_wgs84_shape = [",6378137", ",298.257223563"].map(|part| compact.contains(part));
    let from_greenwich = wkt_numbers(&compact, "PRIMEM[")?.iter().all(|&v| v == 0.);
    let axis_unit = *wkt_numbers(&compact, "UNIT[")?.last()?;
    if !has_wgs84_datum || has_wgs84_shape != [true; 2] || !from_greenwich {
        return None;
    }

    match kind {
        WktKind::Geographic => {
            let is_named = ["WGS 84", "WGS_1984", "GCS_WGS_1984", "WGS84"]
                .iter()
                .any(|known| name.eq_ignore_ascii_case(known));
            let in_degrees = (axis_unit - 1f64.to_radians()).abs() < 1e-12;
            (is_named && in_degrees).then_some(NativeCrs::Wgs84Geographic)
        }
        WktKind::Projected => {
            let uname = name.to_ascii_uppercase();
            let mut parameters = wkt_numbers(&compact, "PARAMETER[")?;
            if axis_unit != 1. {
                return None; // not in meters
            }
            if uname == "WGS 84 / PSEUDO-MERCATOR"
                || uname == "WGS_1984_WEB_MERCATOR_AUXILIARY_SPHERE"
            {
                let is_standard = parameters.iter().all(|v| [0., 1.].contains(v));
                return is_standard.then_some(NativeCrs::WebMercator);
            }
            for prefix in ["WGS 84 / UTM ZONE ", "WGS_1984_UTM_ZONE_"] {
                if let Some(tail) = uname.strip_prefix(prefix) {
                    let tail = tail.trim();
                    let (num_str, north) = if let Some(n) = tail.strip_suffix('N') {
                        (n, true)
                    } else if let Some(s) = tail.strip_suffix('S') {
                        (s, false)
                    } else {
                        return None;
                    };
                    let zone = num_str.parse::<u8>().ok()?;
                    let northing = if north { 0. } else { 10_000_000. };
                    let mut standard = [
                        0.,
                        f64::from(zone) * 6. - 183.,
                        UTM_K0,
                        UTM_FALSE_EASTING,
                        northing,
                    ];
                    standard.sort_unstable_by(f64::total_cmp);
                    parameters.sort_unstable_by(f64::total_cmp);
                    if (1..=60).contains(&zone) && parameters == standard {
                        return Some(NativeCrs::UtmWgs84 { zone, north });
                    }
                }
            }
            None
        }
    }
}

/// The number after the name in each node of a kind. Projection parameters have other names and
/// another order in each flavor of WKT.
fn wkt_numbers(compact_wkt: &str, node: &str) -> Option<Vec<f64>> {
    let nodes = compact_wkt.split(node).skip(1);
    nodes
        .map(|node| {
            let number = node.split([',', ']']).nth(1)?;
            number.parse().ok().map(|v: f64| v + 0.) // no negative zero
        })
        .collect()
}

fn read_wkt_quoted_string(s: &str, quote_idx: usize) -> Option<(String, usize)> {
    let bytes = s.as_bytes();
    if bytes.get(quote_idx).copied() != Some(b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = quote_idx + 1;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                out.push('"');
                i += 2;
                continue;
            }
            return Some((out, i + 1));
        }
        let ch = s[i..].chars().next()?;
        out.push(ch);
        i += ch.len_utf8();
    }
    None
}

fn extract_balanced_wkt_node(s: &str, open_idx: usize) -> Option<(&str, usize)> {
    let bytes = s.as_bytes();
    let open = *bytes.get(open_idx)?;
    if open != b'[' && open != b'(' {
        return None;
    }
    let mut depth = 0usize;
    let mut in_quotes = false;
    let mut i = open_idx;
    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                    i += 2;
                    continue;
                }
                in_quotes = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_quotes = true,
            b'[' | b'(' => depth += 1,
            b']' | b')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some((&s[open_idx + 1..i], i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn parse_wkt_authority_args(body: &str) -> Option<(String, String)> {
    let bytes = body.as_bytes();
    let mut in_quotes = false;
    let mut depth = 0usize;
    let mut split_at = None;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'"' {
                    i += 2;
                    continue;
                }
                in_quotes = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_quotes = true,
            b'[' | b'(' => depth += 1,
            b']' | b')' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                split_at = Some(i);
                break;
            }
            _ => {}
        }
        i += 1;
    }
    let comma = split_at?;
    let raw_auth = body[..comma].trim();
    let after_comma = body[comma + 1..].trim();
    // Ignore optional 3rd argument in WKT2 `ID["EPSG",32631,"12.0"]` or `CITATION[...]`.
    let raw_code = match after_comma.find(',') {
        Some(c) if !after_comma[..c].starts_with('"') => after_comma[..c].trim(),
        _ => {
            if after_comma.starts_with('"') {
                let (lit, _) = read_wkt_quoted_string(after_comma, 0)?;
                return Some((unquote_wkt_atom(raw_auth), lit.trim().to_owned()));
            }
            after_comma
        }
    };
    Some((unquote_wkt_atom(raw_auth), unquote_wkt_atom(raw_code)))
}

fn unquote_wkt_atom(atom: &str) -> String {
    let t = atom.trim();
    if t.starts_with('"') {
        if let Some((lit, _)) = read_wkt_quoted_string(t, 0) {
            return lit.trim().to_owned();
        }
    }
    t.trim_matches('"').trim().to_owned()
}

fn strip_ascii_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brussels_wgs84_utm31n_webmercator_submillimeter_and_roundtrip() {
        // Grand-Place, Brussels: (lon, lat) = (4.3517, 50.8503) in traditional GIS order.
        let lon = 4.3517_f64;
        let lat = 50.8503_f64;

        // Verify against PROJ 9 exact reference values (< 0.05 mm = 5e-5 m).
        let (utm_e, utm_n) = transform_point("EPSG:4326", "EPSG:32631", lon, lat).unwrap();
        assert!(
            (utm_e - 595_151.349_960_603_1).abs() < 5e-5,
            "Brussels UTM31N easting mismatch: {utm_e}"
        );
        assert!(
            (utm_n - 5_634_048.380_233_487).abs() < 5e-5,
            "Brussels UTM31N northing mismatch: {utm_n}"
        );

        let (wm_x, wm_y) = transform_point("OGC:CRS84", "EPSG:3857", lon, lat).unwrap();
        assert!(
            (wm_x - 484_429.028_085_088_6).abs() < 5e-5,
            "Brussels EPSG:3857 x mismatch: {wm_x}"
        );
        assert!(
            (wm_y - 6_594_856.123_329_229).abs() < 5e-5,
            "Brussels EPSG:3857 y mismatch: {wm_y}"
        );

        // Chained round-trip: EPSG:4326 -> EPSG:32631 -> EPSG:3857 -> EPSG:32631 -> EPSG:4326.
        let (wm_from_utm_x, wm_from_utm_y) =
            transform_point("EPSG:32631", "EPSG:3857", utm_e, utm_n).unwrap();
        assert!((wm_from_utm_x - wm_x).abs() < 1e-4);
        assert!((wm_from_utm_y - wm_y).abs() < 1e-4);

        let (utm_back_e, utm_back_n) =
            transform_point("EPSG:3857", "EPSG:32631", wm_from_utm_x, wm_from_utm_y).unwrap();
        assert!((utm_back_e - utm_e).abs() < 1e-4);
        assert!((utm_back_n - utm_n).abs() < 1e-4);

        let (lon_back, lat_back) =
            transform_point("EPSG:32631", "CRS:84", utm_back_e, utm_back_n).unwrap();
        assert!((lon_back - lon).abs() < 1e-10);
        assert!((lat_back - lat).abs() < 1e-10);
    }

    #[test]
    fn southern_hemisphere_rio_equator_high_latitudes_and_all_120_utm_zones() {
        // Rio de Janeiro: (lon, lat) = (-43.1729, -22.9068) -> EPSG:32723 (UTM 23S).
        let (rio_e, rio_n) = transform_point("WGS84", "EPSG:32723", -43.1729, -22.9068).unwrap();
        assert!(
            (rio_e - 687_394.593_291_122_1).abs() < 5e-5,
            "Rio UTM23S easting mismatch: {rio_e}"
        );
        assert!(
            (rio_n - 7_465_634.127_714_327_5).abs() < 5e-5,
            "Rio UTM23S northing mismatch: {rio_n}"
        );
        let (rio_lon, rio_lat) = transform_point("EPSG:32723", "EPSG:4326", rio_e, rio_n).unwrap();
        assert!((rio_lon - (-43.1729)).abs() < 1e-10);
        assert!((rio_lat - (-22.9068)).abs() < 1e-10);

        // Equator on central meridian of UTM 1N (-177, 0) -> exact (500_000, 0).
        let (eq_e, eq_n) = transform_point("EPSG:4326", "EPSG:32601", -177.0, 0.0).unwrap();
        assert!((eq_e - 500_000.0).abs() < 1e-9);
        assert!(eq_n.abs() < 1e-9);

        // High latitude (18.0 E, 84.0 N) in UTM 33N (central meridian 15 E, dlon = +3 deg).
        let (hi_e, hi_n) = transform_point("EPSG:4326", "EPSG:32633", 18.0, 84.0).unwrap();
        assert!(
            (hi_e - 534_994.655_061_136_5).abs() < 5e-5,
            "84N UTM33N easting mismatch: {hi_e}"
        );
        assert!(
            (hi_n - 9_329_005.182_447_437).abs() < 5e-5,
            "84N UTM33N northing mismatch: {hi_n}"
        );

        // Zone boundary (+3 deg from central meridian at Brussels latitude: lon = 6.0 E).
        let (zb_e, zb_n) = transform_point("EPSG:4326", "EPSG:32631", 6.0, 50.8503).unwrap();
        assert!((zb_e - 711_165.957_520_670_1).abs() < 5e-5);
        assert!((zb_n - 5_637_466.866_190_626).abs() < 5e-5);

        // Verify < 1e-7 m round-trip across all 60 North and 60 South UTM zones.
        for zone in 1u8..=60 {
            let cm = (6 * (zone as i32) - 183) as f64;
            let lon_n = normalize_lon_deg(cm + 2.75);
            let lat_n = 37.42;
            let code_n = format!("EPSG:{}", 32600 + zone as u32);
            let (en, nn) = transform_point("EPSG:4326", &code_n, lon_n, lat_n).unwrap();
            let (ln_b, ltn_b) = transform_point(&code_n, "EPSG:4326", en, nn).unwrap();
            let (en2, nn2) = transform_point("EPSG:4326", &code_n, ln_b, ltn_b).unwrap();
            assert!((en2 - en).abs() < 1e-7 && (nn2 - nn).abs() < 1e-7);

            let lon_s = normalize_lon_deg(cm - 2.75);
            let lat_s = -33.86;
            let code_s = format!("EPSG:{}", 32700 + zone as u32);
            let (es, ns) = transform_point("EPSG:4326", &code_s, lon_s, lat_s).unwrap();
            let (ls_b, lts_b) = transform_point(&code_s, "EPSG:4326", es, ns).unwrap();
            let (es2, ns2) = transform_point("EPSG:4326", &code_s, ls_b, lts_b).unwrap();
            assert!((es2 - es).abs() < 1e-7 && (ns2 - ns).abs() < 1e-7);
        }
    }

    #[test]
    fn wkt_authorities_aliases_and_fail_closed_domain_validation() {
        let wkt1_utm31n = r#"PROJCS["WGS 84 / UTM zone 31N",GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563,AUTHORITY["EPSG","7030"]],AUTHORITY["EPSG","6326"]],PRIMEM["Greenwich",0,AUTHORITY["EPSG","8901"]],UNIT["degree",0.0174532925199433,AUTHORITY["EPSG","9122"]],AUTHORITY["EPSG","4326"]],PROJECTION["Transverse_Mercator"],PARAMETER["latitude_of_origin",0],PARAMETER["central_meridian",3],PARAMETER["scale_factor",0.9996],PARAMETER["false_easting",500000],PARAMETER["false_northing",0],UNIT["metre",1,AUTHORITY["EPSG","9001"]],AXIS["Easting",EAST],AXIS["Northing",NORTH],AUTHORITY["EPSG","32631"]]"#;
        let wkt2_utm23s = r#"PROJCRS["WGS 84 / UTM zone 23S",BASEGEOGCRS["WGS 84",DATUM["World Geodetic System 1984",ELLIPSOID["WGS 84",6378137,298.257223563,LENGTHUNIT["metre",1]]],PRIMEM["Greenwich",0,ANGLEUNIT["degree",0.0174532925199433]],ID["EPSG",4326]],CONVERSION["UTM zone 23S",METHOD["Transverse Mercator",ID["EPSG",9807]]],CS[Cartesian,2],USAGE[SCOPE["Navigation"],AREA["Brazil"]],ID["EPSG",32723]]"#;
        let wkt1_4326 = r#"GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563]],PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433],AUTHORITY["EPSG","4326"]]"#;

        assert_eq!(canonical_crs(wkt1_utm31n).as_deref(), Some("EPSG:32631"));
        assert_eq!(canonical_crs(wkt2_utm23s).as_deref(), Some("EPSG:32723"));
        assert_eq!(canonical_crs(wkt1_4326).as_deref(), Some("EPSG:4326"));
        assert_eq!(canonical_crs("EPSG:900913").as_deref(), Some("EPSG:3857"));
        assert_eq!(canonical_crs("OGC:CRS84").as_deref(), Some("EPSG:4326"));
        assert_eq!(
            canonical_crs("http://www.opengis.net/def/crs/EPSG/0/32632").as_deref(),
            Some("EPSG:32632")
        );
        assert_eq!(
            canonical_crs(r#"{"type":"ProjectedCRS","id":{"authority":"EPSG","code":3857}}"#)
                .as_deref(),
            Some("EPSG:3857")
        );

        // An unsupported custom Albers PROJCS containing an inner GEOGCS[..., AUTHORITY["EPSG","4326"]]
        // MUST NOT be misclassified as EPSG:4326!
        let custom_albers_no_root_auth = r#"PROJCS["Custom_Albers",GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563]],PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433],AUTHORITY["EPSG","4326"]],PROJECTION["Albers_Conic_Equal_Area"],UNIT["metre",1]]"#;
        assert!(parse_crs(custom_albers_no_root_auth).is_none());
        assert!(!can_transform(custom_albers_no_root_auth, "EPSG:4326"));

        // Without a code, the numbers must be right and not only the name.
        let esri = r#"GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]"#;
        let utm = format!(
            r#"PROJCS["WGS_1984_UTM_Zone_33S",{esri},PROJECTION["Transverse_Mercator"],PARAMETER["False_Easting",500000.0],PARAMETER["False_Northing",10000000.0],PARAMETER["Central_Meridian",15.0],PARAMETER["Scale_Factor",0.9996],PARAMETER["Latitude_Of_Origin",0.0],UNIT["Meter",1.0]]"#
        );
        let mercator = format!(
            r#"PROJCS["WGS_1984_Web_Mercator_Auxiliary_Sphere",{esri},PROJECTION["Mercator_Auxiliary_Sphere"],PARAMETER["False_Easting",0.0],PARAMETER["False_Northing",0.0],PARAMETER["Central_Meridian",0.0],PARAMETER["Standard_Parallel_1",0.0],PARAMETER["Auxiliary_Sphere_Type",0.0],UNIT["Meter",1.0]]"#
        );
        let utm2 = r#"PROJCRS["WGS 84 / UTM zone 33S",
            BASEGEOGCRS["WGS 84", DATUM["World Geodetic System 1984",
                ELLIPSOID["WGS 84", 6378137, 298.257223563, LENGTHUNIT["metre", 1]]],
                PRIMEM["Greenwich", 0, ANGLEUNIT["degree", 0.0174532925199433]]],
            CONVERSION["UTM zone 33S", METHOD["Transverse Mercator", ID["EPSG", 9807]],
                PARAMETER["Latitude of natural origin", 0, ANGLEUNIT["degree", 0.0174532925199433]],
                PARAMETER["Longitude of natural origin", 15, ANGLEUNIT["degree", 0.0174532925199433]],
                PARAMETER["Scale factor at natural origin", 0.9996, SCALEUNIT["unity", 1]],
                PARAMETER["False easting", 500000, LENGTHUNIT["metre", 1]],
                PARAMETER["False northing", 10000000, LENGTHUNIT["metre", 1]]],
            CS[Cartesian, 2], AXIS["(E)", east], AXIS["(N)", north], LENGTHUNIT["metre", 1.0]]"#;
        assert_eq!(
            canonical_crs(&utm.replace('[', "(").replace(']', ")")).as_deref(),
            Some("EPSG:32733")
        );
        for (wkt, code, number, other) in [
            (esri, "EPSG:4326", "6378137", "6371000"),
            (&utm, "EPSG:32733", "15.0", "16.0"),
            (&utm, "EPSG:32733", "0.9996", "0.9999"),
            (
                &mercator,
                "EPSG:3857",
                r#"Meridian",0.0"#,
                r#"Meridian",10.0"#,
            ),
            (utm2, "EPSG:32733", "500000", "500001"),
            (
                utm2,
                "EPSG:32733",
                r#"["metre", 1.0]"#,
                r#"["kilometre", 1000]"#,
            ),
            (
                esri,
                "EPSG:4326",
                "0.0174532925199433",
                "0.0157079632679489",
            ),
            (
                esri,
                "EPSG:4326",
                r#""Greenwich",0.0"#,
                r#""Paris",2.33722917"#,
            ),
        ] {
            assert_eq!(canonical_crs(wkt).as_deref(), Some(code));
            assert!(wkt.contains(number));
            assert_eq!(canonical_crs(&wkt.replace(number, other)), None);
        }

        // Transform using WKT definitions directly.
        let mut xs = [4.3517];
        let mut ys = [50.8503];
        transform_coords_in_place(wkt1_4326, wkt1_utm31n, &mut xs, &mut ys).unwrap();
        assert!((xs[0] - 595_151.349_960_6).abs() < 1e-4);
        assert!((ys[0] - 5_634_048.380_233_5).abs() < 1e-4);

        // Fail-closed domain checks:
        assert!(transform_point("EPSG:4326", "EPSG:3857", 0.0, 85.1).is_err());
        assert!(transform_point("EPSG:4326", "EPSG:32631", 3.0, 84.6).is_err());
        assert!(transform_point("EPSG:4326", "EPSG:32631", f64::NAN, 50.0).is_err());
        assert!(transform_point("EPSG:4326", "EPSG:2154", 2.35, 48.85).is_err());
        assert!(
            transform_coords_in_place("EPSG:4326", "EPSG:3857", &mut [0.0, 1.0], &mut [0.0])
                .is_err()
        );
    }
}
