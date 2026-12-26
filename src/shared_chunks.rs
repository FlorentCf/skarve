//! Decoded chunks that several tiles need, so that each chunk is decoded once.
//!
//! These are chunks that are too large for the ordinary cache of a raster, and all chunks of the
//! files of a mosaic, whose tiles are mostly not those of the files. The threads of a query often
//! need different pixels of the same chunk. The first one decodes it, and the others wait for that
//! instead of decoding it as well.
use crate::{model::check_cancel, per_process::PerProcess};
use anyhow::Result;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

/// Size above which the chunks of any raster are shared. Tests do not need large files for it.
pub(crate) const LARGE_CHUNK_BYTES: usize = if cfg!(test) { 64 << 10 } else { 8 << 20 };
/// Largest chunk that is supported, and the memory for all large chunks that are decoded at the same
/// time. There can only be more if threads use that many: each can always get the next one it needs.
pub(crate) const MAX_CHUNK_BYTES: usize = 1 << 30;
/// Memory for the smaller chunks of a mosaic during a query, and from one query to the next.
const SMALL_CHUNKS_BYTES: usize = if cfg!(test) { 4 << 20 } else { 256 << 20 };
pub(crate) const KEPT_CHUNKS_BYTES: usize = if cfg!(test) { 1 << 20 } else { 64 << 20 };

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

/// Rasters that are queried together: the files of a mosaic, or only one raster.
pub(crate) struct Family {
    id: u64,
    /// How many rasters it has got, to tell their chunks apart.
    members: AtomicUsize,
    /// Queries that run at the moment.
    queries: AtomicUsize,
    /// For chunks that are not large, if there are several rasters.
    small: Option<Store>,
    /// For large ones, if that is not [`LARGE_CHUNKS`].
    large: Option<Arc<Store>>,
}

impl Family {
    fn new(large: Option<Arc<Store>>, small: Option<Store>) -> Self {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        Self {
            id: COUNT.fetch_add(1, Ordering::Relaxed),
            members: AtomicUsize::new(0),
            queries: AtomicUsize::new(0),
            small,
            large,
        }
    }

    /// For the files of a mosaic.
    pub fn of_many() -> Self {
        Self::new(None, Some(Store::new(SMALL_CHUNKS_BYTES)))
    }

    fn large(&self) -> &Store {
        self.large.as_deref().unwrap_or_else(|| LARGE_CHUNKS.get())
    }
}

/// Access of a raster to the chunks that its threads share.
pub(crate) struct SharedChunks {
    family: Arc<Family>,
    member: usize,
}

struct Store {
    /// Most memory for all chunks that are decoded at the same time.
    limit: usize,
    state: Mutex<State>,
    changed: Condvar,
}

/// The family, the raster in it, and the chunk of the raster.
type Key = (u64, usize, ChunkKey);

#[derive(Default)]
struct State {
    /// Each with the time when it was used last.
    decoded: HashMap<Key, (u64, Arc<Vec<u8>>)>,
    by_time: BTreeMap<u64, Key>,
    time: u64,
    /// Chunks that a thread is decoding, and their sizes.
    pending: HashMap<Key, usize>,
    /// Bytes of all these chunks.
    bytes: usize,
}

/// All rasters have the same store for large chunks, so that not each of them needs this memory.
static LARGE_CHUNKS: PerProcess<Store> = PerProcess::new();

impl Default for Store {
    fn default() -> Self {
        Self::new(MAX_CHUNK_BYTES)
    }
}

impl Store {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            state: Mutex::default(),
            changed: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for SharedChunks {
    fn default() -> Self {
        Self::of(&Arc::new(Family::new(None, None)))
    }
}

impl SharedChunks {
    /// For another raster of a family.
    pub fn of(family: &Arc<Family>) -> Self {
        Self {
            member: family.members.fetch_add(1, Ordering::Relaxed),
            family: Arc::clone(family),
        }
    }

    pub fn begin_query(&self) {
        self.family.queries.fetch_add(1, Ordering::SeqCst);
    }

    /// Forget the large chunks after the last query, and most of the others.
    pub fn end_query(&self) {
        let family = &self.family;
        if family.queries.fetch_sub(1, Ordering::SeqCst) > 1 {
            return;
        }
        // Another query can begin in the meantime, and keeps what it uses.
        let is_over = || family.queries.load(Ordering::SeqCst) == 0;
        let mut old = Vec::new();
        let mut state = family.large().lock();
        if is_over() {
            let known = state.decoded.keys().filter(|key| key.0 == family.id);
            for key in known.copied().collect::<Vec<_>>() {
                old.extend(state.remove(&key));
            }
        }
        drop(state);
        if let Some(small) = &family.small {
            let mut state = small.lock();
            if is_over() {
                state.make_room(0, KEPT_CHUNKS_BYTES, &mut old);
            }
        }
    }

    /// Whether there is a query, see [`begin_query`](Self::begin_query).
    pub fn is_queried(&self) -> bool {
        self.family.queries.load(Ordering::SeqCst) > 0
    }

    /// Whether to use [`get`](Self::get) for a chunk with so many decoded bytes.
    pub fn are_shared(&self, bytes: usize) -> bool {
        if bytes > LARGE_CHUNK_BYTES {
            self.is_queried()
        } else {
            self.family.small.is_some()
        }
    }

    fn key(&self, chunk: ChunkKey) -> Key {
        (self.family.id, self.member, chunk)
    }

    fn stores(&self) -> impl Iterator<Item = &Store> {
        (self.family.small.iter()).chain([self.family.large()])
    }

    /// Whether a chunk is decoded at the moment.
    pub fn has(&self, chunk: ChunkKey) -> bool {
        let key = self.key(chunk);
        (self.stores()).any(|store| store.lock().decoded.contains_key(&key))
    }

    /// Get a chunk that has `bytes` decoded bytes. Returns whether this call decoded it.
    pub fn get(
        &self,
        chunk: ChunkKey,
        bytes: usize,
        cancel: &AtomicBool,
        decode: impl FnOnce() -> Result<Arc<Vec<u8>>>,
    ) -> Result<(Arc<Vec<u8>>, bool)> {
        let key = self.key(chunk);
        let small = (self.family.small.as_ref()).filter(|_| bytes <= LARGE_CHUNK_BYTES);
        let store = small.unwrap_or_else(|| self.family.large());
        let limit = if small.is_some() && !self.is_queried() {
            KEPT_CHUNKS_BYTES
        } else {
            store.limit
        };
        let mut old = Vec::new();
        let mut state = store.lock();
        loop {
            check_cancel(cancel)?;
            if let Some(chunk) = state.find(&key) {
                return Ok((chunk, false));
            }
            let is_pending = state.pending.contains_key(&key);
            if !is_pending && state.make_room(bytes, limit, &mut old) {
                break;
            }
            if !old.is_empty() {
                // This takes some time, and others need not wait for it.
                drop(state);
                old.clear();
                state = store.lock();
                continue;
            }
            // Something is pending, so this ends when that is done, unless it is cancelled before.
            let woken = store
                .changed
                .wait_timeout(state, Duration::from_millis(100));
            state = woken.unwrap_or_else(PoisonError::into_inner).0;
        }
        state.pending.insert(key, bytes);
        state.bytes += bytes;
        drop(state);
        drop(old);

        let pending = Pending { store, key };
        let chunk = decode()?;
        // Chunks of a file stay the same, so the smaller ones can also be of use for a later query.
        if small.is_some() || self.is_queried() {
            store.lock().keep(key, &chunk);
        }
        drop(pending);
        Ok((chunk, true))
    }
}

impl State {
    /// Look for a chunk, which is used now.
    fn find(&mut self, key: &Key) -> Option<Arc<Vec<u8>>> {
        let (used, chunk) = self.decoded.get_mut(key)?;
        self.by_time.remove(used);
        self.time += 1;
        *used = self.time;
        self.by_time.insert(self.time, *key);
        Some(Arc::clone(chunk))
    }

    fn keep(&mut self, key: Key, chunk: &Arc<Vec<u8>>) {
        self.time += 1;
        self.bytes += chunk.len();
        self.by_time.insert(self.time, key);
        self.decoded.insert(key, (self.time, Arc::clone(chunk)));
    }

    fn remove(&mut self, key: &Key) -> Option<Arc<Vec<u8>>> {
        let (used, chunk) = self.decoded.remove(key)?;
        self.by_time.remove(&used);
        self.bytes -= chunk.len();
        Some(chunk)
    }

    /// Take out old chunks until `bytes` more fit in. Returns `false` if that has to wait.
    fn make_room(&mut self, bytes: usize, limit: usize, old: &mut Vec<Arc<Vec<u8>>>) -> bool {
        if self.bytes + bytes <= limit {
            return true;
        }
        // Dropping a chunk that is in use would not free memory.
        let mut left = (self.bytes + bytes) - limit;
        let mut unused = Vec::new();
        for key in self.by_time.values() {
            let chunk = &self.decoded[key].1;
            if Arc::strong_count(chunk) == 1 {
                unused.push(*key);
                left = left.saturating_sub(chunk.len());
            }
            if left == 0 {
                break;
            }
        }
        old.extend(unused.iter().filter_map(|key| self.remove(key)));
        // One chunk is always possible, so that threads never wait for each other.
        left == 0 || self.pending.is_empty()
    }
}

/// Takes a chunk off the list when it is decoded, or when that fails.
struct Pending<'a> {
    store: &'a Store,
    key: Key,
}

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        let mut state = self.store.lock();
        let bytes = state.pending.remove(&self.key);
        state.bytes -= bytes.unwrap_or(0);
        drop(state);
        self.store.changed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Barrier, atomic::Ordering::SeqCst};

    /// Rasters that have nothing in common but the memory for large chunks.
    fn rasters(limit: usize, count: usize) -> (Arc<Store>, Vec<SharedChunks>) {
        let store = Arc::new(Store::new(limit));
        let raster = |_| SharedChunks::of(&Arc::new(Family::new(Some(store.clone()), None)));
        let rasters = (0..count).map(raster).collect();
        (store, rasters)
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
        let (store, rasters) = rasters(250, 2);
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
            let found = found.unwrap().0;
            std::thread::sleep(Duration::from_micros(20 * (step % 7) as u64));
            assert!(found.iter().all(|&b| b == value));
        };
        rasters.iter().for_each(SharedChunks::begin_query);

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

        // Each thread needs another one, more than are kept. Those in use can't be dropped.
        std::thread::scope(|scope| {
            for thread in 0..THREADS {
                scope.spawn(move || (0..100).for_each(|step| get((step + thread) % 40)));
            }
        });
        assert!((1..=2).contains(&most.load(SeqCst)));
        assert!((1..=THREADS).contains(&store.lock().decoded.len()));
        (0..40).for_each(get);
        assert_eq!(store.lock().decoded.len(), 2);
        rasters[0].end_query();
        let decoded = |raster: &SharedChunks| (0..20).any(|chunk| raster.has([chunk, 0, 0]));
        get(1);
        assert!(!decoded(&rasters[0]) && decoded(&rasters[1]));
        rasters[1].end_query();
        assert!(!decoded(&rasters[1]));
        let state = store.lock();
        assert_eq!((state.by_time.len(), state.bytes), (0, 0));
    }

    #[test]
    fn a_thread_that_waits_for_another_one_can_be_cancelled() {
        let (_, rasters) = rasters(250, 1);
        let (began, wait_for_begin) = std::sync::mpsc::channel();
        let (end, wait_for_end) = std::sync::mpsc::channel::<()>();
        let get = |cancel: &AtomicBool, decode: &mut dyn FnMut()| {
            let found = rasters[0].get([0; 3], 100, cancel, || {
                decode();
                Ok(Arc::new(vec![1; 100]))
            });
            found.map(|(_, decoded)| decoded)
        };
        std::thread::scope(|scope| {
            let first = scope.spawn(move || {
                get(&AtomicBool::new(false), &mut || {
                    began.send(()).unwrap();
                    wait_for_end.recv().unwrap();
                })
            });
            wait_for_begin.recv().unwrap();
            let cancel = AtomicBool::new(false);
            std::thread::scope(|scope| {
                let second = scope.spawn(|| get(&cancel, &mut || panic!("it is decoded already")));
                std::thread::sleep(Duration::from_millis(20));
                cancel.store(true, SeqCst);
                assert!(second.join().unwrap().is_err());
            });
            end.send(()).unwrap();
            assert!(first.join().unwrap().unwrap());
        });
    }

    #[test]
    fn small_chunks_of_a_mosaic_stay_for_the_next_query() {
        const CHUNK: usize = LARGE_CHUNK_BYTES;
        let family = Arc::new(Family::of_many());
        let files = [SharedChunks::of(&family), SharedChunks::of(&family)];
        let never = AtomicBool::new(false);
        let decodes = |file: usize, chunk: usize, bytes: usize| {
            let decode = || Ok(Arc::new(vec![file as u8; bytes]));
            let (data, decoded) = (files[file].get([chunk, 0, 0], bytes, &never, decode)).unwrap();
            assert_eq!((data.len(), data[0]), (bytes, file as u8));
            decoded
        };
        assert!(files[0].are_shared(CHUNK) && !files[0].are_shared(CHUNK + 1));
        files.iter().for_each(SharedChunks::begin_query);
        assert!(files[0].are_shared(CHUNK + 1));
        assert!(decodes(0, 0, CHUNK) && decodes(1, 0, CHUNK) && decodes(1, 1, CHUNK + 1));
        assert!(!decodes(0, 0, CHUNK) && !decodes(1, 0, CHUNK) && !decodes(1, 1, CHUNK + 1));
        files[0].end_query();
        assert!(!decodes(1, 1, CHUNK + 1));
        files[1].end_query();
        assert!(!files[1].has([1, 0, 0]));
        assert!(!decodes(0, 0, CHUNK) && !decodes(1, 0, CHUNK));

        // Those that were not used for the longest time are dropped.
        let bytes = || family.small.as_ref().unwrap().lock().bytes;
        let (kept, most) = (KEPT_CHUNKS_BYTES / CHUNK, SMALL_CHUNKS_BYTES / CHUNK);
        for chunk in 0..kept + 5 {
            assert_eq!(decodes(0, chunk, CHUNK), chunk > 0);
        }
        assert_eq!(bytes(), KEPT_CHUNKS_BYTES);
        assert!(!files[1].has([0, 0, 0]) && files[0].has([kept + 4, 0, 0]));
        files[0].begin_query();
        for chunk in 0..most + 5 {
            decodes(1, chunk, CHUNK);
        }
        assert_eq!(bytes(), SMALL_CHUNKS_BYTES);
        files[0].end_query();
        assert_eq!(bytes(), KEPT_CHUNKS_BYTES);
    }

    #[test]
    fn a_failure_does_not_block_other_threads() {
        let (chunks, never) = (&rasters(100, 1).1[0], AtomicBool::new(false));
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
