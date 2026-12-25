//! Files with zones: on this computer, from a server, or packed in a ZIP file.
use super::{READ_AT_ONCE, check_size, download, unless_missing, zip::Archive};
use crate::{buckets, io::read_exact_at, model::check_cancel};
use anyhow::{Context, Result, ensure};
use std::{
    borrow::Cow,
    fs::File,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::SystemTime,
};

/// A file of which any part can be read.
#[derive(Debug)]
pub(super) enum Input {
    File {
        file: File,
        bytes: u64,
        modified: Option<SystemTime>,
    },
    Bytes(Vec<u8>),
}

impl Input {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        let about = file.metadata()?;
        ensure!(about.is_file(), "it is not a file");
        Ok(Self::File {
            bytes: about.len(),
            modified: about.modified().ok(),
            file,
        })
    }

    pub fn len(&self) -> u64 {
        match self {
            Self::File { bytes, .. } => *bytes,
            Self::Bytes(bytes) => bytes.len() as u64,
        }
    }

    /// `count` bytes from `from` on.
    pub fn read(&self, from: u64, count: usize) -> Result<Cow<'_, [u8]>> {
        let end = from.checked_add(count as u64);
        ensure!(
            end.is_some_and(|end| end <= self.len()),
            "the file ends too early"
        );
        Ok(match self {
            Self::File { file, .. } => {
                let mut bytes = vec![0; count];
                read_exact_at(file, from, &mut bytes)?;
                bytes.into()
            }
            Self::Bytes(bytes) => bytes[from as usize..][..count].into(),
        })
    }

    pub fn into_bytes(self, cancel: &AtomicBool) -> Result<Vec<u8>> {
        let (file, count) = match self {
            Self::File { file, bytes, .. } => (file, bytes),
            Self::Bytes(bytes) => return Ok(bytes),
        };
        check_size(count)?;
        let mut bytes = vec![0; usize::try_from(count)?];
        let mut from = 0;
        for part in bytes.chunks_mut(READ_AT_ONCE as usize) {
            check_cancel(cancel)?;
            read_exact_at(&file, from, part)?;
            from += READ_AT_ONCE;
        }
        Ok(bytes)
    }

    /// Fails if another program has changed the file since it was opened.
    pub fn check_unchanged(&self) -> Result<()> {
        if let Self::File {
            file,
            bytes,
            modified,
        } = self
        {
            let now = file.metadata()?;
            ensure!(
                now.len() == *bytes && now.modified().ok() == *modified,
                "the file changed while it was read"
            );
        }
        Ok(())
    }
}

/// Most bytes that [`Nearby`] reads ahead.
const MOST_AHEAD: usize = 1 << 18;

/// Reads small parts of a file. Those that follow each other are read together.
pub(super) struct Nearby<'a> {
    input: &'a Input,
    /// What was read last, and where it is in the file.
    bytes: Vec<u8>,
    from: u64,
    /// How much to read ahead.
    ahead: usize,
}

impl<'a> Nearby<'a> {
    pub fn new(input: &'a Input) -> Self {
        Self {
            input,
            bytes: Vec::new(),
            from: 0,
            ahead: 0,
        }
    }

    /// `count` bytes from `from` on.
    pub fn read(&mut self, from: u64, count: usize) -> Result<&[u8]> {
        if let Input::Bytes(bytes) = self.input {
            let from = usize::try_from(from).unwrap_or(usize::MAX);
            let part = bytes.get(from..).and_then(|rest| rest.get(..count));
            return part.context("the file ends too early");
        }
        let end = self.from + self.bytes.len() as u64;
        let is_here = from >= self.from && from.saturating_add(count as u64) <= end;
        if !is_here {
            let follows = from >= self.from && from <= end + self.ahead as u64;
            self.ahead = match follows {
                true => (2 * self.ahead).clamp(1 << 14, MOST_AHEAD),
                false => 0,
            };
            let rest = self.input.len().saturating_sub(from);
            let more = rest.min(count.max(self.ahead) as u64) as usize;
            self.bytes = self.input.read(from, more.max(count))?.into_owned();
            self.from = from;
        }
        Ok(&self.bytes[(from - self.from) as usize..][..count])
    }
}

/// Where a file is. Others that belong to it are next to it and have the same name, but another
/// suffix.
pub(super) enum Place<'a> {
    Folder(PathBuf),
    Server(&'a str),
    Packed(&'a Archive, &'a str),
}

impl Place<'_> {
    pub fn open(&self, cancel: &AtomicBool) -> Result<Input> {
        match self {
            Self::Folder(path) => Input::open(path),
            Self::Server(address) => Ok(Input::Bytes(download(address, cancel)?)),
            Self::Packed(archive, name) => Ok(Input::Bytes(archive.extract(name, cancel)?)),
        }
    }

    /// Open the file in the same folder whose name has something more at the end. `None` if there
    /// is none.
    pub fn open_beside(&self, end: &str) -> Result<Option<Input>> {
        let Self::Folder(path) = self else {
            return Ok(None);
        };
        let mut name = path.clone().into_os_string();
        name.push(end);
        let path = Path::new(&name);
        path.is_file().then(|| Input::open(path)).transpose()
    }

    /// Open the file with another suffix. `None` if there is none.
    pub fn open_next(&self, suffix: &str, cancel: &AtomicBool) -> Result<Option<Input>> {
        match self {
            Self::Folder(path) => {
                let is_loud = path
                    .extension()
                    .is_some_and(|own| own.to_ascii_lowercase() != own);
                let mut suffixes = [suffix.to_owned(), suffix.to_ascii_uppercase()];
                if is_loud {
                    suffixes.reverse();
                }
                let paths = suffixes.map(|suffix| path.with_extension(suffix));
                let path = paths.into_iter().find(|path| path.is_file());
                path.map(|path| Input::open(&path)).transpose()
            }
            Self::Server(address) => {
                let (path, rest) = split_address(address);
                let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
                let found = unless_missing(&format!("{stem}.{suffix}{rest}"), cancel)?;
                Ok(found.map(Input::Bytes))
            }
            Self::Packed(archive, name) => {
                let stem = name.rsplit_once('.').map_or(*name, |(stem, _)| stem);
                let name = archive.find(&format!("{stem}.{suffix}"));
                let bytes = name.map(|name| archive.extract(name, cancel)).transpose()?;
                Ok(bytes.map(Input::Bytes))
            }
        }
    }

    /// What the file is called, without its suffix.
    pub fn stem(&self) -> String {
        let path = match self {
            Self::Folder(path) => path,
            Self::Server(address) => Path::new(split_address(address).0),
            Self::Packed(_, name) => Path::new(*name),
        };
        let stem = path.file_stem().unwrap_or_default();
        stem.to_string_lossy().into_owned()
    }
}

/// The part of an address that names the file, and what follows it, such as a signature.
fn split_address(address: &str) -> (&str, &str) {
    let end = match buckets::is_address(address) {
        true => None,
        false => address.find(['?', '#']),
    };
    address.split_at(end.unwrap_or(address.len()))
}

/// Numbers and other parts in some bytes of a file, which may be damaged.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bytes<'a>(pub &'a [u8]);

impl<'a> Bytes<'a> {
    pub fn part(self, from: usize, count: usize) -> Result<&'a [u8]> {
        let part = self.0.get(from..).and_then(|rest| rest.get(..count));
        part.context("the file is damaged: something in it ends too early")
    }

    fn array<const N: usize>(self, from: usize) -> Result<[u8; N]> {
        Ok(self.part(from, N)?.try_into()?)
    }

    pub fn u16(self, from: usize) -> Result<u16> {
        self.array(from).map(u16::from_le_bytes)
    }

    pub fn u32(self, from: usize) -> Result<u32> {
        self.array(from).map(u32::from_le_bytes)
    }

    pub fn u64(self, from: usize) -> Result<u64> {
        self.array(from).map(u64::from_le_bytes)
    }

    pub fn u16_be(self, from: usize) -> Result<u16> {
        self.array(from).map(u16::from_be_bytes)
    }

    pub fn u32_be(self, from: usize) -> Result<u32> {
        self.array(from).map(u32::from_be_bytes)
    }
}
