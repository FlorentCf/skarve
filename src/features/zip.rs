//! Zones in ZIP files, which is how most shapefiles are published.
use super::{
    Features, MAX_FILE_BYTES, Wanted, check_size,
    input::{Bytes, Input, Place},
    read_place, read_whole, refusal, unsupported,
};
use crate::{
    decompress::{Codec, fill_exactly},
    model::check_cancel,
};
use anyhow::{Context, Result, bail, ensure};
use flate2::read::DeflateDecoder;
use std::{borrow::Cow, path::Path, sync::atomic::AtomicBool};

/// Bytes of a file that may be unpacked from however few.
pub(super) const FREE_BYTES: u64 = 1 << 30;
/// How many times larger a file may be than its packed form, if it has more bytes than that. More
/// than this is made to fill the memory.
pub(super) const MOST_GROWTH: u64 = 100;

#[derive(Debug)]
struct Member {
    name: String,
    /// How it is packed.
    method: u16,
    is_locked: bool,
    checksum: u32,
    packed: u64,
    bytes: u64,
    /// Where it begins in the file.
    from: u64,
}

#[derive(Debug)]
pub(super) struct Archive {
    input: Input,
    members: Vec<Member>,
}

impl Archive {
    pub fn open(input: Input, cancel: &AtomicBool) -> Result<Self> {
        // At the end is where the list of members is, and before that a comment of any length.
        let tail = input.len().min(22 + 0xffff);
        let before = input.len() - tail;
        let tail = input.read(before, tail as usize)?;
        let is_end = |at: &usize| {
            let end = Bytes(&tail[*at..]);
            end.0.starts_with(b"PK\x05\x06")
                && end.u16(20).is_ok_and(|n| end.0.len() >= 22 + n as usize)
        };
        let at = (0..tail.len().saturating_sub(21)).rev().find(is_end);
        let at = at.context("it is not a ZIP file, or it ends too early")?;
        let end = Bytes(&tail[at..]);
        let mut size = u64::from(end.u32(12)?);
        let mut from = u64::from(end.u32(16)?);
        let mut list_end = before + at as u64;
        let locator = list_end.checked_sub(20);
        let locator = locator.map(|at| input.read(at, 20)).transpose()?;
        if let Some(locator) = locator.filter(|found| found.starts_with(b"PK\x06\x07")) {
            // The same for large files.
            list_end = Bytes(&locator).u64(8)?;
            let end = input.read(list_end, 56)?;
            ensure!(end.starts_with(b"PK\x06\x06"), "the ZIP file is damaged");
            (size, from) = (Bytes(&end).u64(40)?, Bytes(&end).u64(48)?);
        }
        check_size(size)?;
        // Something can be in front of the ZIP file, such as a program that unpacks it.
        let list_from = list_end
            .checked_sub(size)
            .context("the ZIP file is damaged")?;
        let shift = (list_from.checked_sub(from)).context("the ZIP file is damaged")?;
        let list = input.read(list_from, usize::try_from(size)?)?;
        let members = read_list(&list, shift, cancel).context("the ZIP file is damaged")?;
        Ok(Self { input, members })
    }

    /// The name of a member as it is, for one in small or capital letters.
    pub fn find(&self, name: &str) -> Option<&str> {
        let names = self.members.iter().map(|member| &member.name[..]);
        let mut same = names.filter(|other| other.eq_ignore_ascii_case(name));
        let first = same.next();
        same.find(|other| *other == name).or(first)
    }

    pub fn extract(&self, name: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
        check_cancel(cancel)?;
        let member = self.members.iter().find(|member| member.name == name);
        let member = member.with_context(|| format!("there is no {name} in the ZIP file"))?;
        self.unpack(member, cancel)
            .with_context(|| format!("cannot unpack {name}"))
    }

    fn unpack(&self, member: &Member, cancel: &AtomicBool) -> Result<Vec<u8>> {
        ensure!(!member.is_locked, "it is encrypted");
        check_size(member.packed)?;
        check_size(member.bytes)?;
        let limit = FREE_BYTES
            .max(MOST_GROWTH.saturating_mul(member.packed))
            .min(MAX_FILE_BYTES);
        ensure!(
            member.bytes <= limit,
            "it has {} bytes, which is too many for the {} that they are packed in",
            member.bytes,
            member.packed
        );
        let header = self.input.read(member.from, 30)?;
        ensure!(header.starts_with(b"PK\x03\x04"), "the ZIP file is damaged");
        let [name, extra] = [26, 28].map(|at| Bytes(&header).u16(at));
        let from = member
            .from
            .checked_add(30)
            .and_then(|v| v.checked_add(u64::from(name.ok()?)))
            .and_then(|v| v.checked_add(u64::from(extra.ok()?)))
            .context("the ZIP file is damaged")?;
        let packed = self.input.read(from, usize::try_from(member.packed)?)?;
        let bytes = match member.method {
            0 => packed.into_owned(),
            8 => {
                // Only pre-allocate `member.bytes` when it is proportional to the packed payload
                // (or <= 1 MiB); otherwise inflate incrementally so tiny corrupted ZIP headers
                // cannot force multi-GiB eager allocations before failing on byte 1.
                let eager_cap = (1u64 << 20).max(member.packed.saturating_mul(16));
                if member.bytes <= eager_cap {
                    let mut bytes = Vec::new();
                    let len = usize::try_from(member.bytes)?;
                    bytes.try_reserve_exact(len)?;
                    bytes.resize(len, 0);
                    fill_exactly(Codec::Deflate, &packed, &mut bytes)?;
                    bytes
                } else {
                    let mut decoder = DeflateDecoder::new(&packed[..]);
                    read_whole(&mut decoder, member.bytes, cancel)?
                }
            }
            other => bail!(unsupported(format!("it is packed with the method {other}"))),
        };
        ensure!(bytes.len() as u64 == member.bytes, "it has a wrong length");
        let mut checksum = flate2::Crc::new();
        checksum.update(&bytes);
        ensure!(checksum.sum() == member.checksum, "its checksum is wrong");
        Ok(bytes)
    }
}

fn read_list(list: &[u8], shift: u64, cancel: &AtomicBool) -> Result<Vec<Member>> {
    let mut members = Vec::new();
    let mut at = 0;
    while at < list.len() {
        if members.len() & 255 == 0 {
            check_cancel(cancel)?;
        }
        ensure!(
            list[at..].starts_with(b"PK\x01\x02"),
            "its list of members has unexpected bytes"
        );
        let entry = Bytes(&list[at..]);
        let length = |at| entry.u16(at).map(usize::from);
        let flags = entry.u16(8)?;
        let [name, extra, comment] = [length(28)?, length(30)?, length(32)?];
        let mut sizes = [entry.u32(24)?, entry.u32(20)?, entry.u32(42)?].map(u64::from);
        // Numbers that are too large for their place are somewhere else.
        let mut others = Bytes(entry.part(46 + name, extra)?);
        while others.0.len() >= 4 {
            let (kind, length) = (others.u16(0)?, usize::from(others.u16(2)?));
            let content = Bytes(others.part(4, length)?);
            if kind == 1 {
                let large = sizes.iter_mut().filter(|size| **size == 0xffff_ffff);
                for (i, size) in large.enumerate() {
                    *size = content.u64(8 * i)?;
                }
            }
            others = Bytes(&others.0[4 + length..]);
        }
        let name = entry.part(46, name)?;
        let name = match std::str::from_utf8(name) {
            Ok(name) => Cow::Borrowed(name),
            Err(_) => super::encodings::Encoding::Dos(437).decode(name)?,
        };
        let [bytes, packed, from] = sizes;
        members.push(Member {
            // Some programs for Windows write these.
            name: name.replace('\\', "/"),
            method: entry.u16(10)?,
            is_locked: flags & 1 != 0,
            checksum: entry.u32(16)?,
            packed,
            bytes,
            from: from.checked_add(shift).context("a member lies outside")?,
        });
        at += 46 + entry.u16(28)? as usize + extra + comment;
        ensure!(at <= list.len(), "its list of members ends too early");
    }
    Ok(members)
}

fn suffix(name: &str) -> String {
    let suffix = Path::new(name).extension().unwrap_or_default();
    suffix.to_string_lossy().to_ascii_lowercase()
}

/// Read the zones of a file in a ZIP file. Each file with zones is a layer.
pub(super) fn read(
    input: Input,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let archive = Archive::open(input, cancel)?;
    let is_hidden = |name: &str| {
        let file = name.rsplit('/').next().unwrap_or_default();
        file.is_empty() || file.starts_with('.') || name.starts_with("__MACOSX/")
    };
    let names = archive.members.iter().map(|member| &member.name[..]);
    let names: Vec<&str> = names.filter(|name| !is_hidden(name)).collect();
    // JSON next to other formats seldom has zones.
    let of_kind = |kinds: &[&str]| -> Vec<Place<'_>> {
        let some = names
            .iter()
            .filter(|name| kinds.contains(&&suffix(name)[..]));
        some.map(|name| Place::Packed(&archive, name)).collect()
    };
    let mut places = of_kind(&["shp", "gpkg", "fgb", "geojson", "geojsonl", "geojsons"]);
    if places.is_empty() {
        places = of_kind(&["json", "ndjson", "jsonl", "wkb"]);
    }
    let first = places.first().ok_or_else(|| {
        unsupported("there is no .shp, .gpkg, .fgb or .geojson file in the ZIP file")
    })?;
    let stems: Vec<String> = places.iter().map(Place::stem).collect();
    let kind_of = |place: &Place<'_>| match place {
        Place::Packed(_, name) => suffix(name),
        _ => String::new(),
    };
    let Some(layer) = wanted.layer else {
        let mut found = read_place(&kind_of(first), first, wanted, threads, cancel)?;
        if places.len() > 1 {
            found.warnings.push(super::other_layers(&stems));
        }
        return Ok(found);
    };
    if let [place] = &places[..]
        && kind_of(place) == "gpkg"
    {
        // A single GeoPackage's own layers are addressed directly by `layer`.
        return read_place("gpkg", place, wanted, threads, cancel);
    }
    if let Some(at) = super::find_layer(layer, &stems) {
        let wanted = Wanted {
            layer: None,
            ..*wanted
        };
        return read_place(&kind_of(&places[at]), &places[at], &wanted, threads, cancel);
    }
    bail!(refusal(format!(
        "there is no layer {layer}; there are {}",
        stems.join(", ")
    )))
}
