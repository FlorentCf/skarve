//! Files in buckets whose names match a pattern, such as `s3://bucket/tiles/*.tif`.
use super::{Cloud, Place, encode, find};
use crate::{
    http::{Server, Task, Whole},
    io::{RemoteLimits, RemoteMetrics, env_http_concurrency},
    parallel,
    patterns::{WILDCARDS, is_match},
    source::HttpOptions,
    xml::Element,
};
use anyhow::{Context, Result, bail, ensure};
use percent_encoding::percent_decode_str;
use std::{
    collections::HashSet,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

/// What an answer with names can have. There are up to 5000 of 1024 characters, and what else the
/// server knows about these files.
const MOST_BYTES: usize = 32 << 20;

/// The addresses of all files and folders that match, sorted by name. See `patterns.rs` for what
/// the characters of a pattern mean.
pub(crate) fn matching(
    pattern: &str,
    most: usize,
    http: &HttpOptions,
    cancel: &AtomicBool,
) -> Result<Vec<String>> {
    let place = find(pattern)?;
    let name = percent_decode_str(&place.path)
        .decode_utf8_lossy()
        .into_owned();
    let mut metrics = RemoteMetrics::default();
    let task = Task {
        account: &Mutex::new(&mut metrics),
        stops: &[cancel],
    };
    let search = Search {
        server: &Server::new(RemoteLimits::from(http), Some(http))?,
        place,
        pattern,
        most,
        task,
    };
    let requests = http.max_concurrency.max(env_http_concurrency());
    let mut found = search.find(&name, requests, cancel)?;
    ensure!(!found.is_empty(), "no file matches {pattern}");
    search.check(found.len())?;
    found.sort_unstable();
    found.dedup();
    // What is in front of the name can be written in several ways. This one is the caller's.
    let start = pattern.strip_suffix(&name[..]).unwrap_or(pattern);
    Ok(found
        .into_iter()
        .map(|name| format!("{start}{name}"))
        .collect())
}

struct Search<'a> {
    server: &'a Server,
    place: Place,
    pattern: &'a str,
    most: usize,
    task: Task<'a>,
}

impl Search<'_> {
    fn check(&self, count: usize) -> Result<()> {
        let (most, pattern) = (self.most, self.pattern);
        ensure!(count <= most, "more than {most} files match {pattern}");
        Ok(())
    }

    fn count_one(&self, total: &AtomicUsize) -> Result<()> {
        let next = total.fetch_add(1, Ordering::Relaxed) + 1;
        self.check(next)
    }

    /// Find the names that match, folder by folder.
    fn find(&self, name: &str, requests: usize, cancel: &AtomicBool) -> Result<Vec<String>> {
        let parts: Vec<&str> = name.split('/').collect();
        // What matches the parts so far. The names of folders end with `/`.
        let mut found = vec![String::new()];
        for (at, part) in parts.iter().enumerate() {
            let is_last = at + 1 == parts.len();
            if !is_last && !part.contains(WILDCARDS) {
                found
                    .iter_mut()
                    .for_each(|folder| *folder += &format!("{part}/"));
                continue;
            }
            let is_any_folder = *part == "**";
            let level_count = AtomicUsize::new(0);
            let next =
                parallel::map_indexed(requests, found.len(), cancel, |i| match is_any_folder {
                    true => self.below(&found[i], &parts[at..], &level_count),
                    false => self.within(&found[i], part, is_last, &level_count),
                })?;
            found = next.concat();
            self.check(found.len())?;
            if is_any_folder {
                break;
            }
        }
        Ok(found)
    }

    /// What matches one part of the pattern in a folder: folders, or anything if it is the last one.
    fn within(
        &self,
        folder: &str,
        part: &str,
        is_last: bool,
        level_count: &AtomicUsize,
    ) -> Result<Vec<String>> {
        let start = part.split(WILDCARDS).next().unwrap_or_default();
        let mut found = Vec::new();
        self.each(&format!("{folder}{start}"), false, |name| {
            let own = name.strip_prefix(folder).unwrap_or_default();
            let (own, end) = match own.strip_suffix('/') {
                Some(own) => (own, "/"),
                None => (own, ""),
            };
            if is_match(part, own, false) && (is_last || end == "/") {
                let end = if is_last { "" } else { end };
                self.count_one(level_count)?;
                found.push(format!("{folder}{own}{end}"));
            }
            Ok(())
        })?;
        Ok(found)
    }

    /// What matches the last parts of the pattern in a folder and in all folders in it.
    fn below(
        &self,
        folder: &str,
        parts: &[&str],
        level_count: &AtomicUsize,
    ) -> Result<Vec<String>> {
        let mut found: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        self.each(folder, true, |name| {
            let own = name.strip_prefix(folder).unwrap_or_default();
            let own: Vec<&str> = own.split('/').collect();
            // Some rasters are folders, which have many files.
            for count in fitting(parts, &own) {
                let name = format!("{folder}{}", own[..count].join("/"));
                if seen.insert(name.clone()) {
                    self.count_one(level_count)?;
                    found.push(name);
                }
            }
            Ok(())
        })?;
        Ok(found)
    }

    /// Take all names that begin with some text, also of files in folders if `is_flat`. Otherwise
    /// it is the names of folders, which end with `/`.
    fn each(
        &self,
        start: &str,
        is_flat: bool,
        mut take: impl FnMut(&str) -> Result<()>,
    ) -> Result<()> {
        let mut next: Option<String> = None;
        let mut seen: HashSet<String> = HashSet::new();
        loop {
            let page = self.page(start, is_flat, next.as_deref())?;
            page.names.iter().try_for_each(|name| take(name))?;
            let Some(token) = page.next else {
                return Ok(());
            };
            ensure!(
                seen.insert(token.clone()),
                "the server repeats what it says"
            );
            next = Some(token);
        }
    }

    fn page(&self, start: &str, is_flat: bool, next: Option<&str>) -> Result<Page> {
        let is_azure = self.place.cloud == Cloud::Azure;
        let (what, next_name) = match is_azure {
            true => ("restype=container&comp=list", "marker"),
            false => ("list-type=2", "continuation-token"),
        };
        let mut query = format!("{what}&prefix={}", encode(start));
        if !is_flat {
            query += "&delimiter=%2F";
        }
        if let Some(next) = next {
            query += &format!("&{next_name}={}", encode(next));
        }
        let mut url = self.place.url()?;
        url.set_path(match is_azure {
            true => &self.place.bucket,
            false => "",
        });
        url.set_query(Some(&query));
        let answer = self.server.whole(&url, MOST_BYTES, &self.task);
        let answer = match answer {
            Ok(Whole::File(answer, _)) => String::from_utf8(answer).ok(),
            Ok(Whole::Missing) => bail!("the server does not say what is in this bucket"),
            Ok(Whole::Hidden(why)) | Err(why) => {
                return Err(why.context("cannot see which files are in this bucket"));
            }
        };
        let answer = answer.and_then(|answer| Element::parse(&answer));
        let page = answer.and_then(|answer| Page::read(&answer));
        page.context("the server does not say what is in this bucket")
    }
}

/// Some of the names in a bucket.
#[derive(Debug, Default, PartialEq)]
struct Page {
    names: Vec<String>,
    /// How to ask for the names after them.
    next: Option<String>,
}

impl Page {
    fn read(answer: &Element) -> Option<Self> {
        // In both, files come first, and folders after them.
        let (all, kinds, next) = if answer.is("ListBucketResult") {
            let kinds = [("Contents", "Key"), ("CommonPrefixes", "Prefix")];
            (answer, kinds, "NextContinuationToken")
        } else if answer.is("EnumerationResults") {
            let kinds = [("Blob", "Name"), ("BlobPrefix", "Name")];
            (answer.all("Blobs").next()?, kinds, "NextMarker")
        } else {
            return None;
        };
        let elements = kinds
            .into_iter()
            .flat_map(|(kind, name)| all.all(kind).map(move |element| (element, name)));
        let read = |(element, name): (&Element, &str)| {
            let name = element.all(name).next()?;
            // Azure does so for characters that XML does not have.
            let is_encoded = name.attribute("Encoded") == Some("true");
            Some(match is_encoded {
                true => percent_decode_str(&name.text).decode_utf8().ok()?.into(),
                false => name.text.clone(),
            })
        };
        Some(Self {
            names: elements.map(read).collect::<Option<_>>()?,
            next: answer.text_of(next).map(str::to_owned),
        })
    }
}

/// How many of these names, from the first one on, the parts of a pattern can stand for.
fn fitting(parts: &[&str], names: &[&str]) -> Vec<usize> {
    // Whether that is so for the names up to here and as many parts.
    let mut fits = vec![false; parts.len() + 1];
    fits[0] = true;
    let mut counts = Vec::new();
    for (at, name) in names.iter().enumerate() {
        // `**` also stands for no folder.
        for (i, _) in parts.iter().enumerate().filter(|(_, part)| **part == "**") {
            fits[i + 1] |= fits[i];
        }
        let mut next = vec![false; parts.len() + 1];
        for (i, part) in parts.iter().enumerate().filter(|(i, _)| fits[*i]) {
            match *part {
                "**" => next[i] |= !name.is_empty() && !name.starts_with('.'),
                part => next[i + 1] |= is_match(part, name, false),
            }
        }
        fits = next;
        if fits[parts.len()] {
            counts.push(at + 1);
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_fit() {
        for (pattern, name, expected) in [
            ("**/*.tif", "a.tif", &[1][..]),
            ("**/*.tif", "x/y/a.tif", &[3]),
            ("**/*.tif", "x/.y/a.tif", &[]),
            ("**/*.tif", "x/y/a.tif.xml", &[]),
            ("**/b/*", "a/b/c", &[3]),
            ("**/b/*", "b/b/b", &[2, 3]),
            ("**/b/**/c?", "a/b/b/x/c1", &[5]),
            // An array with its chunks.
            ("**/*.zarr", "x/a.zarr/c/0/0", &[2]),
            ("**", "x/a.tif", &[]),
        ] {
            let parts: Vec<&str> = pattern.split('/').collect();
            let names: Vec<&str> = name.split('/').collect();
            assert_eq!(fitting(&parts, &names), expected, "{pattern} {name}");
        }
    }

    #[test]
    fn answers_of_servers() {
        let read = |text: &str| Page::read(&Element::parse(text).unwrap());
        let amazon = r#"<?xml version="1.0" encoding="UTF-8"?>
            <ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Name>b</Name>
            <Prefix>a/</Prefix><NextContinuationToken>1x/==</NextContinuationToken>
            <Contents><Key>a/1 &amp; 2.tif</Key><Size>5</Size></Contents>
            <Contents><Key>a/ü.tif</Key></Contents>
            <CommonPrefixes><Prefix>a/x/</Prefix></CommonPrefixes></ListBucketResult>"#;
        let expected = Page {
            names: ["a/1 & 2.tif", "a/ü.tif", "a/x/"].map(str::to_owned).into(),
            next: Some("1x/==".to_owned()),
        };
        assert_eq!(read(amazon), Some(expected));
        let azure = r#"<?xml version="1.0" encoding="utf-8"?>
            <EnumerationResults ServiceEndpoint="https://a.blob.core.windows.net/" ContainerName="b">
            <Prefix>a/</Prefix><Delimiter>/</Delimiter><Blobs>
            <Blob><Name>a/1.tif</Name><Properties><Etag>0x8</Etag></Properties></Blob>
            <Blob><Name Encoded="true">a/%EF%BF%BE</Name></Blob>
            <BlobPrefix><Name>a/x/</Name></BlobPrefix></Blobs><NextMarker /></EnumerationResults>"#;
        let expected = Page {
            names: ["a/1.tif", "a/\u{fffe}", "a/x/"].map(str::to_owned).into(),
            next: None,
        };
        assert_eq!(read(azure), Some(expected));
        assert_eq!(read("<html><body>Welcome</body></html>"), None);
    }
}
