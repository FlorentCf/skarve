//! Finds out which CRS a GeoTIFF has.
use crate::source::LOCAL_CRS;
use anyhow::{Result, bail, ensure};

/// The keys that say where a GeoTIFF is.
pub(crate) struct GeoKeys {
    /// Four numbers for each key after the first four: the key, the tag that holds its value or
    /// 0, how many values it has, and the value itself or its place in the tag.
    pub directory: Vec<u16>,
    pub doubles: Vec<f64>,
    pub text: String,
}

const MODEL: u16 = 1024;
const GEOGRAPHIC_CRS: u16 = 2048;
const PROJECTED_CRS: u16 = 3072;
const RASTER_TYPE: u16 = 1025;
/// Value of a key for a CRS that is described by other keys.
pub(crate) const USER_DEFINED: u16 = 32767;

impl GeoKeys {
    pub fn is_whole(&self) -> bool {
        let count = self.directory.get(3).map(|&count| usize::from(count));
        count.is_some_and(|count| self.directory.len() >= 4 + count * 4)
    }

    /// The place of the value of a key, if it is stored in this tag. A 0 means the directory.
    fn find(&self, key: u16, tag: u16) -> Option<(usize, usize)> {
        let count = usize::from(self.directory[3]);
        let mut entries = self.directory[4..].chunks_exact(4).take(count);
        let entry = entries.find(|e| e[0] == key && e[1] == tag)?;
        Some((entry[3].into(), entry[2].into()))
    }

    /// A number that is stored in the directory itself.
    pub fn number(&self, key: u16) -> Option<u16> {
        self.find(key, 0).map(|(value, _)| value as u16)
    }

    #[cfg(any(test, not(feature = "gdal")))]
    pub fn doubles(&self, key: u16) -> Option<&[f64]> {
        let (start, count) = self.find(key, 34736)?;
        self.doubles.get(start..start + count)
    }

    #[cfg(any(test, not(feature = "gdal")))]
    pub fn double(&self, key: u16) -> Option<f64> {
        self.doubles(key)?.first().copied()
    }

    #[cfg(any(test, not(feature = "gdal")))]
    pub fn text(&self, key: u16) -> Option<&str> {
        let (start, count) = self.find(key, 34737)?;
        let end = self.text.len().min(start + count); // the last character may be missing
        self.text.get(start..end)
    }

    /// Whether coordinates belong to the centers of pixels and not to their corners. `None` if
    /// that is unclear.
    pub fn is_point(&self) -> Option<bool> {
        match self.number(RASTER_TYPE) {
            None | Some(1) => Some(false),
            Some(2) => Some(true),
            _ => None,
        }
    }

    /// The EPSG code of the CRS. A geographic code may also belong to the base of a projection
    /// that has no code, or that GeoTIFF has no keys for.
    fn code(&self) -> Option<String> {
        let key = match self.number(MODEL) {
            Some(2) => GEOGRAPHIC_CRS,
            Some(1 | USER_DEFINED) | None => PROJECTED_CRS,
            _ => return None,
        };
        let code = self.number(key)?;
        (1..USER_DEFINED)
            .contains(&code)
            .then(|| format!("EPSG:{code}"))
    }

    /// Whether the CRS is only described, and has no code.
    #[cfg(not(feature = "gdal"))]
    fn is_user_defined(&self) -> bool {
        [PROJECTED_CRS, GEOGRAPHIC_CRS].map(|key| self.number(key)) != [None; 2]
    }

    /// Ask GDAL for the CRS that these keys describe. They are passed on in a file of one pixel.
    #[cfg(feature = "gdal")]
    fn describe(&self) -> Result<Option<String>> {
        use std::sync::atomic::{AtomicU64, Ordering};

        static NUMBER: AtomicU64 = AtomicU64::new(0);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let path = format!("/vsimem/skarve_crs_{number}.tif");
        gdal::vsi::create_mem_file(&path, self.to_tiff())?;
        let crs = gdal::Dataset::open(&path).and_then(|dataset| dataset.spatial_ref());
        gdal::vsi::unlink_mem_file(&path)?;
        crs.ok().as_ref().map_or(Ok(None), crs_name)
    }

    #[cfg(feature = "gdal")]
    fn to_tiff(&self) -> Vec<u8> {
        const SHORT: u16 = 3;
        let short = |value: u16| value.to_le_bytes().to_vec();
        let shorts = |values: &[u16]| values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut tags: Vec<(u16, u16, usize, Vec<u8>)> = vec![
            (256, SHORT, 1, short(1)), // width
            (257, SHORT, 1, short(1)), // height
            (258, SHORT, 1, short(8)), // bits of a sample
            (259, SHORT, 1, short(1)), // no compression
            (262, SHORT, 1, short(1)), // black is zero
            (273, SHORT, 1, short(8)), // place of the pixel
            (277, SHORT, 1, short(1)), // samples of a pixel
            (278, SHORT, 1, short(1)), // rows of a strip
            (279, SHORT, 1, short(1)), // bytes of a strip
            (34735, SHORT, self.directory.len(), shorts(&self.directory)),
        ];
        if !self.doubles.is_empty() {
            let doubles = self.doubles.iter().flat_map(|v| v.to_le_bytes());
            tags.push((34736, 12, self.doubles.len(), doubles.collect()));
        }
        if !self.text.is_empty() {
            let text = [self.text.as_bytes(), &[0]].concat();
            tags.push((34737, 2, text.len(), text));
        }
        let first = 10_u32; // after the header and the pixel
        let mut end = first + 2 + 12 * tags.len() as u32 + 4;
        let mut file = [&b"II*\0"[..], &first.to_le_bytes(), &[0, 0]].concat();
        file.extend((tags.len() as u16).to_le_bytes());
        let mut values = Vec::new();
        for (tag, kind, count, mut value) in tags {
            file.extend(tag.to_le_bytes());
            file.extend(kind.to_le_bytes());
            file.extend((count as u32).to_le_bytes());
            if value.len() <= 4 {
                value.resize(4, 0);
                file.extend(value);
            } else {
                file.extend(end.to_le_bytes());
                value.resize(value.len().next_multiple_of(2), 0);
                end += value.len() as u32;
                values.extend(value);
            }
        }
        file.extend([0; 4]); // no other image
        file.extend(values);
        file
    }
}

/// The name under which a CRS is known here. `None` if it does not say where on Earth it is.
#[cfg(feature = "gdal")]
pub(crate) fn crs_name(crs: &gdal::spatial_ref::SpatialRef) -> Result<Option<String>> {
    if !crs.is_geographic() && !crs.is_projected() {
        return Ok(None);
    }
    Ok(Some(crs.authority().or_else(|_| crs.to_wkt())?))
}

/// The name of the CRS that a file with zones describes as WKT: its code if it has one, or else the
/// description. That of a shapefile is in the style of ESRI, without a code, but most of these are
/// known ones. `None` if it does not say where on Earth the zones are.
pub(crate) fn described_name(text: &str, is_from_esri: bool) -> Option<String> {
    #[cfg(feature = "gdal")]
    {
        use gdal::spatial_ref::SpatialRef;
        let _quiet = crate::gdal_errors::Quiet::new();
        let crs = match is_from_esri {
            true => SpatialRef::from_esri(text),
            false => SpatialRef::from_wkt(text),
        };
        if let Ok(crs) = crs {
            return best_match(&crs).or_else(|| crs_name(&crs).ok().flatten());
        }
    }
    #[cfg(not(feature = "gdal"))]
    let _ = is_from_esri;
    let start = text.split('[').next()?.trim();
    let is_local = ["LOCAL_CS", "ENGCRS", "ENGINEERINGCRS"].contains(&start);
    let name = crate::proj_native::canonical_crs(text).unwrap_or_else(|| text.to_owned());
    Some(name).filter(|_| !is_local)
}

/// The code of the CRS in the database of PROJ that is the same as this one, if that is clear.
#[cfg(feature = "gdal")]
fn best_match(crs: &gdal::spatial_ref::SpatialRef) -> Option<String> {
    use gdal::spatial_ref::SpatialRef;
    use std::{ptr::null_mut, slice};
    if let Some(code) = crs.authority().ok() {
        return Some(code);
    }
    let (mut count, mut confidences) = (0, null_mut());
    let mut good = Vec::new();
    unsafe {
        let matches =
            gdal_sys::OSRFindMatches(crs.to_c_hsrs(), null_mut(), &mut count, &mut confidences);
        let found = usize::try_from(count).unwrap_or(0);
        if matches.is_null() || confidences.is_null() || found == 0 {
            return None;
        }
        let all = slice::from_raw_parts(matches, found);
        for (one, confidence) in all.iter().zip(slice::from_raw_parts(confidences, found)) {
            // This is how sure the shapefile reader of GDAL wants to be, out of 100.
            if *confidence >= 90
                && let Ok(one) = SpatialRef::from_c_obj(*one)
                && let Ok(code) = one.authority()
            {
                good.push(code);
            }
        }
        gdal_sys::OSRFreeSRSArray(matches);
        gdal_sys::VSIFree(confidences.cast());
    }
    // Of several, the only one with an EPSG code.
    let mut with_codes = good.iter().filter(|code| code.starts_with("EPSG:"));
    match (&good[..], with_codes.next(), with_codes.next()) {
        ([one], _, _) if count == 1 => Some(one.clone()),
        (_, Some(one), None) => Some(one.clone()),
        _ => None,
    }
}

/// The name of a CRS that a file next to a raster has as WKT or code.
fn noted_name(text: &str) -> Option<String> {
    let start = text.split(['[', ':']).next()?;
    let is_name = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    // GDAL would take other texts for the name of a file or an address on the internet.
    if start.len() == text.len() || !start.bytes().all(is_name) || text.contains("://") {
        return None;
    }
    #[cfg(feature = "gdal")]
    {
        let _quiet = crate::gdal_errors::Quiet::new();
        let crs = gdal::spatial_ref::SpatialRef::from_definition(text).ok()?;
        crs_name(&crs).ok()?
    }
    #[cfg(not(feature = "gdal"))]
    {
        let is_local = ["LOCAL_CS", "ENGCRS", "ENGINEERINGCRS"].contains(&start);
        let name = crate::proj_native::canonical_crs(text).unwrap_or_else(|| text.to_owned());
        Some(name).filter(|_| !is_local)
    }
}

/// The CRS of a GeoTIFF with these keys, if a file next to it has `noted` another one, and the
/// caller says that it is `explicit`. Returns `None` if the CRS may still be somewhere else.
pub(crate) fn find_crs(
    noted: Option<&str>,
    keys: Option<&GeoKeys>,
    explicit: Option<&str>,
) -> Result<Option<String>> {
    let mut found = noted.and_then(noted_name);
    let keys = keys.filter(|_| found.is_none());
    found = found.or_else(|| keys.and_then(GeoKeys::code));
    if let (None, Some(keys)) = (&found, keys) {
        #[cfg(feature = "gdal")]
        let described = keys.describe()?;
        #[cfg(not(feature = "gdal"))]
        let described = crate::geotiff_wkt::describe(keys);
        found = described;
    }
    if let Some(explicit) = explicit {
        return assign_crs(found.take(), explicit).map(Some);
    }
    #[cfg(not(feature = "gdal"))]
    if found.is_none() {
        ensure!(
            !keys.is_some_and(GeoKeys::is_user_defined),
            "the raster has a CRS without an EPSG code, which needs a build of Skarve with GDAL. \
             Otherwise pass the CRS as `crs` in the source specification"
        );
        bail!(crate::source::MISSING_CRS);
    }
    Ok(found)
}

/// Give a raster a CRS. It must be the one that the raster has already, if it has one.
pub(crate) fn assign_crs(found: Option<String>, explicit: &str) -> Result<String> {
    ensure!(
        !explicit.trim().is_empty() && explicit.len() <= 4096,
        "explicit source CRS exceeds budget"
    );
    let Some(found) = found else {
        return if explicit == LOCAL_CRS {
            Ok(explicit.to_owned())
        } else {
            standard_name(explicit)
        };
    };
    if !found.eq_ignore_ascii_case(explicit)
        && (explicit == LOCAL_CRS || !is_same(&found, explicit)?)
    {
        bail!("explicit source CRS '{explicit}' conflicts with GeoTIFF CRS '{found}'");
    }
    Ok(found)
}

#[cfg(feature = "gdal")]
fn standard_name(explicit: &str) -> Result<String> {
    use anyhow::Context;

    let _quiet = crate::gdal_errors::Quiet::new();
    let crs = gdal::spatial_ref::SpatialRef::from_definition(explicit);
    let crs = crs.context("invalid explicit source CRS")?;
    crs_name(&crs)?.context("raster CRS must be an explicit geographic/projected CRS")
}

#[cfg(not(feature = "gdal"))]
fn standard_name(explicit: &str) -> Result<String> {
    Ok(explicit.to_owned())
}

/// Whether coordinates are the same in both.
#[cfg(feature = "gdal")]
pub(crate) fn is_same(found: &str, explicit: &str) -> Result<bool> {
    let explicit = standard_name(explicit)?;
    Ok(crate::projection::Projection::new(found, &explicit)?.is_none())
}

#[cfg(not(feature = "gdal"))]
pub(crate) fn is_same(found: &str, explicit: &str) -> Result<bool> {
    Ok(crate::proj_native::crs_equivalent(found, explicit) == Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(entries: &[[u16; 4]]) -> GeoKeys {
        let first = [1, 1, 0, entries.len() as u16];
        GeoKeys {
            directory: [&[first], entries].concat().as_flattened().to_vec(),
            doubles: Vec::new(),
            text: String::new(),
        }
    }

    #[test]
    fn a_code_is_read_from_the_keys() {
        let utm = keys(&[[1024, 0, 1, 1], [1025, 0, 1, 2], [3072, 0, 1, 32631]]);
        let nad83 = keys(&[[1024, 0, 1, 2], [2048, 0, 1, 4269]]);
        let find =
            |keys: &GeoKeys, explicit| find_crs(None, Some(keys), explicit).map(Option::unwrap);
        assert_eq!(find(&utm, None).unwrap(), "EPSG:32631");
        assert_eq!(find(&nad83, None).unwrap(), "EPSG:4269");
        assert_eq!(utm.is_point(), Some(true));
        assert_eq!(nad83.is_point(), Some(false));
        assert!(
            !GeoKeys {
                directory: vec![1, 1, 0, 2, 1024, 0, 1, 1],
                ..keys(&[])
            }
            .is_whole()
        );

        // The geographic code is only that of the base if the raster is projected.
        for model in [None, Some([1024, 0, 1, 1]), Some([1024, 0, 1, 32767])] {
            let entries: Vec<_> = model.into_iter().chain([[2048, 0, 1, 4326]]).collect();
            assert_eq!(keys(&entries).code(), None);
        }

        // An explicit CRS must agree with that of the file.
        assert_eq!(find(&utm, Some("epsg:32631")).unwrap(), "EPSG:32631");
        let zone_31 = "+proj=utm +zone=31 +datum=WGS84 +units=m +no_defs";
        assert_eq!(find(&utm, Some(zone_31)).unwrap(), "EPSG:32631");
        for other in ["EPSG:32632", LOCAL_CRS] {
            let error = find(&utm, Some(other)).unwrap_err().to_string();
            assert!(error.contains("conflicts with"), "{error}");
        }
    }

    #[test]
    fn a_raster_without_a_crs_can_be_given_one() {
        for keys in [None, Some(keys(&[[1024, 0, 1, 32767]]))] {
            let find = |explicit| {
                find_crs(None, keys.as_ref(), Some(explicit))
                    .unwrap()
                    .unwrap()
            };
            assert_eq!(find("EPSG:32631"), "EPSG:32631");
            assert_eq!(find(LOCAL_CRS), LOCAL_CRS);
            // With GDAL the CRS may still be in another file.
            match find_crs(None, keys.as_ref(), None) {
                Ok(found) => assert!(cfg!(feature = "gdal") && found.is_none()),
                Err(error) => assert!(error.to_string().contains("does not say its CRS")),
            }
        }
    }

    /// Any CRS that GDAL can store must be the same for the reader that does not use GDAL.
    #[cfg(feature = "gdal")]
    #[test]
    fn a_crs_without_a_code_is_understood() {
        use crate::io::open_shared_source;
        use gdal::{Dataset, DriverManager, spatial_ref::SpatialRef};
        use serde_json::json;
        use std::sync::atomic::AtomicBool;

        let folder = tempfile::tempdir().unwrap();
        for (number, definition) in [
            "EPSG:5070",
            "EPSG:4269",
            // MODIS
            "+proj=sinu +lon_0=0 +x_0=0 +y_0=0 +R=6371007.181 +units=m +no_defs",
            "+proj=laea +lat_0=12.5 +lon_0=-3.25 +datum=WGS84 +units=m +no_defs",
            "+proj=lcc +lat_1=33 +lat_2=45 +lat_0=39 +lon_0=-96 +datum=NAD83 +units=us-ft +no_defs",
            "+proj=stere +lat_0=90 +lat_ts=70 +lon_0=-45 +a=6378273 +b=6356889.449 +units=m",
            "+proj=tmerc +lat_0=0 +lon_0=9 +k=0.9996 +x_0=500000 +ellps=intl +units=m +no_defs",
            "+proj=longlat +a=6371229 +b=6371229 +no_defs",
        ]
        .iter()
        .enumerate()
        {
            let path = folder.path().join(format!("{number}.tif"));
            let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
            let mut dataset = driver.create(&path, 3, 2, 1).unwrap();
            dataset
                .set_geo_transform(&[7., 0.5, 0., 40., 0., -0.5])
                .unwrap();
            let crs = SpatialRef::from_definition(definition).unwrap();
            dataset.set_spatial_ref(&crs).unwrap();
            drop(dataset);
            let expected = crs_name(&Dataset::open(&path).unwrap().spatial_ref().unwrap());

            let open = |spec: serde_json::Value| {
                let spec = serde_json::from_value(spec).unwrap();
                open_shared_source(&spec, &AtomicBool::new(false))
            };
            let source = open(json!({"location": path})).unwrap();
            assert_eq!(Some(source.metadata().grid.crs.clone()), expected.unwrap());
            assert!(
                source.native_tile_grid().is_some(),
                "GDAL reads {definition}"
            );
            open(json!({"location": path, "crs": definition})).unwrap();
            assert!(open(json!({"location": path, "crs": "EPSG:32631"})).is_err());
        }
    }
}
