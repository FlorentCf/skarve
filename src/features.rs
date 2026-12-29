//! Zones in files: their outlines, their properties, and which CRS the files name.
mod dbf;
mod encodings;
mod flatgeobuf;
mod geojson;
mod geopackage;
mod growth;
mod input;
#[cfg(feature = "gdal")]
mod ogr;
mod parquet;
pub(crate) mod request;
mod rings;
mod shapefile;
mod sqlite;
#[cfg(test)]
pub(crate) mod tests;
mod wkb;
mod zip;

use crate::{
    http::{Server, Task, Whole, is_url, path_of},
    io::{RemoteLimits, RemoteMetrics},
    model::check_cancel,
    parallel,
    shape::Shape,
    source::HttpOptions,
    zonal::{Zones, request::Refused},
};
use anyhow::{Context, Error, Result, bail, ensure};
use flate2::read::MultiGzDecoder;
use growth::Growth;
use input::{Input, Place};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{
    collections::{HashMap, HashSet},
    fmt,
    io::{self, Read, Write},
    path::Path,
    sync::{Mutex, atomic::AtomicBool},
};

/// What the coordinates in GeoJSON are, unless a file says something else.
pub(crate) const LONGITUDE_LATITUDE: &str = "EPSG:4326";
/// Zones that are read in one piece of work.
const PIECE: usize = 256;
/// Bytes of a file that is read as a whole.
const MAX_FILE_BYTES: u64 = 8 << 30;
/// How many of them to read before looking whether to stop.
const READ_AT_ONCE: u64 = 1 << 26;
/// How the names of Parquet files end.
const PARQUET: [&str; 3] = ["parquet", "geoparquet", "pq"];

/// Which properties of the zones to put next to their statistics.
#[derive(Clone, Debug, Default)]
pub enum Include {
    #[default]
    Nothing,
    Everything,
    /// Those with these names.
    These(Vec<String>),
}

impl Include {
    /// The names of the properties, given the function that finds all.
    fn names(&self, all: impl FnOnce() -> Result<Vec<String>>) -> Result<Vec<String>> {
        let names = match self {
            Self::Nothing => Vec::new(),
            Self::Everything => all()?,
            Self::These(names) => names.clone(),
        };
        let mut known = HashSet::new();
        let is_new = |name: &String| known.insert(name.clone());
        Ok(names.into_iter().filter(is_new).collect())
    }
}

/// `None` for `null`.
pub(crate) fn unless_null(text: &RawValue) -> Option<&RawValue> {
    (text.get() != "null").then_some(text)
}

/// The zones of a file.
#[derive(Debug, Default)]
pub(crate) struct Features {
    pub outlines: Outlines,
    /// CRS of the outlines, if the file names it.
    pub crs: Option<String>,
    /// CRS that is meant if the file names none.
    pub implied_crs: Option<&'static str>,
    pub columns: Vec<(String, JsonColumn)>,
    /// The names of columns with dates or times, which look like any text in JSON.
    pub times: Vec<(String, Time)>,
    /// What the caller should know.
    pub warnings: Vec<String>,
}

/// What a column has, if these are not numbers or texts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Time {
    /// Such as `2024-02-03`.
    Date,
    /// Such as `2024-02-03T04:05:06.789Z`.
    DateTime,
}

impl Features {
    /// Put together what several threads have read. Every part has these columns.
    fn from_parts(names: Vec<String>, parts: Vec<Part>) -> Self {
        let mut columns: Vec<Vec<Piece>> = names.iter().map(|_| Vec::new()).collect();
        let mut outlines = Vec::with_capacity(parts.len());
        for part in parts {
            outlines.push(part.outlines);
            for (column, piece) in columns.iter_mut().zip(part.columns) {
                column.push(piece);
            }
        }
        let columns = columns
            .into_iter()
            .map(|pieces| JsonColumn(Items::new(pieces)));
        Self {
            outlines: Outlines(Items::new(outlines)),
            columns: names.into_iter().zip(columns).collect(),
            ..Self::default()
        }
    }
}

/// Some zones that follow each other.
struct Part {
    outlines: Piece,
    /// The properties as JSON.
    columns: Vec<Piece>,
    /// Bytes that were counted.
    counted: u64,
}

impl Part {
    fn new(columns: usize) -> Self {
        Self {
            outlines: Piece::default(),
            columns: (0..columns).map(|_| Piece::default()).collect(),
            counted: 0,
        }
    }

    /// Count what has become more, as soon as it is worth it. This has to happen after each zone.
    fn count(&mut self, growth: &Growth) -> Result<()> {
        let bytes = self.tracked_bytes();
        // All threads change the same number, for which they would have to wait very often.
        if bytes.saturating_sub(self.counted) >= 1 << 16 {
            growth.add(bytes - self.counted)?;
            self.counted = bytes;
        }
        Ok(())
    }

    /// Count any remaining tracked bytes when a part is complete.
    fn flush(&mut self, growth: &Growth) -> Result<()> {
        let bytes = self.tracked_bytes();
        if bytes > self.counted {
            growth.add(bytes - self.counted)?;
            self.counted = bytes;
        }
        Ok(())
    }

    fn tracked_bytes(&self) -> u64 {
        let pieces = self.columns.iter().chain([&self.outlines]);
        let bytes = |piece: &Piece| piece.bytes.len() + size_of_val(&piece.ends[..]);
        let bytes = pieces.map(|piece| size_of::<Piece>() + bytes(piece));
        bytes.sum::<usize>() as u64
    }
}

/// Some bytes for each zone. If there are none, something is missing.
#[derive(Debug, Default)]
struct Items {
    pieces: Vec<Piece>,
    /// Number of the first item of each piece.
    firsts: Vec<usize>,
}

#[derive(Debug, Default)]
struct Piece {
    bytes: Vec<u8>,
    /// Where each item ends.
    ends: Vec<usize>,
}

impl Piece {
    /// Add an item, given a function that writes it. It is missing if that writes nothing.
    fn push(&mut self, write: impl FnOnce(&mut Vec<u8>) -> Result<()>) -> Result<()> {
        write(&mut self.bytes)?;
        self.ends.push(self.bytes.len());
        Ok(())
    }

    /// An item, if there are so many.
    #[inline]
    fn get(&self, index: usize) -> Option<&[u8]> {
        let end = *self.ends.get(index)?;
        let start = index.checked_sub(1).map_or(0, |before| self.ends[before]);
        Some(&self.bytes[start..end])
    }

    fn iter(&self) -> impl Iterator<Item = &[u8]> {
        let mut start = 0;
        self.ends.iter().map(move |end| {
            let item = &self.bytes[start..*end];
            start = *end;
            item
        })
    }
}

impl Items {
    fn new(mut pieces: Vec<Piece>) -> Self {
        pieces.retain(|piece| !piece.ends.is_empty());
        let mut count = 0;
        let mut first = |piece: &Piece| {
            count += piece.ends.len();
            count - piece.ends.len()
        };
        Self {
            firsts: pieces.iter().map(&mut first).collect(),
            pieces,
        }
    }

    fn len(&self) -> usize {
        let last = self.pieces.last().zip(self.firsts.last());
        last.map_or(0, |(piece, first)| first + piece.ends.len())
    }

    fn get(&self, index: usize) -> &[u8] {
        let piece = self.firsts.partition_point(|first| *first <= index) - 1;
        let item = self.pieces[piece].get(index - self.firsts[piece]);
        item.expect("there are so many items")
    }

    /// The bytes of all items, and where the first begins and each of them ends.
    fn joined(mut self) -> (Vec<u8>, Vec<i64>) {
        let mut ends = Vec::with_capacity(self.len() + 1);
        ends.push(0);
        let mut before = 0;
        for piece in &self.pieces {
            ends.extend(piece.ends.iter().map(|end| (before + end) as i64));
            before += piece.bytes.len();
        }
        if self.pieces.len() == 1 {
            return (self.pieces.remove(0).bytes, ends);
        }
        let mut bytes = Vec::with_capacity(before);
        for piece in self.pieces {
            bytes.extend(piece.bytes);
        }
        (bytes, ends)
    }
}

/// A property of all zones, as JSON.
#[derive(Debug, Default)]
pub struct JsonColumn(Items);

impl JsonColumn {
    /// Number of zones.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there are no zones.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The value of a zone as JSON, or `None` if it is missing. Panics if there is no such zone.
    pub fn get(&self, zone: usize) -> Option<&str> {
        as_text(self.0.get(zone))
    }

    /// The values of all zones.
    pub fn iter(&self) -> impl Iterator<Item = Option<&str>> {
        self.0.pieces.iter().flat_map(Piece::iter).map(as_text)
    }

    /// Estimated byte size when serialized as a JSON array of values.
    pub(super) fn byte_hint(&self) -> usize {
        self.0
            .pieces
            .iter()
            .map(|p| p.bytes.len() + p.ends.len() * 5)
            .sum()
    }

    /// Append all values directly as comma-separated JSON literals (`null` for missing).
    pub(super) fn write_json_array(&self, out: &mut Vec<u8>) {
        let mut first = true;
        for piece in &self.0.pieces {
            let mut start = 0;
            for &end in &piece.ends {
                if !first {
                    out.push(b',');
                }
                first = false;
                if end > start {
                    out.extend_from_slice(&piece.bytes[start..end]);
                } else {
                    out.extend_from_slice(b"null");
                }
                start = end;
            }
        }
    }

    /// Like [`Self::write_json_array`], replacing signed/unsigned 64-bit integers outside
    /// `±(2^53 - 1)` (top-level or nested) with `null` and returning `(wide_integers, wide_nested)`
    /// sidecar lists so JS callers can hydrate exact `BigInt`s.
    pub(super) fn write_json_array_exact(
        &self,
        out: &mut Vec<u8>,
    ) -> Result<(Vec<serde_json::Value>, Vec<serde_json::Value>)> {
        use crate::zonal::plan::{MAX_SAFE_JS_INT, extract_wide_nested};
        let mut wide_integers = Vec::new();
        let mut wide_nested = Vec::new();
        let mut row = 0usize;
        for piece in &self.0.pieces {
            let mut start = 0;
            for &end in &piece.ends {
                if row > 0 {
                    out.push(b',');
                }
                let raw = &piece.bytes[start..end];
                if raw.is_empty() {
                    out.extend_from_slice(b"null");
                } else if raw[0] == b'-' || raw[0].is_ascii_digit() {
                    let digits = raw.strip_prefix(b"-").unwrap_or(raw);
                    let wide = (digits.len() >= 16 && digits.iter().all(u8::is_ascii_digit))
                        .then(|| {
                            std::str::from_utf8(raw).ok().and_then(|s| {
                                if let Ok(i) = s.parse::<i64>() {
                                    (!(-MAX_SAFE_JS_INT..=MAX_SAFE_JS_INT).contains(&i))
                                        .then_some(s)
                                } else if let Ok(u) = s.parse::<u64>() {
                                    (u > MAX_SAFE_JS_INT as u64).then_some(s)
                                } else {
                                    None
                                }
                            })
                        })
                        .flatten();
                    if let Some(s) = wide {
                        wide_integers.push(serde_json::json!([row, s]));
                        out.extend_from_slice(b"null");
                    } else {
                        out.extend_from_slice(raw);
                    }
                } else if (raw[0] == b'[' || raw[0] == b'{') && has_long_digit_run(raw, 16) {
                    if let Ok(mut val) = serde_json::from_slice::<serde_json::Value>(raw) {
                        let before = wide_nested.len();
                        let mut path = vec![serde_json::Value::from(row)];
                        extract_wide_nested(&mut val, &mut path, &mut wide_nested);
                        if wide_nested.len() > before {
                            serde_json::to_writer(&mut *out, &val)?;
                        } else {
                            out.extend_from_slice(raw);
                        }
                    } else {
                        out.extend_from_slice(raw);
                    }
                } else {
                    out.extend_from_slice(raw);
                }
                start = end;
                row += 1;
            }
        }
        Ok((wide_integers, wide_nested))
    }
}

fn has_long_digit_run(bytes: &[u8], min_len: usize) -> bool {
    let mut run = 0usize;
    for &b in bytes {
        if b.is_ascii_digit() {
            run += 1;
            if run >= min_len {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

/// `None` if there is nothing in it.
fn as_text(bytes: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(bytes).expect("JSON is text");
    (!text.is_empty()).then_some(text)
}

/// Write a value as JSON.
fn write_json(value: impl Serialize, out: &mut Vec<u8>) -> Result<()> {
    Ok(serde_json::to_writer(out, &value)?)
}

/// Write a value that should be JSON already. It becomes a text if it is not.
fn copy_json(value: &str, out: &mut Vec<u8>) -> Result<()> {
    let Ok(value) = serde_json::from_str::<&RawValue>(value) else {
        return write_json(value, out);
    };
    out.extend(unless_null(value).map_or("", RawValue::get).as_bytes());
    Ok(())
}

/// Write bytes as a text with two characters for each of them.
fn write_hex(bytes: &[u8], out: &mut Vec<u8>) -> Result<()> {
    out.push(b'"');
    for byte in bytes {
        write!(out, "{byte:02X}")?;
    }
    out.push(b'"');
    Ok(())
}

/// Outlines of zones as WKB or GeoJSON. One with a fault stays as it is in the file, so that
/// whoever measures it can say what is wrong.
#[derive(Debug, Default)]
pub(crate) struct Outlines(Items);

impl Outlines {
    /// Take GeoJSON geometries, and give them the form that is measured fastest.
    pub fn from_texts(
        texts: &[Option<&RawValue>],
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let read = |i: usize| {
            let mut piece = Piece::default();
            let mut shape = Shape::default();
            for text in &texts[i * PIECE..texts.len().min((i + 1) * PIECE)] {
                piece.push(|out| match text {
                    Some(text) => Form::Short.convert(text, &mut shape, out, cancel),
                    None => Ok(()),
                })?;
            }
            Ok(piece)
        };
        let count = texts.len().div_ceil(PIECE);
        let pieces = parallel::map_indexed(threads, count, cancel, read)?;
        Ok(Self(Items::new(pieces)))
    }

    /// An outline as GeoJSON, if they are kept as that and it is not missing.
    pub fn text(&self, index: usize) -> Option<&str> {
        let text = std::str::from_utf8(self.0.get(index)).ok()?;
        text.starts_with('{').then_some(text)
    }

    /// The bytes of all outlines, and where the first begins and each of them ends.
    pub fn joined(self) -> (Vec<u8>, Vec<i64>) {
        self.0.joined()
    }
}

impl Zones for Outlines {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn read(&self, index: usize, shape: &mut Shape, cancel: &AtomicBool) -> Result<bool> {
        shape.clear();
        let bytes = self.0.get(index);
        if bytes.is_empty() {
            return Ok(false);
        }
        shape.read_bytes(bytes, cancel)?;
        Ok(true)
    }
}

/// What to read from a file.
#[derive(Clone, Copy)]
pub(crate) struct Wanted<'a> {
    pub path: &'a str,
    /// Layer of the file, for the formats that have several.
    pub layer: Option<&'a str>,
    pub include: &'a Include,
    /// Whether to read the values of these properties, or only which ones there are. Readers of
    /// some formats read them anyway.
    pub values: bool,
    pub form: Form,
}

/// What becomes of the outlines.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Form {
    /// WKB, which may lack what does not change the area, such as heights. It is measured fastest.
    #[default]
    Short,
    /// WKB with everything that the file has.
    Wkb,
    /// GeoJSON with everything that the file has.
    GeoJson,
}

impl Form {
    /// Write an outline in this form, given a function that writes WKB and is told whether to write
    /// the heights, too.
    fn write(
        self,
        out: &mut Vec<u8>,
        write: impl FnOnce(bool, &mut Vec<u8>) -> Result<()>,
    ) -> Result<()> {
        if self != Self::GeoJson {
            return write(self == Self::Wkb, out);
        }
        let mut bytes = Vec::new();
        write(true, &mut bytes)?;
        match bytes.is_empty() {
            true => Ok(()),
            false => wkb::to_geojson(&bytes, out),
        }
    }

    /// Write a GeoJSON geometry in this form. One with a fault stays as it is. The `shape` is only
    /// here so that its memory can be used again.
    fn convert(
        self,
        text: &RawValue,
        shape: &mut Shape,
        out: &mut Vec<u8>,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let start = out.len();
        let is_done = match self {
            Self::Short => shape
                .read_text(text, cancel)
                .map(|()| shape.write_wkb(out))
                .is_ok(),
            Self::Wkb => wkb::from_geojson(text, out).is_ok(),
            Self::GeoJson => false,
        };
        check_cancel(cancel)?;
        if !is_done {
            out.truncate(start);
            out.extend(text.get().as_bytes());
        }
        Ok(())
    }
}

/// Read a file with zones, which can also be on a server. The path `-` stands for GeoJSON from the
/// standard input.
pub(crate) fn read(wanted: &Wanted<'_>, threads: usize, cancel: &AtomicBool) -> Result<Features> {
    let path = path_of(wanted.path);
    let file = Path::new(&path[..]);
    // Of an address, only this is no secret.
    let name = file.file_name().and_then(|name| name.to_str());
    let shown = match name.filter(|_| is_url(wanted.path)) {
        Some(name) => name,
        None if is_url(wanted.path) => "a server",
        None => &path,
    };
    let suffix = file.extension().and_then(|suffix| suffix.to_str());
    let suffix = suffix.unwrap_or_default().to_ascii_lowercase();
    read_as(&suffix, wanted, threads, cancel)
        .with_context(|| format!("cannot read zones from {shown}"))
}

/// Read a file in the format that belongs to a suffix.
fn read_as(
    suffix: &str,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    if wanted.path == "-" {
        let bytes = read_whole(io::stdin().lock(), MAX_FILE_BYTES, cancel)?;
        check_size(bytes.len() as u64)?;
        return read_input("geojson", Input::Bytes(bytes), wanted, threads, cancel);
    }
    let path = path_of(wanted.path);
    let found = if !is_url(wanted.path) && path.starts_with("/vsi") {
        Err(unsupported("only GDAL can read paths that begin with /vsi"))
    } else {
        let place = match is_url(wanted.path) {
            true => Place::Server(wanted.path),
            false => Place::Folder(path.into_owned().into()),
        };
        read_place(suffix, &place, wanted, threads, cancel)
    };
    #[cfg(feature = "gdal")]
    if (found.as_ref()).is_err_and(|error| error.is::<Unsupported>()) && ogr::knows(suffix) {
        return ogr::read(suffix, wanted, cancel);
    }
    found
}

fn read_place(
    suffix: &str,
    place: &Place<'_>,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    match suffix {
        "geojson" | "json" | "geojsonl" | "geojsons" | "ndjson" | "jsonl" | "wkb" | "fgb"
        | "zip" | "shz" | "gz" => {
            let inner = place.stem();
            let inner = Path::new(&inner).extension().unwrap_or_default();
            let input = place.open(cancel)?;
            let suffix = match suffix {
                "gz" => &inner.to_string_lossy().to_ascii_lowercase(),
                _ => return read_input(suffix, input, wanted, threads, cancel),
            };
            let packed = input.into_bytes(cancel)?;
            let growth = Growth::of(packed.len() as u64);
            let bytes = read_whole(MultiGzDecoder::new(&packed[..]), growth.most(), cancel)?;
            growth.add(bytes.len() as u64)?;
            read_input(suffix, Input::Bytes(bytes), wanted, threads, cancel)
        }
        "shp" => shapefile::read(place, wanted, threads, cancel),
        "gpkg" => geopackage::read(place, wanted, threads, cancel),
        name if PARQUET.contains(&name) => parquet::read(place, wanted, threads, cancel),
        other => bail!(unknown(other)),
    }
}

/// Read a file that has everything in it.
fn read_input(
    suffix: &str,
    input: Input,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    match suffix {
        "fgb" => return flatgeobuf::read(&input, wanted, threads, cancel),
        "zip" | "shz" => return zip::read(input, wanted, threads, cancel),
        "wkb" => {
            check_layer(wanted.layer, &[])?;
            let names = wanted.include.names(|| Ok(Vec::new()))?;
            check_columns(&names, |_| false, Vec::new)?;
            let bytes = input.into_bytes(cancel)?;
            ensure!(!bytes.is_empty(), "there is nothing in it");
            let mut part = Part::new(0);
            let copy = |_, out: &mut Vec<u8>| Ok(out.extend(&bytes));
            part.outlines.push(|out| wanted.form.write(out, copy))?;
            return Ok(Features::from_parts(Vec::new(), vec![part]));
        }
        "geojson" | "json" | "geojsonl" | "geojsons" | "ndjson" | "jsonl" => {}
        other => bail!(unknown(other)),
    }
    ensure!(
        wanted.layer.is_none(),
        refusal("GeoJSON has no layers, so `layer` cannot choose one")
    );
    let text = String::from_utf8(input.into_bytes(cancel)?);
    let text = text.ok().context("it is not text in UTF-8")?;
    geojson::read(&text, wanted, threads, cancel)
}

fn unknown(suffix: &str) -> Error {
    let example = if suffix.is_empty() { "tab" } else { suffix };
    unsupported(format!(
        "without GDAL, only GeoJSON (.geojson, .json, .geojsonl), GeoPackage (.gpkg), GeoParquet \
         (.parquet), shapefiles (.shp), FlatGeobuf (.fgb) and WKB (.wkb) can be read, also in a \
         ZIP file. Others can be converted, for example with `ogr2ogr zones.gpkg zones.{example}`"
    ))
}

fn check_size(bytes: u64) -> Result<()> {
    ensure!(
        bytes <= MAX_FILE_BYTES,
        "it is larger than {} GiB; split it",
        MAX_FILE_BYTES >> 30
    );
    Ok(())
}

/// Read everything there is. If that is more than `most` bytes, only some more than those.
fn read_whole(mut input: impl Read, most: u64, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while bytes.len() as u64 <= most {
        check_cancel(cancel)?;
        let mut part = (&mut input).take(READ_AT_ONCE);
        if part.read_to_end(&mut bytes)? == 0 {
            break;
        }
    }
    Ok(bytes)
}

/// Get a whole file from a server.
fn download(address: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
    match ask(address, cancel)? {
        Whole::File(bytes, _) => Ok(bytes),
        Whole::Missing => bail!("the server has no such file"),
        Whole::Hidden(why) => Err(why),
    }
}

/// The same, or `None` if the server does not have the file. Some do not allow to read files that
/// do not exist.
fn unless_missing(address: &str, cancel: &AtomicBool) -> Result<Option<Vec<u8>>> {
    Ok(match ask(address, cancel)? {
        Whole::File(bytes, _) => Some(bytes),
        Whole::Missing | Whole::Hidden(_) => None,
    })
}

/// The server for an address.
fn server_of(address: &str) -> Result<Server> {
    let options = HttpOptions {
        // Whoever writes such an address wants a connection that is not encrypted.
        allow_http: address.starts_with("http://"),
        redirects: 5,
        // Also if some of it has to be sent again.
        max_download_bytes: 2 * MAX_FILE_BYTES,
        max_requests: 1 << 20,
        require_strong_etag: false,
        ..HttpOptions::default()
    };
    Server::new(RemoteLimits::from(&options), Some(&options))
}

fn ask(address: &str, cancel: &AtomicBool) -> Result<Whole> {
    let server = server_of(address)?;
    let mut metrics = RemoteMetrics::default();
    let task = Task {
        account: &Mutex::new(&mut metrics),
        stops: &[cancel],
    };
    let most = usize::try_from(MAX_FILE_BYTES).unwrap_or(usize::MAX);
    server.whole(&server.address(address)?, most, &task)
}

/// The error of a call that asks for something that the file does not have.
fn refusal(why: impl Into<String>) -> Error {
    Refused(Error::msg(why.into())).into()
}

/// Why a file cannot be read here, although other programs such as GDAL may be able to.
#[derive(Debug)]
pub(crate) struct Unsupported(String);

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

fn unsupported(why: impl Into<String>) -> Error {
    Unsupported(why.into()).into()
}

/// The number of a layer, whose name can also be in other small or capital letters.
fn find_layer(name: &str, layers: &[String]) -> Option<usize> {
    let exactly = layers.iter().position(|layer| layer == name);
    exactly.or_else(|| {
        layers
            .iter()
            .position(|layer| layer.eq_ignore_ascii_case(name))
    })
}

/// Fails if a layer was asked for that a file does not have.
fn check_layer(wanted: Option<&str>, layers: &[String]) -> Result<usize> {
    let Some(name) = wanted else {
        return Ok(0);
    };
    find_layer(name, layers).ok_or_else(|| {
        refusal(match layers {
            [] => "files of this format have no layers, so `layer` cannot choose one".into(),
            _ => format!("there is no layer {name}; there are {}", layers.join(", ")),
        })
    })
}

/// A warning for whoever did not choose one of several layers.
fn other_layers(layers: &[String]) -> String {
    format!(
        "the zones are those of the first layer, {}. `layer` can choose another one: {}",
        layers[0],
        layers[1..].join(", ")
    )
}

/// The place of each column. If several have the same name, that of the first.
fn places_of<'a>(names: impl Iterator<Item = &'a str>) -> HashMap<&'a str, usize> {
    let mut places = HashMap::new();
    names.enumerate().for_each(|(at, name)| {
        places.entry(name).or_insert(at);
    });
    places
}

/// Fails if no zone has a property that was asked for.
fn check_columns(
    wanted: &[String],
    has: impl Fn(&str) -> bool,
    known: impl FnOnce() -> Vec<String>,
) -> Result<()> {
    if let Some(missing) = wanted.iter().find(|name| !has(name)) {
        let others = match &known()[..] {
            [] => ", and no others".into(),
            known => format!("; there are {}", known.join(", ")),
        };
        bail!(refusal(format!(
            "the zones have no column {missing}{others}"
        )));
    }
    Ok(())
}
