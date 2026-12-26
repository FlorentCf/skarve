//! A small file can be made so that it fills the memory. This is where that ends.
use anyhow::{Result, ensure};
use std::sync::atomic::{AtomicU64, Ordering};

/// Bytes that a file may become, however small it is.
const FREE_BYTES: u64 = 1 << 30;
/// How many times larger a file may become if that is more.
const MOST_GROWTH: u64 = 100;

/// Counts what a file becomes in memory.
#[derive(Debug)]
pub(super) struct Growth {
    file: u64,
    so_far: AtomicU64,
}

impl Growth {
    /// For a file with so many bytes.
    pub fn of(file: u64) -> Self {
        Self {
            file,
            so_far: AtomicU64::new(0),
        }
    }

    pub fn most(&self) -> u64 {
        FREE_BYTES.max(self.file.saturating_mul(MOST_GROWTH))
    }

    /// Count so many more bytes. Fails if that is too much.
    pub fn add(&self, bytes: u64) -> Result<()> {
        let before = self.so_far.fetch_add(bytes, Ordering::Relaxed);
        ensure!(
            before.saturating_add(bytes) <= self.most(),
            "it would take more than {} MiB of memory, although it has only {} bytes",
            self.most() >> 20,
            self.file
        );
        Ok(())
    }

    /// Release bytes counted for a speculative buffer that was discarded.
    pub fn release(&self, bytes: u64) {
        if bytes > 0 {
            let _ = self
                .so_far
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |cur| {
                    Some(cur.saturating_sub(bytes))
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_files_cannot_become_very_large() {
        let growth = Growth::of(1000);
        for _ in 0..4 {
            growth.add(FREE_BYTES / 4).unwrap();
        }
        let error = growth.add(1).unwrap_err().to_string();
        let expected =
            "it would take more than 1024 MiB of memory, although it has only 1000 bytes";
        assert_eq!(error, expected);
        // A large one can, and no number is too large to be counted.
        let growth = Growth::of(1 << 30);
        growth.add(100 << 30).unwrap();
        assert!(growth.add(1).is_err());
        assert!(Growth::of(1).add(u64::MAX).is_err());
        assert_eq!(Growth::of(u64::MAX).most(), u64::MAX);
    }
}
