//! Decoded chunks that are too large for the ordinary cache of a raster.
//!
//! The threads of a query mostly need different rows of the same chunk. The first one decodes it,
//! and the others wait for that instead of decoding it as well.
use crate::model::check_cancel;
use anyhow::Result;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
};

/// Size above which chunks are shared like this. Tests do not need large files for it.
pub(crate) const LARGE_CHUNK_BYTES: usize = if cfg!(test) { 64 << 10 } else { 8 << 20 };
/// Largest chunk that is supported, and the most memory for all shared chunks that are decoded at
/// the same time.
pub(crate) const MAX_CHUNK_BYTES: usize = 1 << 30;

/// Pixels of a part, if a chunk is used in parts.
const PART_PIXELS: usize = LARGE_CHUNK_BYTES / 16;

/// How many rows of a chunk to use at a time. Unless there is only one chunk in a column, all
/// parts have the same number of rows.
pub(crate) fn part_rows(width: usize, height: usize, only_one: bool) -> usize {
    let wanted = (PART_PIXELS / width.max(1)).max(16).min(height);
    if only_one {
        return wanted;
    }
    let mut divisors = (1..=wanted).rev().filter(|rows| height % rows == 0);
    divisors.next().unwrap_or(height)
}

/// Which chunk of a raster it is.
pub(crate) type ChunkKey = [usize; 3];

/// Access of a raster to the shared chunks.
pub(crate) struct LargeChunks {
    /// Tells apart the chunks of different rasters.
    raster: u64,
    /// Queries that run at the moment. Nothing is kept without one.
    queries: AtomicUsize,
    store: &'static Store,
}

struct Store {
    /// Most memory for all chunks that are decoded at the same time.
    limit: usize,
    state: Mutex<State>,
    changed: Condvar,
}

struct State {
    /// The chunk that was used last is at the end.
    decoded: VecDeque<(u64, ChunkKey, Arc<Vec<u8>>)>,
    /// Chunks that a thread is decoding, and their sizes.
    pending: Vec<(u64, ChunkKey, usize)>,
}

/// There is only one, so that the files of a mosaic do not need this memory for each.
static STORE: Store = Store::new(MAX_CHUNK_BYTES);

impl Store {
    const fn new(limit: usize) -> Self {
        Self {
            limit,
            state: Mutex::new(State {
                decoded: VecDeque::new(),
                pending: Vec::new(),
            }),
            changed: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for LargeChunks {
    fn default() -> Self {
        Self::within(&STORE)
    }
}

impl LargeChunks {
    fn within(store: &'static Store) -> Self {
        static RASTERS: AtomicU64 = AtomicU64::new(0);
        Self {
            raster: RASTERS.fetch_add(1, Ordering::Relaxed),
            queries: AtomicUsize::new(0),
            store,
        }
    }

    pub fn begin_query(&self) {
        self.queries.fetch_add(1, Ordering::SeqCst);
    }

    pub fn end_query(&self) {
        if self.queries.fetch_sub(1, Ordering::SeqCst) > 1 {
            return;
        }
        let mut state = self.store.lock();
        // Another query can have begun.
        if self.queries.load(Ordering::SeqCst) == 0 {
            let decoded = std::mem::take(&mut state.decoded).into_iter();
            let (old, others) = decoded.partition(|(raster, ..)| *raster == self.raster);
            state.decoded = others;
            drop(state);
            drop(old);
        }
    }

    /// Whether there is a query, see [`begin_query`](Self::begin_query).
    pub fn is_queried(&self) -> bool {
        self.queries.load(Ordering::SeqCst) > 0
    }

    /// Whether to use [`get`](Self::get) for a chunk with so many decoded bytes.
    pub fn are_shared(&self, bytes: usize) -> bool {
        bytes > LARGE_CHUNK_BYTES && self.is_queried()
    }

    /// Whether a chunk is decoded at the moment.
    pub fn has(&self, key: ChunkKey) -> bool {
        let state = self.store.lock();
        let mut decoded = state.decoded.iter();
        decoded.any(|(raster, known, _)| (*raster, *known) == (self.raster, key))
    }

    /// Get a chunk that has `bytes` decoded bytes. Returns whether this call decoded it.
    pub fn get(
        &self,
        key: ChunkKey,
        bytes: usize,
        cancel: &AtomicBool,
        decode: impl FnOnce() -> Result<Arc<Vec<u8>>>,
    ) -> Result<(Arc<Vec<u8>>, bool)> {
        let (store, raster) = (self.store, self.raster);
        let mut state = store.lock();
        loop {
            check_cancel(cancel)?;
            let same = |(r, k, _): &(u64, ChunkKey, _)| (*r, *k) == (raster, key);
            let found = state.decoded.iter().position(same);
            if let Some(found) = found.and_then(|i| state.decoded.remove(i)) {
                let chunk = Arc::clone(&found.2);
                state.decoded.push_back(found);
                return Ok((chunk, false));
            }
            let is_pending = state
                .pending
                .iter()
                .any(|(r, k, _)| (*r, *k) == (raster, key));
            if !is_pending && state.make_room(bytes, store.limit) {
                break;
            }
            // Something is pending, so this ends when that is done.
            let woken = store.changed.wait(state);
            state = woken.unwrap_or_else(PoisonError::into_inner);
        }
        state.pending.push((raster, key, bytes));
        drop(state);

        let pending = Pending { store, raster, key };
        let chunk = decode()?;
        let mut state = store.lock();
        if self.queries.load(Ordering::SeqCst) > 0 {
            state.decoded.push_back((raster, key, Arc::clone(&chunk)));
        }
        drop(state);
        drop(pending);
        Ok((chunk, true))
    }
}

impl State {
    /// Drop old chunks until `bytes` more fit in. Returns `false` if that has to wait.
    fn make_room(&mut self, bytes: usize, limit: usize) -> bool {
        let decoded = self.decoded.iter().map(|(.., chunk)| chunk.len());
        let mut used: usize = decoded.chain(self.pending.iter().map(|(.., n)| *n)).sum();
        while used + bytes > limit {
            // Dropping a chunk that is in use would not free memory.
            let unused = |(.., chunk): &(_, _, Arc<Vec<u8>>)| Arc::strong_count(chunk) == 1;
            let Some(i) = self.decoded.iter().position(unused) else {
                // One chunk is always possible, so that threads never wait for each other.
                return self.pending.is_empty();
            };
            if let Some((.., chunk)) = self.decoded.remove(i) {
                used -= chunk.len();
            }
        }
        true
    }
}

/// Takes a chunk off the list when it is decoded, or when that fails.
struct Pending {
    store: &'static Store,
    raster: u64,
    key: ChunkKey,
}

impl Drop for Pending {
    fn drop(&mut self) {
        let mut state = self.store.lock();
        (state.pending).retain(|(raster, key, _)| (*raster, *key) != (self.raster, self.key));
        drop(state);
        self.store.changed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Barrier, atomic::Ordering::SeqCst};

    fn store(limit: usize) -> &'static Store {
        Box::leak(Box::new(Store::new(limit)))
    }

    #[test]
    fn parts_have_equal_heights_that_fit_the_chunk() {
        assert_eq!(PART_PIXELS, 4096);
        assert_eq!(part_rows(100, 1000, true), 40);
        assert_eq!(part_rows(100, 1000, false), 40);
        assert_eq!(part_rows(90, 1000, true), 45);
        assert_eq!(part_rows(90, 1000, false), 40);
        assert_eq!(part_rows(512, 512, false), 16);
        assert_eq!(part_rows(64, 64, false), 64);
        assert_eq!(part_rows(1 << 20, 4, true), 4);
        assert_eq!(part_rows(100, 1009, false), 1);
    }

    #[test]
    fn each_chunk_is_decoded_once_and_memory_is_bounded() {
        const THREADS: usize = 8;
        let store = store(250);
        let rasters = [LargeChunks::within(store), LargeChunks::within(store)];
        let never = AtomicBool::new(false);
        let [decoded, held, most] = [const { AtomicUsize::new(0) }; 3];
        let get = |step: usize| {
            let (raster, chunk) = (step % 2, step / 2);
            let value = (100 * raster + chunk) as u8;
            let found = rasters[raster].get([chunk, 0, 0], 100, &never, || {
                decoded.fetch_add(1, SeqCst);
                most.fetch_max(held.fetch_add(1, SeqCst) + 1, SeqCst);
                std::thread::yield_now();
                held.fetch_sub(1, SeqCst);
                Ok(Arc::new(vec![value; 100]))
            });
            assert!(found.unwrap().0.iter().all(|&b| b == value));
        };
        rasters.iter().for_each(LargeChunks::begin_query);

        // All threads need the same chunk at a time.
        let together = Barrier::new(THREADS);
        std::thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| {
                    for step in 0..40 {
                        together.wait();
                        get(step);
                    }
                });
            }
        });
        assert_eq!(decoded.load(SeqCst), 40);

        // Each thread needs another one, more than are kept.
        std::thread::scope(|scope| {
            for thread in 0..THREADS {
                scope.spawn(move || (0..100).for_each(|step| get((step + thread) % 40)));
            }
        });
        assert!((1..=2).contains(&most.load(SeqCst)));
        assert!((1..=2).contains(&store.lock().decoded.len()));
        rasters[0].end_query();
        let decoded = |raster: &LargeChunks| {
            let state = store.lock();
            let mut rasters = state.decoded.iter().map(|chunk| chunk.0);
            rasters.any(|r| r == raster.raster)
        };
        get(1);
        assert!(!decoded(&rasters[0]) && decoded(&rasters[1]));
        rasters[1].end_query();
        assert!(!decoded(&rasters[1]));
    }

    #[test]
    fn a_failure_does_not_block_other_threads() {
        let (chunks, never) = (LargeChunks::within(store(100)), AtomicBool::new(false));
        chunks.begin_query();
        let fail = || anyhow::bail!("broken");
        assert!(chunks.get([1; 3], 10, &never, fail).is_err());
        let good = || Ok(Arc::new(vec![7; 10]));
        assert!(chunks.get([1; 3], 10, &never, good).unwrap().1);
        assert!(!chunks.get([1; 3], 10, &never, good).unwrap().1);
        let stopped = AtomicBool::new(true);
        assert!(chunks.get([1; 3], 10, &stopped, good).is_err());
    }
}
