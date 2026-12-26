//! Rasters on a server: many downloads at the same time, and nothing is read before it is here.
use super::*;
use crate::source::{Ahead, Held, Wanted};
use anyhow::bail;
use std::{
    collections::HashMap,
    ops::RangeInclusive,
    sync::{Arc, Condvar, Weak, atomic::Ordering::SeqCst},
    time::Duration,
};

/// A band in a window.
type Part = ([usize; 4], usize);

/// How many threads do something at the moment, and how many did at most.
#[derive(Default)]
pub struct Busy {
    now: AtomicUsize,
    most: AtomicUsize,
}

impl Busy {
    fn with<T>(&self, work: impl FnOnce() -> T) -> T {
        self.most
            .fetch_max(self.now.fetch_add(1, SeqCst) + 1, SeqCst);
        let result = work();
        self.now.fetch_sub(1, SeqCst);
        result
    }
    pub fn most(&self) -> usize {
        self.most.load(SeqCst)
    }
}

/// The same raster on a server that allows so many requests at the same time.
pub struct Remote {
    source: Arc<Source>,
    requests: usize,
    /// Most parts that a download brings.
    parts: usize,
    /// The parts that were downloaded, and whether somebody holds them.
    here: Mutex<HashMap<Part, Weak<Part>>>,
    pub reading: Busy,
    waiting: Busy,
    /// The first downloads take until so many of them wait.
    crowd: usize,
    grown: Condvar,
    downloads: AtomicUsize,
    /// Those that fail.
    failing: Option<RangeInclusive<usize>>,
}

impl Remote {
    pub fn new(source: &Arc<Source>, requests: usize, parts: usize) -> Self {
        Self {
            source: Arc::clone(source),
            requests,
            parts,
            here: Mutex::default(),
            reading: Busy::default(),
            waiting: Busy::default(),
            crowd: 1,
            grown: Condvar::new(),
            downloads: AtomicUsize::new(0),
            failing: None,
        }
    }

    /// These pixels must be in a part that is here, and somebody has to hold it.
    fn check(&self, window: [usize; 4], bands: &[usize]) {
        let here = lock(&self.here);
        let [x, y, width, height] = window;
        let contains = |[left, top, columns, rows]: [usize; 4]| {
            left <= x && x + width <= left + columns && top <= y && y + height <= top + rows
        };
        for &wanted in bands {
            let is_here = here.iter().any(|(&(part, band), held)| {
                band == wanted && contains(part) && held.strong_count() > 0
            });
            assert!(is_here, "band {wanted} of {window:?} is not here");
        }
    }
}

impl WindowSource for Remote {
    fn metadata(&self) -> &RasterMetadata {
        self.source.metadata()
    }
    fn verify_immutable(&self) -> Result<()> {
        Ok(())
    }
    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        self.source.native_tile_grid()
    }
    fn requests_at_once(&self) -> usize {
        self.requests
    }

    fn download(&self, wanted: &[Wanted<'_>], _: usize, _: &AtomicBool) -> Result<Ahead> {
        assert!(!wanted.is_empty());
        let number = self.downloads.fetch_add(1, SeqCst);
        let here = lock(&self.here);
        let (mut here, time) = self.waiting.with(|| {
            self.grown.notify_all();
            let is_alone = |_: &mut _| self.waiting.most() < self.crowd;
            let most = Duration::from_secs(20);
            self.grown.wait_timeout_while(here, most, is_alone).unwrap()
        });
        assert!(!time.timed_out(), "only {} wait", self.waiting.most());
        if (self.failing.iter()).any(|failing| failing.contains(&number)) {
            bail!("download {number} failed");
        }
        let enough_for = wanted.len().min(self.parts);
        let mut held = Held::new();
        for part in &wanted[..enough_for] {
            for &band in part.bands {
                let part = (part.window, band);
                let known = here.get(&part).and_then(Weak::upgrade);
                let known = known.unwrap_or_else(|| Arc::new(part));
                here.insert(part, Arc::downgrade(&known));
                held.push(known);
            }
        }
        Ok(Ahead {
            enough_for,
            bytes: 1,
            held,
        })
    }

    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        most: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        self.check([x, y, width, height], indices);
        self.reading.with(|| {
            self.source
                .read_selected_window_cancellable(x, y, width, height, indices, most, cancel)
        })
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: Wanted<'_>,
        nodata: &[f64],
        most: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.check(wanted.window, wanted.bands);
        self.reading.with(|| {
            self.source
                .scan_native_tile(tile_y, tile_x, wanted, nodata, most, cancel, visitor)
        })
    }
}

/// So many zones that there is work for many threads.
fn zones() -> Vec<Value> {
    let place = |i: usize, step: usize| (i * step % 63) as f64 + 0.5;
    (0..6000)
        .map(|i| square(place(i, 5), place(i / 63, 11), 0.9))
        .collect()
}

#[test]
fn many_threads_wait_for_a_server_and_few_compute() {
    let cancel = AtomicBool::new(false);
    let (source, zones) = (Arc::new(numbered(64, 64, "LOCAL")), zones());
    let table = run(&query(&*source, &zones, &cancel)).unwrap();
    for (threads, requests, workers) in [(1, 8, 8), (3, 8, 8), (2, 2, 4), (1, 1, 1)] {
        let mut remote = Remote::new(&source, requests, 7);
        remote.crowd = workers;
        let mut query = query(&remote, &zones, &cancel);
        query.threads = Some(threads);
        assert_eq!(bits(&run(&query).unwrap()), bits(&table));
        assert_eq!(remote.waiting.most(), workers);
        assert!((1..=threads).contains(&remote.reading.most()));
    }
}

#[test]
fn a_failed_download_ends_a_query() {
    let cancel = AtomicBool::new(false);
    let (source, zones) = (Arc::new(numbered(64, 64, "LOCAL")), zones());
    for first in [0, 1, 30] {
        let mut remote = Remote::new(&source, 8, 7);
        remote.failing = Some(first..=usize::MAX);
        let error = run(&query(&remote, &zones, &cancel)).unwrap_err();
        let error = format!("{error:#}");
        assert!(error.starts_with("download ") && error.ends_with(" failed"));
        // One for each worker.
        assert!(remote.downloads.load(SeqCst) <= first + 8);
    }
}
