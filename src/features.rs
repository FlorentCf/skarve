//! Zones in files: their outlines, their properties, and which CRS the files name.
mod geojson;
#[cfg(feature = "gdal")]
mod ogr;
pub(crate) mod request;
#[cfg(test)]
mod tests;
mod wkb;

use crate::{
    http::{Server, Task, Whole},
    io::{RemoteLimits, RemoteMetrics},
    model::check_cancel,
    parallel,
    shape::Shape,
    source::HttpOptions,
    zonal::{
        Zones,
        opening::{is_url, path_of},
        request::Refused,
    },
};
use anyhow::{Context, Error, Result, bail, ensure};
use serde_json::value::RawValue;
use std::{
    collections::HashSet,
    fs::File,
    io::{self, Read},
    path::Path,
    sync::{Mutex, atomic::AtomicBool},
};

/// What the coordinates in GeoJSON are, unless a file says something else.
pub(crate) const LONGITUDE_LATITUDE: &str = "EPSG:4326";
/// Zones that are read in one piece of work.
const PIECE: usize = 256;
/// Bytes of a file that is read as a whole.
const MAX_FILE_BYTES: u64 = 8 << 30;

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

/// Values of a property, in JSON. `None` if a zone does not have it.
pub(crate) type Values = Vec<Option<Box<RawValue>>>;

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
    pub columns: Vec<(String, Values)>,
}

/// Outlines of zones as WKB or GeoJSON. One with a fault stays as it is in the file, so that
/// whoever measures it can say what is wrong.
#[derive(Debug, Default)]
pub(crate) struct Outlines {
    /// Each has the same number of zones, but the last can have fewer.
    pieces: Vec<Piece>,
}

#[derive(Debug, Default)]
struct Piece {
    bytes: Vec<u8>,
    /// Where each outline ends. One without bytes is missing.
    ends: Vec<usize>,
}

impl Outlines {
    /// Take GeoJSON geometries, either as they are or as WKB, which is shorter.
    pub fn from_texts(
        texts: &[Option<&RawValue>],
        are_kept: bool,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let read = |i: usize| {
            let mut piece = Piece::default();
            let mut shape = Shape::default();
            for text in &texts[i * PIECE..texts.len().min((i + 1) * PIECE)] {
                match text {
                    Some(text) if are_kept || shape.read_text(text, cancel).is_err() => {
                        piece.bytes.extend(text.get().as_bytes());
                    }
                    Some(_) => shape.write_wkb(&mut piece.bytes),
                    None => {}
                }
                check_cancel(cancel)?;
                piece.ends.push(piece.bytes.len());
            }
            Ok(piece)
        };
        let count = texts.len().div_ceil(PIECE);
        let pieces = parallel::map_indexed(threads, count, cancel, read)?;
        Ok(Self { pieces })
    }

    /// Add an outline, given a function that writes it. It is missing if that writes nothing.
    pub fn push(&mut self, write: impl FnOnce(&mut Vec<u8>) -> Result<()>) -> Result<()> {
        if self
            .pieces
            .last()
            .is_none_or(|last| last.ends.len() == PIECE)
        {
            self.pieces.push(Piece::default());
        }
        let last = self.pieces.last_mut().context("there is a piece")?;
        write(&mut last.bytes)?;
        last.ends.push(last.bytes.len());
        Ok(())
    }

    fn bytes(&self, index: usize) -> &[u8] {
        let (piece, at) = (&self.pieces[index / PIECE], index % PIECE);
        let start = at.checked_sub(1).map_or(0, |before| piece.ends[before]);
        &piece.bytes[start..piece.ends[at]]
    }

    /// An outline as GeoJSON, if they are kept as that and it is not missing.
    pub fn text(&self, index: usize) -> Option<&str> {
        let text = std::str::from_utf8(self.bytes(index)).ok()?;
        text.starts_with('{').then_some(text)
    }

    /// The bytes of all outlines, and where the first begins and each of them ends.
    pub fn joined(mut self) -> (Vec<u8>, Vec<i64>) {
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

impl Zones for Outlines {
    fn len(&self) -> usize {
        let last = self.pieces.last().map_or(0, |piece| piece.ends.len());
        self.pieces.len().saturating_sub(1) * PIECE + last
    }

    fn read(&self, index: usize, shape: &mut Shape, cancel: &AtomicBool) -> Result<bool> {
        shape.clear();
        let bytes = self.bytes(index);
        if bytes.is_empty() {
            return Ok(false);
        }
        shape.read_bytes(bytes, cancel)?;
        Ok(true)
    }
}

/// What to read from a file.
pub(crate) struct Wanted<'a> {
    pub path: &'a str,
    /// Layer of the file, for the formats that have several.
    pub layer: Option<&'a str>,
    pub include: &'a Include,
    /// Whether to keep the outlines as GeoJSON with everything that the file has, and not in the
    /// form that is measured fastest.
    pub geometries: bool,
}

/// Read a file with zones, which can also be on a server. The path `-` stands for GeoJSON from the
/// standard input.
pub(crate) fn read(wanted: &Wanted<'_>, threads: usize, cancel: &AtomicBool) -> Result<Features> {
    let path = path_of(wanted.path);
    let file = Path::new(&path);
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

fn read_as(
    suffix: &str,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let is_geojson = matches!(
        suffix,
        "geojson" | "json" | "geojsonl" | "geojsons" | "ndjson" | "jsonl"
    );
    if is_geojson || wanted.path == "-" {
        ensure!(
            wanted.layer.is_none(),
            refusal("GeoJSON has no layers, so `layer` cannot choose one")
        );
        let text = String::from_utf8(read_bytes(wanted.path, cancel)?);
        let text = text.ok().context("it is not text in UTF-8")?;
        return geojson::read(&text, wanted, threads, cancel);
    }
    if suffix == "wkb" {
        check_columns(
            &wanted.include.names(|| Ok(Vec::new()))?,
            |_| false,
            Vec::new,
        )?;
        let bytes = read_bytes(wanted.path, cancel)?;
        let mut outlines = Outlines::default();
        outlines.push(|out| match wanted.geometries {
            true => wkb::to_geojson(&bytes, out),
            false => Ok(out.extend(&bytes)),
        })?;
        return Ok(Features {
            outlines,
            ..Features::default()
        });
    }
    #[cfg(feature = "gdal")]
    return ogr::read(wanted, cancel);
    #[cfg(not(feature = "gdal"))]
    bail!(
        "without GDAL, only GeoJSON (.geojson, .json, .geojsonl) and WKB (.wkb) can be read. Others \
         can be converted, for example with `ogr2ogr zones.geojson zones.{suffix}`"
    )
}

fn read_bytes(path: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
    if is_url(path) {
        return download(path, cancel);
    }
    let mut bytes = Vec::new();
    let mut read = |input: &mut dyn Read| input.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes);
    match path {
        "-" => read(&mut io::stdin().lock())?,
        _ => read(&mut File::open(path)?)?,
    };
    ensure!(
        bytes.len() as u64 <= MAX_FILE_BYTES,
        "it is larger than {} GiB; split it",
        MAX_FILE_BYTES >> 30
    );
    Ok(bytes)
}

/// Get a whole file from a server.
fn download(address: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let options = HttpOptions {
        // Whoever writes such an address wants a connection that is not encrypted.
        allow_http: address.starts_with("http://"),
        redirects: 5,
        // Also if some of it has to be sent again.
        max_download_bytes: 2 * MAX_FILE_BYTES,
        ..HttpOptions::default()
    };
    let server = Server::new(RemoteLimits::from(&options), Some(&options))?;
    let mut metrics = RemoteMetrics::default();
    let task = Task {
        account: &Mutex::new(&mut metrics),
        stops: &[cancel],
    };
    let most = usize::try_from(MAX_FILE_BYTES).unwrap_or(usize::MAX);
    match server.whole(&server.address(address)?, most, &task)? {
        Whole::File(bytes, _) => Ok(bytes),
        Whole::Missing => bail!("the server has no such file"),
        Whole::Hidden(status) => bail!("the server does not allow this (HTTP {status})"),
    }
}

/// The error of a call that asks for something that the file does not have.
fn refusal(why: impl Into<String>) -> Error {
    Refused(Error::msg(why.into())).into()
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
