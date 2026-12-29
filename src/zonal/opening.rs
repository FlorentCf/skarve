//! Opening the rasters of one call, several at the same time.
//!
//! What the caller does not say about them is set for a raster that is read once and as a whole.
//! Otherwise the limits are for small queries, above all over HTTP.
use crate::{
    http::{is_url, path_of},
    io::{env_http_concurrency, find_files, open_shared_source},
    model::check_cancel,
    parallel,
    projection::title,
    source::{LOCAL_CRS, MISSING_CRS, SharedSource, SourceSpec},
    together::Together,
};
use anyhow::{Context, Result, anyhow};
use serde_json::{Value, json};
use std::{path::Path, sync::atomic::AtomicBool};

/// Bytes of the first request for a file. They have everything that has to be known about most.
const FIRST_BYTES: u64 = 1 << 16;
/// How many requests to send at the same time.
const REQUESTS: u64 = 16;
/// Rasters that a message names.
const NAMED_RASTERS: usize = 5;

/// A raster that was opened, or why that is not possible.
pub(crate) struct Opened {
    /// What it is called in names of columns, if its location says that.
    pub name: Option<String>,
    pub raster: Result<Box<SharedSource>>,
}

/// The rasters of a call, in the order in which they were asked for.
pub(crate) struct Opening {
    pub rasters: Vec<Opened>,
    pub weights: Option<Opened>,
    /// What the caller should know about them.
    pub warnings: Vec<String>,
}

/// Which CRS a raster has that does not say it.
#[derive(Clone, Copy, Default)]
pub(crate) struct Known<'a> {
    /// The caller knows it.
    pub raster_crs: Option<&'a str>,
    /// Otherwise it is probably that of the zones.
    pub zones_crs: Option<&'a str>,
    /// That of a raster of the call that is open already.
    pub open_crs: Option<&'a str>,
}

/// What a raster is called: its file without folder and suffix, and the variable that it is of this
/// file. For a pattern, what all names have in common, or their folder.
pub(crate) fn name_of(location: &str, variable: Option<&str>) -> Option<String> {
    let path = path_of(location);
    // GDAL knows names such as netcdf:"rain.nc":tp. A single letter is a drive of Windows.
    let is_driver = |name: &str| name.len() > 1 && !name.contains(['/', '\\', '.']);
    let parts = path.split_once(':').filter(|(name, _)| is_driver(name));
    let (file, own_variable) = match parts.map(|(_, others)| others.rsplit_once(':')) {
        // One of the images in a TIFF file.
        Some(Some((number, file))) if number.parse::<u64>().is_ok() => (file, Some(number)),
        Some(Some((file, variable))) => (file.trim_matches('"'), Some(variable)),
        _ => (&path[..], None),
    };
    let stem = |file: &Path| Some(file.file_stem()?.to_str()?.to_owned());
    let file = Path::new(file.trim_end_matches(['/', '\\']));
    let is_letter = |c: char| c.is_alphanumeric();
    let mut name = stem(file)?;
    if name.contains(['*', '?']) {
        let common = name.split(['*', '?']).next().unwrap_or_default();
        let common = common.trim_end_matches(|c| !is_letter(c)).to_owned();
        name = match common.is_empty() {
            true => stem(file.parent()?)?,
            false => common,
        };
    }
    let variable = variable
        .or(own_variable)
        .map(|name| name.rsplit('/').next());
    if let Some(variable) = variable.flatten().filter(|name| name.contains(is_letter)) {
        name = format!("{name}_{variable}");
    }
    Some(name)
}

/// Where the files of a raster are, which are several for a mosaic.
fn locations_of(spec: &Value) -> Vec<&str> {
    match &spec["locations"] {
        Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
        _ => spec["location"].as_str().into_iter().collect(),
    }
}

/// Set what a source specification does not say, and find its files.
fn complete(mut spec: Value, cancel: &AtomicBool) -> Result<SourceSpec> {
    let locations = locations_of(&spec);
    let format = spec["format"].as_str().unwrap_or("geotiff").to_owned();
    let is_skv = |location: &&str| {
        let path = path_of(location);
        let suffix = Path::new(&path[..]).extension();
        suffix.is_some_and(|suffix| suffix.eq_ignore_ascii_case("skv"))
    };
    let is_skv = format == "skv" || locations.first().is_some_and(is_skv);
    let is_remote = locations.iter().any(|location| is_url(location));
    let is_plain = locations
        .iter()
        .any(|location| location.starts_with("http://"));

    if is_remote && spec.get("http").is_none_or(Value::is_object) {
        let caller_immutable = spec
            .get("http")
            .and_then(|h| h.get("assume_immutable"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let mut http = json!({
            "max_concurrency": REQUESTS,
            "max_requests": crate::source::MAX_HTTP_REQUESTS,
            "max_download_bytes": crate::source::MAX_HTTP_DOWNLOAD_BYTES,
            "max_range_bytes": 8 << 20,
            "cache_bytes": 16 << 20,
            "redirects": 5,
            // Nobody uses the raster after this call, so it has to stay the same only for so long
            // unless assume_immutable=true requires strong ETag + If-Match on every GET.
            "require_strong_etag": caller_immutable,
            "fused_open": true,
            // Whoever writes such an address wants a connection that is not encrypted.
            "allow_http": is_plain,
        });
        if let Some(Value::Object(own)) = spec.get("http") {
            for (name, value) in own {
                http[name] = value.clone();
            }
        }
        let limits = ["max_range_bytes", "cache_bytes"];
        let has_room = (limits.iter()).all(|name| http[name].as_u64().unwrap_or(0) > FIRST_BYTES);
        let has_tiffs = ["geotiff", "mosaic", "stack"].contains(&&format[..]);
        let has_header_cache =
            http.get("header_cache_base64").is_some() || http.get("header_cache_path").is_some();
        if has_tiffs
            && has_room
            && !has_header_cache
            && http.get("metadata_prefetch_bytes").is_none()
        {
            http["metadata_prefetch_bytes"] = json!(FIRST_BYTES);
        }
        spec["http"] = http;
    }
    if !is_skv && spec.get("allow_rotated").is_none() && spec.is_object() {
        spec["allow_rotated"] = json!(true);
    }
    find_files(
        serde_json::from_value(spec).context("invalid raster")?,
        cancel,
    )
}

/// Open a raster. The second result tells whether it does not say its CRS.
fn open_one(
    spec: &Result<SourceSpec>,
    crs: Option<&str>,
    together: Option<&Together>,
    cancel: &AtomicBool,
) -> (Result<Box<SharedSource>>, bool) {
    let mut spec = match spec {
        Ok(spec) => spec.clone(),
        Err(error) => return (Err(anyhow!("{error:#}")), false),
    };
    let has_crs = spec.crs.is_some();
    spec.crs = spec.crs.or(crs.map(str::to_owned));
    let mut raster = open_shared_source(&spec, cancel);
    if let (Ok(raster), Some(together)) = (&mut raster, together) {
        raster.join(together);
    }
    let lacks_crs = |error: &anyhow::Error| format!("{error:#}").contains(MISSING_CRS);
    let lacks_crs = !has_crs && raster.as_ref().is_err_and(lacks_crs);
    (raster, lacks_crs)
}

/// Open rasters from their specifications, which can be just locations. They share what they need
/// to be read together.
pub(crate) fn open(
    rasters: Vec<Value>,
    weights: Option<Value>,
    known: Known<'_>,
    cancel: &AtomicBool,
) -> Result<Opening> {
    let count = rasters.len();
    let specs = rasters.into_iter().chain(weights).map(|spec| match spec {
        Value::String(location) => json!({ "location": location }),
        spec => spec,
    });
    let (specs, names): (Vec<Result<SourceSpec>>, Vec<Option<String>>) = specs
        .map(|spec| {
            let name = match locations_of(&spec)[..] {
                [location] => name_of(location, spec["variable"].as_str()),
                _ => None,
            };
            (complete(spec, cancel), name)
        })
        .unzip();
    let files_of = |spec: &SourceSpec| -> Vec<String> {
        let one = std::slice::from_ref(&spec.location);
        spec.locations.as_deref().unwrap_or(one).to_vec()
    };
    let good = || specs.iter().filter_map(|spec| spec.as_ref().ok());
    let is_remote = |spec: &&SourceSpec| files_of(spec).iter().any(|file| is_url(file));
    let requests = good().filter(is_remote);
    let requests = requests.map(|spec| spec.http.max_concurrency.max(env_http_concurrency()));
    let requests = requests.max().unwrap_or(0);
    let files: usize = good().map(|spec| files_of(spec).len()).sum();
    let together = (specs.len() > 1).then(|| Together::new(files, requests));
    let threads = match requests {
        0 => parallel::effective_threads(None),
        // They mostly wait.
        requests => requests,
    };
    let open_some = |some: &[usize], crs: Option<&str>| {
        // The files of a mosaic are themselves opened at the same time.
        let is_one = |i: &&usize| (specs[**i].as_ref()).is_ok_and(|spec| spec.locations.is_none());
        let (single, several): (Vec<usize>, Vec<usize>) = some.iter().partition(is_one);
        let open = |i: usize| Ok((i, open_one(&specs[i], crs, together.as_ref(), cancel)));
        let mut opened = parallel::map_indexed(threads, single.len(), cancel, |i| open(single[i]))?;
        for i in several {
            check_cancel(cancel)?;
            opened.push(open(i)?);
        }
        opened.sort_unstable_by_key(|(i, _)| *i);
        anyhow::Ok(opened)
    };

    let all: Vec<usize> = (0..specs.len()).collect();
    let mut opened: Vec<Opened> = Vec::with_capacity(all.len());
    let mut lacking = Vec::new();
    for (i, (raster, lacks_crs)) in open_some(&all, None)? {
        let name = names[i].clone();
        opened.push(Opened { name, raster });
        if lacks_crs {
            lacking.push(i);
        }
    }
    let mut warnings = Vec::new();
    // The weights are last, because their CRS is that of the rasters.
    let (values, weights): (Vec<usize>, Vec<usize>) = lacking.iter().partition(|&&i| i < count);
    for (some, are_weights) in [(values, false), (weights, true)] {
        if some.is_empty() {
            continue;
        }
        let of_rasters = || {
            let mut rasters = opened[..count].iter();
            let first = rasters.find_map(|opened| opened.raster.as_ref().ok());
            let first = first.map(|raster| raster.metadata().grid.crs.clone());
            first.or(known.open_crs.map(str::to_owned))
        };
        let (crs, guess) = match (known.raster_crs, known.zones_crs) {
            (Some(crs), _) => (crs.to_owned(), ""),
            _ if are_weights => match of_rasters() {
                Some(crs) => (crs, "raster"),
                // The caller can ask again when a raster is open.
                None => continue,
            },
            (None, Some(crs)) => (crs.to_owned(), "zones"),
            (None, None) => (LOCAL_CRS.to_owned(), ""),
        };
        for (i, (raster, _)) in open_some(&some, Some(&crs))? {
            opened[i].raster = raster;
        }
        let some: Vec<&Opened> = some.iter().map(|&i| &opened[i]).collect();
        let is_open = some.iter().any(|opened| opened.raster.is_ok());
        if !guess.is_empty() && crs != LOCAL_CRS && is_open {
            let is_only_one = count == 1 && known.open_crs.is_none();
            let which = match are_weights {
                true => "the weights raster does not say its CRS".to_owned(),
                false if is_only_one => "the raster does not say its CRS".to_owned(),
                false => format!("some rasters do not say their CRS: {}", names_of(&some)),
            };
            let crs = title(&crs);
            warnings.push(format!(
                "{which}. It is taken to be that of the {guess}, {crs}"
            ));
        }
    }
    let weights = (opened.len() > count).then(|| opened.pop()).flatten();
    Ok(Opening {
        rasters: opened,
        weights,
        warnings,
    })
}

/// The names of some rasters, for a message.
fn names_of(some: &[&Opened]) -> String {
    let name = |opened: &&Opened| {
        opened
            .name
            .clone()
            .unwrap_or_else(|| "one without a name".into())
    };
    let shown: Vec<String> = some.iter().take(NAMED_RASTERS).map(name).collect();
    let shown = shown.join(", ");
    match some.len().saturating_sub(NAMED_RASTERS) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_locations() {
        for (location, name) in [
            ("a/b.c/dem.tif", "dem"),
            ("rain.2020-01.zarr/", "rain.2020-01"),
            ("https://host/x/B04.tif?key=a/b.c", "B04"),
            ("https://host/store.zarr/temperature/", "temperature"),
            ("a/tile_*.tif", "tile"),
            ("dem/N??E???.tif", "N"),
            ("a/b.c/*.tif", "b"),
            ("netcdf:rain.nc:tp", "rain_tp"),
            ("HDF5:\"a/b.h5\"://group/snow", "b_snow"),
            ("GTIFF_DIR:2:a/b.tif", "b_2"),
        ] {
            assert_eq!(name_of(location, None).as_deref(), Some(name), "{location}");
        }
        assert_eq!(name_of("rain.nc", Some("tp")).unwrap(), "rain_tp");
        assert_eq!(name_of("https://host/", None), None);
        assert_eq!(name_of("*.tif", None), None);
    }

    #[test]
    fn what_a_caller_says_is_kept() {
        let complete = |spec| complete(spec, &AtomicBool::new(false));
        let spec = complete(json!({"location": "a.tif"})).unwrap();
        assert!(spec.allow_rotated);
        assert_eq!(spec.http.max_concurrency, 1);
        for location in ["a.SKV", "https://host/a.skv?b=c.tif"] {
            assert!(
                !complete(json!({ "location": location }))
                    .unwrap()
                    .allow_rotated
            );
        }
        let mosaic = json!({"locations": ["a.tif", "http://host/b.tif"]});
        let mosaic = complete(mosaic).unwrap();
        assert_eq!(mosaic.format, crate::source::SourceFormat::Mosaic);
        assert!(mosaic.http.allow_http && mosaic.http.fused_open);
        assert_eq!(mosaic.http.metadata_prefetch_bytes, 1 << 16);

        let http = json!({"max_concurrency": 3, "cache_bytes": 4096, "timeout_seconds": 7});
        let spec = json!({"location": "https://a/b.tif", "allow_rotated": false, "http": http});
        let spec = complete(spec).unwrap();
        assert!(!spec.allow_rotated && !spec.http.allow_http);
        let http = spec.http;
        assert_eq!((http.max_concurrency, http.cache_bytes), (3, 4096));
        assert_eq!((http.timeout_seconds, http.redirects), (7, 5));
        assert_eq!(http.metadata_prefetch_bytes, 0);

        for wrong in [
            json!({"location": "a", "color": 1}),
            json!(3),
            json!({"http": 1}),
        ] {
            let error = complete(wrong).err().unwrap();
            assert!(format!("{error:#}").starts_with("invalid raster: "));
        }
        let error = complete(json!({"location": "none/*.tif"})).err().unwrap();
        assert_eq!(error.to_string(), "no file matches none/*.tif");
    }

    #[test]
    fn a_failure_does_not_stop_the_others() {
        let cancel = AtomicBool::new(false);
        let specs = vec![
            json!("nowhere/a.tif"),
            json!({"location": "nowhere/b.tif"}),
            json!([]),
        ];
        let opening = open(specs, Some(json!("w.tif")), Known::default(), &cancel).unwrap();
        let names: Vec<_> = opening
            .rasters
            .iter()
            .map(|opened| opened.name.as_deref())
            .collect();
        assert_eq!(names, [Some("a"), Some("b"), None]);
        assert!(opening.rasters.iter().all(|opened| opened.raster.is_err()));
        let weights = opening.weights.unwrap();
        assert!(weights.raster.is_err() && weights.name.unwrap() == "w");
        assert_eq!(opening.warnings, [""; 0]);
    }
}
