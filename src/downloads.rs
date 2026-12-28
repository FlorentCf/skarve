//! Parts of files on a server that are downloaded before they are needed.
//!
//! A thread says which parts it is going to need, and gets them with several requests at the same
//! time. They stay in memory as long as it holds them. If several threads need a part, only one
//! of them downloads it.
use crate::{
    model::check_cancel,
    parallel::{Permit, Permits},
    source::{Ahead, Held, Wanted},
};
use anyhow::{Error, Result};
use std::{
    collections::HashMap,
    hash::Hash,
    ops::Range,
    sync::{
        Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, Weak,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

/// Stack of a thread that mostly waits for a server.
pub(crate) const STACK_BYTES: usize = 256 << 10;

/// The first byte, and how many.
pub(crate) type Bytes = (u64, u64);

/// A request, and where the parts that it is for are in the answer.
pub(crate) struct Order<K, R> {
    pub request: R,
    pub parts: Vec<(K, Range<usize>)>,
}

/// Merge byte ranges into disjoint intervals sorted by start offset.
pub(crate) fn merge_ranges(mut ranges: Vec<Bytes>) -> Vec<Bytes> {
    ranges.sort_unstable_by_key(|&(off, _)| off);
    let mut merged: Vec<Bytes> = Vec::with_capacity(ranges.len());
    for (off, len) in ranges {
        if len == 0 {
            continue;
        }
        let end = off.saturating_add(len);
        if let Some(last) = merged.last_mut() {
            let last_end = last.0.saturating_add(last.1);
            if off <= last_end {
                last.1 = end.max(last_end) - last.0;
                continue;
            }
        }
        merged.push((off, len));
    }
    merged
}

/// Ask for parts of a file with few requests. One can bring at most `most` bytes, or one part, and
/// up to `gap` bytes between two parts that nobody needs.
pub(crate) fn join<K>(parts: Vec<(Bytes, K)>, gap: u64, most: u64) -> Vec<Order<K, Bytes>> {
    join_avoiding(parts, gap, most, &[])
}

/// Like [`join`], without bridging gaps across `occupied` disjoint sorted byte ranges that are
/// already cached, in flight, or claimed by another concurrent batch.
pub(crate) fn join_avoiding<K>(
    mut parts: Vec<(Bytes, K)>,
    gap: u64,
    most: u64,
    occupied: &[Bytes],
) -> Vec<Order<K, Bytes>> {
    parts.sort_by_key(|(bytes, _)| *bytes);
    let mut orders: Vec<Order<K, Bytes>> = Vec::new();
    for ((offset, length), key) in parts {
        let end = offset + length;
        if let Some(Order { request, parts }) = orders.last_mut() {
            let (first, before) = (request.0, request.0 + request.1);
            let after = end.max(before);
            let crosses_occupied = offset > before && !occupied.is_empty() && {
                let idx = occupied.partition_point(|&(occ_off, occ_len)| {
                    occ_off.saturating_add(occ_len) <= before
                });
                occupied
                    .get(idx)
                    .is_some_and(|&(occ_off, _)| occ_off < offset)
            };
            if !crosses_occupied && offset <= before.saturating_add(gap) && after - first <= most {
                request.1 = after - first;
                parts.push((key, (offset - first) as usize..(end - first) as usize));
                continue;
            }
        }
        orders.push(Order {
            request: (offset, length),
            parts: vec![(key, 0..length as usize)],
        });
    }
    orders
}

enum State<A> {
    OnItsWay,
    /// Where it is in an answer, unless nobody holds that any more.
    Here(Weak<A>, Range<usize>),
}

/// The parts that threads hold or wait for, by name. `A` is the answer to a request.
pub(crate) struct Downloads<K, A> {
    /// For requests at the same time.
    permits: Arc<Permits>,
    parts: Mutex<Parts<K, A>>,
    changed: Condvar,
}

struct Parts<K, A> {
    known: HashMap<K, State<A>>,
    /// Forget those that nobody holds when there are so many.
    limit: usize,
}

impl<K: Clone + Eq + Hash + Send + Sync, A: Send + Sync + 'static> Downloads<K, A> {
    pub fn new(permits: Arc<Permits>) -> Self {
        Self {
            permits,
            parts: Mutex::new(Parts {
                known: HashMap::new(),
                limit: 1024,
            }),
            changed: Condvar::new(),
        }
    }

    /// Share a limit for requests at the same time with others.
    pub fn share(&mut self, permits: &Arc<Permits>) {
        self.permits = Arc::clone(permits);
    }

    fn lock(&self) -> MutexGuard<'_, Parts<K, A>> {
        self.parts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A part that somebody holds: an answer, and where the part is in it.
    pub fn find(&self, key: &K) -> Option<(Arc<A>, Range<usize>)> {
        match self.lock().known.get(key)? {
            State::Here(answer, place) => Some((answer.upgrade()?, place.clone())),
            State::OnItsWay => None,
        }
    }

    /// Add parts from an answer that somebody else holds.
    pub fn put(&self, parts: &[(K, Range<usize>)], answer: &Arc<A>) {
        let mut all = self.lock();
        for (key, place) in parts {
            let state = State::Here(Arc::downgrade(answer), place.clone());
            all.known.insert(key.clone(), state);
        }
        drop(all);
        self.changed.notify_all();
    }

    /// Get parts, which stay here as long as the result exists. `plan` says what to ask for to get
    /// those that are missing, and `send` returns the answer to a request. It should stop when its
    /// flag is set, because another one has failed.
    pub fn get<R: Sync>(
        &self,
        mut wanted: Vec<K>,
        cancel: &AtomicBool,
        plan: impl Fn(Vec<K>) -> Result<Vec<Order<K, R>>>,
        send: impl Fn(&R, &AtomicBool) -> Result<Arc<A>> + Sync,
    ) -> Result<Held> {
        let mut held = Held::new();
        while !wanted.is_empty() {
            check_cancel(cancel)?;
            let mut missing = Missing {
                downloads: self,
                keys: Vec::new(),
            };
            let mut parts = self.lock();
            parts.forget_unused();
            wanted.retain(|key| {
                match parts.known.get(key) {
                    Some(State::OnItsWay) => return true,
                    Some(State::Here(answer, _)) => {
                        if let Some(answer) = answer.upgrade() {
                            held.push(answer);
                            return false;
                        }
                    }
                    None => {}
                }
                parts.known.insert(key.clone(), State::OnItsWay);
                missing.keys.push(key.clone());
                false
            });
            if missing.keys.is_empty() {
                if !wanted.is_empty() {
                    // Other threads are downloading the rest.
                    let _ = self.changed.wait_timeout(parts, Duration::from_millis(100));
                }
                continue;
            }
            drop(parts);
            let orders = plan(missing.keys.clone())?;
            let answers = at_once(&self.permits, orders.len(), cancel, |i, failed| {
                let answer = send(&orders[i].request, failed)?;
                self.put(&orders[i].parts, &answer);
                Ok(answer)
            })?;
            held.extend(answers.into_iter().map(|answer| answer as _));
        }
        Ok(held)
    }
}

impl<K: Eq + Hash, A> Parts<K, A> {
    fn forget_unused(&mut self) {
        if self.known.len() < self.limit {
            return;
        }
        self.known.retain(|_, state| match state {
            State::OnItsWay => true,
            State::Here(answer, _) => answer.strong_count() > 0,
        });
        self.limit = 1024 + 2 * self.known.len();
    }
}

/// The parts that a thread has to download. If that fails, others can try.
struct Missing<'a, K: Clone + Eq + Hash + Send + Sync, A: Send + Sync + 'static> {
    downloads: &'a Downloads<K, A>,
    keys: Vec<K>,
}

impl<K: Clone + Eq + Hash + Send + Sync, A: Send + Sync + 'static> Drop for Missing<'_, K, A> {
    fn drop(&mut self) {
        if self.keys.is_empty() {
            return;
        }
        let mut parts = self.downloads.lock();
        for key in &self.keys {
            if let Some(State::OnItsWay) = parts.known.get(key) {
                parts.known.remove(key);
            }
        }
        drop(parts);
        self.downloads.changed.notify_all();
    }
}

/// Do `work` for each number below `count`, on as many threads as there are permits to spare, which
/// mostly wait for a server. The first failure sets the flag that all of them get.
pub(crate) fn at_once<T: Send + Sync>(
    permits: &Permits,
    count: usize,
    cancel: &AtomicBool,
    work: impl Fn(usize, &AtomicBool) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let (next, failed) = (AtomicUsize::new(0), AtomicBool::new(false));
    let failure: Mutex<Option<Error>> = Mutex::new(None);
    let results: Vec<OnceLock<T>> = (0..count).map(|_| OnceLock::new()).collect();
    let take = || {
        let i = (!failed.load(Ordering::Acquire)).then(|| next.fetch_add(1, Ordering::Relaxed));
        i.filter(|&i| i < count)
    };
    let work_on = |i: usize| match work(i, &failed) {
        Ok(result) => drop(results[i].set(result)),
        Err(error) => {
            let mut first = failure.lock().unwrap_or_else(PoisonError::into_inner);
            first.get_or_insert(error);
            failed.store(true, Ordering::Release);
        }
    };
    if count == 0 {
        return Ok(Vec::new());
    }
    let own = permits.take(cancel)?;
    thread::scope(|scope| {
        let help = |i: usize, permit: Permit<'_>| {
            work_on(i);
            while let Some(i) = take() {
                work_on(i);
            }
            drop(permit);
        };
        while let Some(i) = take() {
            while let Some(permit) = permits.take_spare() {
                let Some(i) = take() else { break };
                let thread = thread::Builder::new()
                    .name("skarve-range".into())
                    .stack_size(STACK_BYTES);
                if thread.spawn_scoped(scope, move || help(i, permit)).is_err() {
                    // It takes longer with fewer threads, but works as well.
                    work_on(i);
                    break;
                }
            }
            work_on(i);
        }
    });
    drop(own);
    match failure.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some(error) => Err(error),
        None => {
            let results = results.into_iter().map(OnceLock::into_inner);
            Ok(results.map(|r| r.expect("nothing failed")).collect())
        }
    }
}

/// Download all of some parts, with as many calls as that takes.
pub(crate) fn all_of(
    mut wanted: &[Wanted<'_>],
    download: impl Fn(&[Wanted<'_>]) -> Result<Ahead>,
) -> Result<Ahead> {
    let mut all = Ahead::nothing_for(wanted.len());
    while !wanted.is_empty() {
        let ahead = download(wanted)?;
        all.bytes += ahead.bytes;
        all.held.extend(ahead.held);
        wanted = &wanted[ahead.enough_for.clamp(1, wanted.len())..];
    }
    Ok(all)
}

/// Work on `count` parts in waves. While `work` has one, the next is downloaded: `download` gets the
/// number of the first part, and says for how many its result is enough.
pub(crate) fn in_waves(
    count: usize,
    download: impl Fn(usize) -> Result<Ahead> + Sync,
    mut work: impl FnMut(Range<usize>, Ahead) -> Result<()>,
) -> Result<()> {
    let (mut first, mut ahead) = (0, None);
    while first < count {
        let here = ahead.take().map_or_else(|| download(first), Ok)?;
        let end = (first + here.enough_for.max(1)).min(count);
        ahead = thread::scope(|scope| {
            let next = (end < count).then(|| {
                let thread = thread::Builder::new()
                    .name("skarve-ahead".into())
                    .stack_size(STACK_BYTES);
                thread.spawn_scoped(scope, || download(end))
            });
            work(first..end, here)?;
            match next {
                Some(Ok(next)) => next.join().expect("a download panicked").map(Some),
                // Without a thread, it is downloaded when it is needed.
                Some(Err(_)) | None => Ok(None),
            }
        })?;
        first = end;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{anyhow, ensure};
    use std::{
        sync::{Barrier, atomic::Ordering::SeqCst},
        time::Instant,
    };

    static NEVER: AtomicBool = AtomicBool::new(false);

    fn downloads(at_once: usize) -> Downloads<u64, Vec<u8>> {
        Downloads::new(Arc::new(Permits::new(at_once)))
    }

    /// A request for each part.
    fn one_by_one(keys: Vec<u64>) -> Result<Vec<Order<u64, u64>>> {
        let order = |key| Order {
            request: key,
            parts: vec![(key, 0..8)],
        };
        Ok(keys.into_iter().map(order).collect())
    }

    fn answer(&key: &u64, _: &AtomicBool) -> Result<Arc<Vec<u8>>> {
        Ok(Arc::new(key.to_le_bytes().to_vec()))
    }

    fn number(downloads: &Downloads<u64, Vec<u8>>, key: u64) -> Option<u64> {
        let (answer, place) = downloads.find(&key)?;
        Some(u64::from_le_bytes(answer[place].try_into().unwrap()))
    }

    #[test]
    fn neighbors_are_joined() {
        let parts = [(100, 20), (0, 10), (128, 8), (10, 30), (500, 5), (102, 4)];
        let orders = |gap, most| {
            let parts = parts.iter().map(|&part| (part, part)).collect();
            join(parts, gap, most)
        };
        let joined: Vec<_> = (orders(8, 1000).into_iter())
            .map(|order| (order.request, order.parts))
            .collect();
        assert_eq!(
            joined,
            [
                ((0, 40), vec![((0, 10), 0..10), ((10, 30), 10..40)]),
                (
                    (100, 36),
                    vec![((100, 20), 0..20), ((102, 4), 2..6), ((128, 8), 28..36)]
                ),
                ((500, 5), vec![((500, 5), 0..5)]),
            ]
        );
        let requests = |gap, most| -> Vec<Bytes> {
            let orders = orders(gap, most).into_iter();
            orders.map(|order| order.request).collect()
        };
        assert_eq!(requests(7, 1000), [(0, 40), (100, 20), (128, 8), (500, 5)]);
        assert_eq!(
            requests(8, 35),
            [(0, 10), (10, 30), (100, 20), (128, 8), (500, 5)]
        );
        assert_eq!(requests(400, 1000), [(0, 505)]);
        // A part is asked for as a whole, even if it is large.
        assert_eq!(requests(0, 1).len(), 6);
    }

    #[test]
    fn a_part_is_downloaded_once_while_somebody_holds_it() {
        const THREADS: usize = 8;
        let downloads = downloads(3);
        let [sent, waiting, most] = [const { AtomicUsize::new(0) }; 3];
        let send = |key: &u64, failed: &AtomicBool| {
            sent.fetch_add(1, SeqCst);
            most.fetch_max(waiting.fetch_add(1, SeqCst) + 1, SeqCst);
            // However slow the computer is, three requests are here at the same time.
            let begun = Instant::now();
            while most.load(SeqCst) < 3 && begun.elapsed() < Duration::from_secs(20) {
                thread::sleep(Duration::from_millis(1));
            }
            thread::sleep(Duration::from_millis(5));
            waiting.fetch_sub(1, SeqCst);
            answer(key, failed)
        };
        let (begin, end) = (Barrier::new(THREADS), Barrier::new(THREADS));
        thread::scope(|scope| {
            for i in 0..THREADS as u64 {
                let (downloads, begin, end, send) = (&downloads, &begin, &end, &send);
                scope.spawn(move || {
                    begin.wait();
                    // Two threads need a part, and one of them asks for it twice.
                    let wanted = vec![i, i + 1, i];
                    let held = downloads.get(wanted, &NEVER, one_by_one, send).unwrap();
                    let found = [i, i + 1].map(|key| number(downloads, key));
                    assert_eq!(found, [Some(i), Some(i + 1)]);
                    end.wait();
                    drop(held);
                });
            }
        });
        assert_eq!((sent.load(SeqCst), most.load(SeqCst)), (THREADS + 1, 3));
        // Now nobody holds them.
        assert_eq!(number(&downloads, 1), None);
        let held = downloads.get(vec![1], &NEVER, one_by_one, send).unwrap();
        assert_eq!(number(&downloads, 1), Some(1));
        assert_eq!(sent.load(SeqCst), THREADS + 2);
        drop(held);
    }

    #[test]
    fn a_failure_stops_the_others_and_can_be_repeated() {
        let downloads = downloads(4);
        let stopped = AtomicUsize::new(0);
        let failing = |&key: &u64, failed: &AtomicBool| {
            ensure!(key != 2, "no luck with {key}");
            while !failed.load(SeqCst) {
                thread::yield_now();
            }
            stopped.fetch_add(1, SeqCst);
            Err(anyhow!("cancelled"))
        };
        let wanted = || (0..50).collect::<Vec<_>>();
        let error = downloads.get(wanted(), &NEVER, one_by_one, failing);
        assert_eq!(error.unwrap_err().to_string(), "no luck with 2");
        assert!(stopped.load(SeqCst) <= 3);
        let held = downloads.get(wanted(), &NEVER, one_by_one, answer).unwrap();
        assert_eq!((held.len(), number(&downloads, 2)), (50, Some(2)));
        let cancelled = AtomicBool::new(true);
        assert!(
            downloads
                .get(vec![99], &cancelled, one_by_one, answer)
                .is_err()
        );
    }

    #[test]
    fn parts_that_nobody_holds_are_forgotten() {
        let downloads = downloads(1);
        for key in 0..10_000 {
            drop(
                downloads
                    .get(vec![key], &NEVER, one_by_one, answer)
                    .unwrap(),
            );
        }
        assert!(downloads.lock().known.len() <= 1100);
    }

    #[test]
    fn work_goes_on_with_a_single_permit() {
        let permits = Permits::new(1);
        let squares = at_once(&permits, 9, &NEVER, |i, _| Ok(i * i)).unwrap();
        assert_eq!(squares, [0, 1, 4, 9, 16, 25, 36, 49, 64]);
        assert!(permits.take_spare().is_some());
        let nothing = at_once(&permits, 0, &NEVER, |i, _| Ok(i)).unwrap();
        assert!(nothing.is_empty());
    }

    #[test]
    fn join_avoiding_never_bridges_occupied_ranges() {
        let occupied = merge_ranges(vec![(0, 65536), (100_000, 4_000), (98_000, 3_000)]);
        assert_eq!(occupied, vec![(0, 65536), (98_000, 6_000)]);
        let parts = vec![
            ((70_000, 2_000), 1usize),
            ((80_000, 2_000), 2usize),
            ((110_000, 2_000), 3usize),
            ((120_000, 2_000), 4usize),
        ];
        let orders = join_avoiding(parts, 256 << 10, 8 << 20, &occupied);
        assert_eq!(orders.len(), 2);
        assert_eq!(orders[0].request, (70_000, 12_000));
        assert_eq!(orders[1].request, (110_000, 12_000));
    }
}
