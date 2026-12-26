//! Files on this computer that stay open, and the files of a mosaic, of which only some do: a
//! program can often have no more than 1024 files open at the same time, and 256 on a Mac.
use crate::io::read_exact_at;
use anyhow::{Context, Result};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
};

/// How many files of a mosaic stay open.
const MOST: usize = 64;

/// A file that can be read by several threads at the same time.
pub(crate) struct OpenFile {
    path: PathBuf,
    state: State,
}

enum State {
    StaysOpen(Arc<File>),
    /// It has a number among these files, and is opened again if it was closed.
    OneOf(Arc<OpenFiles>, usize),
}

/// Those that were used last out of many files.
pub(crate) struct OpenFiles {
    /// To tell the files apart.
    count: AtomicUsize,
    /// The one that was used last is at the end.
    open: Mutex<Vec<(usize, Arc<File>)>>,
}

impl OpenFile {
    pub fn new(path: &Path, file: File) -> Self {
        Self {
            path: path.to_owned(),
            state: State::StaysOpen(Arc::new(file)),
        }
    }

    /// Close the file when others are used instead.
    pub fn join(&mut self, others: &Arc<OpenFiles>) {
        let number = others.count.fetch_add(1, Ordering::Relaxed);
        let state = State::OneOf(Arc::clone(others), number);
        if let State::StaysOpen(file) = std::mem::replace(&mut self.state, state) {
            others.keep(number, &file);
        }
    }

    pub fn read_exact_at(&self, offset: u64, bytes: &mut [u8]) -> Result<()> {
        read_exact_at(&*self.get()?, offset, bytes)
    }

    /// The file itself, which stays open as long as somebody has the result.
    pub fn get(&self) -> Result<Arc<File>> {
        let (others, number) = match &self.state {
            State::StaysOpen(file) => return Ok(Arc::clone(file)),
            State::OneOf(others, number) => (others, *number),
        };
        if let Some(file) = others.find(number) {
            return Ok(file);
        }
        let file = File::open(&self.path);
        let file = file.with_context(|| format!("cannot open {}", self.path.display()))?;
        let file = Arc::new(file);
        others.keep(number, &file);
        Ok(file)
    }
}

impl OpenFiles {
    pub fn new() -> Self {
        Self {
            count: AtomicUsize::new(0),
            open: Mutex::default(),
        }
    }

    fn find(&self, number: usize) -> Option<Arc<File>> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let place = open.iter().rposition(|(other, _)| *other == number)?;
        // Mostly it is the last one.
        open[place..].rotate_left(1);
        open.last().map(|(_, file)| Arc::clone(file))
    }

    fn keep(&self, number: usize, file: &Arc<File>) {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        // Another thread can have opened it at the same time.
        open.retain(|(other, _)| *other != number);
        if open.len() >= MOST {
            open.remove(0);
        }
        open.push((number, Arc::clone(file)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_some_of_many_files_stay_open() {
        let folder = tempfile::tempdir().unwrap();
        let others = Arc::new(OpenFiles::new());
        let mut files = Vec::new();
        for i in 0..3 * MOST {
            let path = folder.path().join(i.to_string());
            std::fs::write(&path, [i as u8; 4]).unwrap();
            let mut file = OpenFile::new(&path, File::open(&path).unwrap());
            file.join(&others);
            files.push(file);
        }
        let open = || others.open.lock().unwrap().len();
        assert_eq!(open(), MOST);
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let files = &files;
                scope.spawn(move || {
                    for step in 0..20 * MOST {
                        let i = (step * (thread + 1) + thread) % files.len();
                        let mut bytes = [0; 2];
                        files[i].read_exact_at(1, &mut bytes).unwrap();
                        assert_eq!(bytes, [i as u8; 2]);
                    }
                });
            }
        });
        assert_eq!(open(), MOST);
        // The last ones that were used are still open.
        files[0].read_exact_at(0, &mut [0]).unwrap();
        for file in 0..2 {
            std::fs::remove_file(folder.path().join(file.to_string())).unwrap();
        }
        assert!(files[0].read_exact_at(0, &mut [0]).is_ok() || cfg!(windows));
    }
}
