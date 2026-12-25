//! Zones in files: their outlines, their properties, and which CRS the files name.
mod geojson;
#[cfg(feature = "gdal")]
mod ogr;
#[cfg(test)]
mod tests;

use crate::{model::check_cancel, parallel, shape::Shape, zonal::Zones};
use anyhow::{Context, Result, bail, ensure};
use serde_json::value::RawValue;
use std::{
    collections::HashSet,
    fs::File,
    io::{self, Read},
    path::Path,
    sync::atomic::AtomicBool,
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
    /// The outlines as GeoJSON, if that was asked for.
    pub geometries: Option<Values>,
}

/// Many outlines as WKB.
#[derive(Debug, Default)]
pub(crate) struct Outlines {
    /// Each has the same number of zones, but the last can have fewer.
    pieces: Vec<Piece>,
}

#[derive(Debug, Default)]
struct Piece {
    wkb: Vec<u8>,
    /// Where each outline ends. One without bytes is missing.
    ends: Vec<usize>,
    /// Why some of them cannot be used.
    faults: Vec<(usize, String)>,
}

impl Piece {
    /// Add an outline, or why it cannot be used.
    fn push(&mut self, outline: Result<Option<&Shape>>) {
        match outline {
            Ok(Some(shape)) => shape.write_wkb(&mut self.wkb),
            Ok(None) => {}
            Err(fault) => self.faults.push((self.ends.len(), format!("{fault:#}"))),
        }
        self.ends.push(self.wkb.len());
    }
}

impl Outlines {
    /// Read GeoJSON geometries on several threads.
    pub fn from_texts(
        texts: &[Option<&RawValue>],
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let read = |i: usize| {
            let mut piece = Piece::default();
            let mut shape = Shape::default();
            for text in &texts[i * PIECE..texts.len().min((i + 1) * PIECE)] {
                let read = |text: &&RawValue| shape.read_text(text, cancel);
                let is_read = text.as_ref().map(read).transpose();
                check_cancel(cancel)?;
                piece.push(is_read.map(|read| read.map(|()| &shape)));
            }
            Ok(piece)
        };
        let count = texts.len().div_ceil(PIECE);
        let pieces = parallel::map_indexed(threads, count, cancel, read)?;
        Ok(Self { pieces })
    }

    /// One outline as WKB.
    fn from_wkb(wkb: Vec<u8>) -> Self {
        let ends = vec![wkb.len()];
        let faults = Vec::new();
        Self {
            pieces: vec![Piece { wkb, ends, faults }],
        }
    }
}

impl Zones for Outlines {
    fn len(&self) -> usize {
        let last = self.pieces.last().map_or(0, |piece| piece.ends.len());
        self.pieces.len().saturating_sub(1) * PIECE + last
    }

    fn read(&self, index: usize, shape: &mut Shape, cancel: &AtomicBool) -> Result<bool> {
        let (piece, at) = (&self.pieces[index / PIECE], index % PIECE);
        shape.clear();
        if let Ok(i) = piece.faults.binary_search_by_key(&at, |(zone, _)| *zone) {
            bail!("{}", piece.faults[i].1);
        }
        let start = at.checked_sub(1).map_or(0, |before| piece.ends[before]);
        let wkb = &piece.wkb[start..piece.ends[at]];
        if wkb.is_empty() {
            return Ok(false);
        }
        shape.read_wkb(wkb, cancel)?;
        Ok(true)
    }
}

/// What to read from a file.
pub(crate) struct Wanted<'a> {
    pub path: &'a str,
    /// Layer of the file, for the formats that have several.
    pub layer: Option<&'a str>,
    pub include: &'a Include,
    /// Whether to keep the outlines as GeoJSON, too.
    pub geometries: bool,
}

/// Read a file with zones. The path `-` stands for GeoJSON from the standard input.
pub(crate) fn read(wanted: &Wanted<'_>, threads: usize, cancel: &AtomicBool) -> Result<Features> {
    let path = wanted.path;
    let suffix = Path::new(path)
        .extension()
        .and_then(|suffix| suffix.to_str());
    let suffix = suffix.unwrap_or_default().to_ascii_lowercase();
    let is_geojson = matches!(
        &suffix[..],
        "geojson" | "json" | "geojsonl" | "geojsons" | "ndjson" | "jsonl"
    );
    if is_geojson || path == "-" {
        ensure!(
            wanted.layer.is_none(),
            "GeoJSON has no layers, so `layer` cannot choose one"
        );
        let text = String::from_utf8(read_bytes(path)?);
        let text = text
            .ok()
            .with_context(|| format!("{path} is not text in UTF-8"))?;
        return geojson::read(&text, wanted, threads, cancel)
            .with_context(|| format!("cannot read zones from {path}"));
    }
    if suffix == "wkb" {
        ensure!(
            matches!(wanted.include, Include::Nothing),
            "{path} has no properties to include, because it is WKB"
        );
        ensure!(
            !wanted.geometries,
            "for GeoJSON as output, the zones have to be GeoJSON, too, and not WKB"
        );
        return Ok(Features {
            outlines: Outlines::from_wkb(read_bytes(path)?),
            ..Features::default()
        });
    }
    #[cfg(feature = "gdal")]
    return ogr::read(wanted, cancel).with_context(|| format!("cannot read zones from {path}"));
    #[cfg(not(feature = "gdal"))]
    bail!(
        "cannot read zones from {path}: without GDAL, only GeoJSON (.geojson, .json, .geojsonl) and \
         WKB (.wkb) can be read. Others can be converted, for example with `ogr2ogr zones.geojson \
         {path}`"
    )
}

fn read_bytes(path: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut read = |input: &mut dyn Read| input.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes);
    let read = match path {
        "-" => read(&mut io::stdin().lock()),
        _ => File::open(path).and_then(|mut file| read(&mut file)),
    };
    read.with_context(|| format!("cannot read zones from {path}"))?;
    ensure!(
        bytes.len() as u64 <= MAX_FILE_BYTES,
        "{path} is larger than {} GiB; split it",
        MAX_FILE_BYTES >> 30
    );
    Ok(bytes)
}

/// Fails if no zone has a property that was asked for.
fn check_columns(
    wanted: &[String],
    has: impl Fn(&str) -> bool,
    known: impl FnOnce() -> Vec<String>,
) -> Result<()> {
    if let Some(missing) = wanted.iter().find(|name| !has(name)) {
        match &known()[..] {
            [] => bail!("the zones have no column {missing}, and no others"),
            known => bail!(
                "the zones have no column {missing}; there are {}",
                known.join(", ")
            ),
        }
    }
    Ok(())
}
