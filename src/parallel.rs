//! Bounded deterministic multi-core execution helpers.
//!
//! Thread count resolution honors explicit overrides first, then `SKARVE_THREADS`,
//! then single-thread environment pins (`OMP_NUM_THREADS=1`, `GDAL_NUM_THREADS=1`)
//! so single-threaded test suites and benchmarks remain strictly single-threaded
//! while interactive and production callers automatically utilize available cores.
use crate::model::check_cancel;
use anyhow::Result;
use rayon::prelude::*;
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

pub const MAX_THREADS: usize = 64;

fn available_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, MAX_THREADS)
}

fn parse_thread_env(name: &str) -> Option<usize> {
    let raw = std::env::var(name).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("auto") || trimmed.eq_ignore_ascii_case("all_cpus") {
        return Some(available_cpus());
    }
    let parsed = trimmed.parse::<usize>().ok()?;
    if parsed == 0 {
        Some(available_cpus())
    } else {
        Some(parsed.clamp(1, MAX_THREADS))
    }
}

/// Resolve the effective worker count for CPU-bound tile/zone execution.
pub fn effective_threads(explicit: Option<usize>) -> usize {
    if let Some(n) = explicit {
        return n.clamp(1, MAX_THREADS);
    }
    if let Some(n) = parse_thread_env("SKARVE_THREADS") {
        return n;
    }
    if let Some(n) = parse_thread_env("OMP_NUM_THREADS") {
        return n;
    }
    if let Some(n) = parse_thread_env("GDAL_NUM_THREADS") {
        return n;
    }
    available_cpus()
}

fn pool_for(threads: usize) -> Result<Arc<rayon::ThreadPool>> {
    static POOLS: OnceLock<Mutex<HashMap<usize, Arc<rayon::ThreadPool>>>> = OnceLock::new();
    let map = POOLS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().expect("thread pool cache mutex poisoned");
    if let Some(pool) = guard.get(&threads) {
        return Ok(Arc::clone(pool));
    }
    let pool = Arc::new(
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(move |i| format!("skarve-w{threads}-{i}"))
            .build()
            .map_err(|e| anyhow::anyhow!("failed to build worker thread pool: {e}"))?,
    );
    guard.insert(threads, Arc::clone(&pool));
    Ok(pool)
}

/// Run a closure inside a bounded worker pool (or directly on the calling thread when `threads <= 1`).
pub fn install<R: Send>(threads: usize, f: impl FnOnce() -> R + Send) -> Result<R> {
    let threads = threads.clamp(1, MAX_THREADS);
    if threads <= 1 {
        return Ok(f());
    }
    let pool = pool_for(threads)?;
    Ok(pool.install(f))
}

/// Execute `count` indexed tasks deterministically, preserving index order `0..count`.
/// Stops cooperatively if `cancel` is raised or any task returns `Err`.
pub fn map_indexed<T, F>(threads: usize, count: usize, cancel: &AtomicBool, f: F) -> Result<Vec<T>>
where
    T: Send,
    F: Fn(usize) -> Result<T> + Sync + Send,
{
    if count == 0 {
        return Ok(Vec::new());
    }
    let workers = threads.min(count).clamp(1, MAX_THREADS);
    if workers <= 1 {
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            check_cancel(cancel)?;
            out.push(f(i)?);
        }
        return Ok(out);
    }
    let failed = AtomicBool::new(false);
    // `None` marks a task that was skipped because another one had failed.
    let results: Vec<Option<Result<T>>> = install(workers, || {
        (0..count)
            .into_par_iter()
            .map(|i| {
                if failed.load(Ordering::Relaxed) {
                    return None;
                }
                let result = check_cancel(cancel).and_then(|()| f(i));
                if result.is_err() {
                    failed.store(true, Ordering::Relaxed);
                }
                Some(result)
            })
            .collect()
    })?;
    check_cancel(cancel)?;
    let mut out = Vec::with_capacity(count);
    for result in results.into_iter().flatten() {
        out.push(result?);
    }
    anyhow::ensure!(out.len() == count, "a worker task was skipped");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread::sleep, time::Duration};

    #[test]
    fn a_failure_is_reported_with_its_cause() {
        // The task in the middle fails while tasks before it have yet to start.
        let error = map_indexed(4, 64, &AtomicBool::new(false), |i| {
            sleep(Duration::from_millis(2));
            anyhow::ensure!(i != 32, "the cause");
            Ok(i)
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "the cause");
    }

    #[test]
    fn results_keep_their_order_and_cancellation_wins() {
        let cancel = AtomicBool::new(false);
        let doubled = map_indexed(4, 100, &cancel, |i| Ok(2 * i)).unwrap();
        assert!(doubled.iter().enumerate().all(|(i, &value)| value == 2 * i));
        let error = map_indexed(4, 64, &cancel, |i| {
            cancel.store(true, Ordering::Relaxed);
            anyhow::bail!("task {i} failed") as Result<()>
        })
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            check_cancel(&cancel).unwrap_err().to_string()
        );
    }
}
