//! Files whose names match a pattern, such as `tiles/*.tif`.
//!
//! `*` stands for any part of a name, `?` for one character, and `**` for any folders. Names that
//! begin with a dot only match if the pattern has the dot too, as in a shell.
use crate::{buckets, http::is_url, model::check_cancel};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Component, Path, PathBuf},
    sync::atomic::AtomicBool,
};

pub(crate) const WILDCARDS: [char; 2] = ['*', '?'];

/// Whether this stands for the files that match it, and is not the name of a file itself.
pub(crate) fn is_pattern(location: &str) -> bool {
    if !location.contains(WILDCARDS) {
        return false;
    }
    match is_url(location) {
        // Other servers do not say which files they have.
        true => buckets::is_address(location),
        false => !Path::new(location).exists(),
    }
}

/// The files on this computer that match, sorted by name.
pub(crate) fn matching(pattern: &str, most: usize, cancel: &AtomicBool) -> Result<Vec<String>> {
    let parts: Vec<Component<'_>> = Path::new(pattern).components().collect();
    let mut search = Search {
        found: Vec::new(),
        pattern,
        most,
        cancel,
    };
    search.visit(PathBuf::new(), &parts)?;
    let mut found = search.found;
    ensure!(!found.is_empty(), "no file matches {pattern}");
    found.sort_unstable();
    // Several `**` can lead to the same file.
    found.dedup();
    let text = |path: PathBuf| {
        let text = path.into_os_string().into_string();
        text.map_err(|name| anyhow::anyhow!("the name of a file is not Unicode: {name:?}"))
    };
    found.into_iter().map(text).collect()
}

struct Search<'a> {
    found: Vec<PathBuf>,
    pattern: &'a str,
    most: usize,
    cancel: &'a AtomicBool,
}

impl Search<'_> {
    /// Find what matches the other parts of the pattern in a folder.
    fn visit(&mut self, folder: PathBuf, parts: &[Component<'_>]) -> Result<()> {
        let Some((part, others)) = parts.split_first() else {
            self.found.push(folder);
            let (pattern, most) = (self.pattern, self.most);
            ensure!(
                self.found.len() <= most,
                "more than {most} files match {pattern}"
            );
            return Ok(());
        };
        let name = part.as_os_str().to_str().unwrap_or_default();
        let is_name = matches!(part, Component::Normal(_));
        if !is_name || !name.contains(WILDCARDS) {
            let path = folder.join(part);
            // There can be folders without this one.
            return match others.is_empty() && !path.exists() {
                true => Ok(()),
                false => self.visit(path, others),
            };
        }
        let is_any_folder = name == "**";
        if is_any_folder {
            self.visit(folder.clone(), others)?;
        }
        let shown = if folder.as_os_str().is_empty() {
            Path::new(".")
        } else {
            &folder
        };
        if !shown.is_dir() {
            return Ok(());
        }
        let entries = fs::read_dir(shown);
        for entry in entries.with_context(|| format!("cannot read {}", shown.display()))? {
            check_cancel(self.cancel)?;
            let entry = entry?;
            let own = entry.file_name();
            let path = folder.join(&own);
            // On Windows, the case of names has no meaning.
            if !is_match(name, &own.to_string_lossy(), cfg!(windows)) {
                continue;
            }
            if is_any_folder {
                // Not through links, which can lead back.
                if entry.file_type()?.is_dir() {
                    self.visit(path, parts)?;
                }
            } else if others.is_empty() || path.is_dir() {
                self.visit(path, others)?;
            }
        }
        Ok(())
    }
}

/// Whether a name matches a pattern without folders.
pub(crate) fn is_match(pattern: &str, name: &str, in_any_case: bool) -> bool {
    if name.is_empty() || name.starts_with('.') && !pattern.starts_with('.') {
        return false;
    }
    let characters = |text: &str| -> Vec<char> {
        match in_any_case {
            true => text.to_lowercase().chars().collect(),
            false => text.chars().collect(),
        }
    };
    let (pattern, name) = (characters(pattern), characters(name));
    let (mut p, mut n) = (0, 0);
    // The last `*`, and where the part of the name ends that it stands for so far.
    let mut star = None;
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(&c) if c == '?' || c == name[n] => (p, n) = (p + 1, n + 1),
            _ => {
                let Some((at, end)) = star else { return false };
                star = Some((at, end + 1));
                (p, n) = (at + 1, end + 1);
            }
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_and_question_marks() {
        for (pattern, name) in [
            ("*.tif", "a.tif"),
            (".*", ".a"),
            ("a*b*c", "a__b_bc"),
            ("N??E*", "N07E123.tif"),
            ("*é?", "cafés"),
            ("a", "a"),
            ("**x", "x"),
        ] {
            assert!(is_match(pattern, name, false), "{pattern} {name}");
        }
        for (pattern, name) in [
            ("*.tif", "a.tiff"),
            ("*", ""),
            ("*", ".a"),
            ("*.tif", "a.TIF"),
            ("a*b*c", "a__b_b"),
            ("a", "ab"),
            ("ab", "a"),
        ] {
            assert!(!is_match(pattern, name, false), "{pattern} {name}");
        }
        assert!(is_match("*.tif", "a.TIF", true));
    }

    #[test]
    fn files_in_folders() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        for name in [
            "b.tif",
            "a.tif",
            "c.txt",
            ".hidden.tif",
            "x/d.tif",
            "x/y/e.tif",
            ".x/f.tif",
        ] {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let never = AtomicBool::new(false);
        let find = |pattern: &str| {
            let pattern = root.join(pattern);
            let pattern = pattern.to_str().unwrap();
            assert!(is_pattern(pattern));
            let found = matching(pattern, 4, &never).map_err(|error| error.to_string())?;
            let short = |path: String| {
                let path = Path::new(&path).strip_prefix(root).unwrap();
                let parts = path.iter().map(|part| part.to_str().unwrap());
                parts.collect::<Vec<_>>().join("/")
            };
            Ok::<_, String>(found.into_iter().map(short).collect::<Vec<_>>())
        };
        assert_eq!(find("*.tif").unwrap(), ["a.tif", "b.tif"]);
        assert_eq!(find("*/?.tif").unwrap(), ["x/d.tif"]);
        let all = ["a.tif", "b.tif", "x/d.tif", "x/y/e.tif"];
        assert_eq!(find("**/*.tif").unwrap(), all);
        assert_eq!(find("**/**/y/*").unwrap(), ["x/y/e.tif"]);
        assert_eq!(find("*/y").unwrap(), ["x/y"]);
        assert_eq!(find(".h*").unwrap(), [".hidden.tif"]);
        for none in ["*.img", "none/*.tif", "*/none.tif", "a.tif/*"] {
            assert!(find(none).unwrap_err().starts_with("no file matches "));
        }
        assert!(find("**/*").unwrap_err().starts_with("more than 4 files "));
        assert!(!is_pattern("https://host/a.tif?b=*") && !is_pattern("a.tif"));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_can_have_a_star_in_its_name() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a*.tif");
        fs::write(&path, "").unwrap();
        assert!(!is_pattern(path.to_str().unwrap()));
    }
}
