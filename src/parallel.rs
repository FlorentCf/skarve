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
        Arc, Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicUsize, Ordering},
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

/// Let workers take tasks in the order of their index. Every worker makes its own tools with
/// `prepare`, and turns them into a result with `finish` when no tasks are left.
fn take_turns<W, R: Send>(
    threads: usize,
    count: usize,
    cancel: &AtomicBool,
    prepare: impl Fn() -> Result<W> + Sync,
    run: impl Fn(&mut W, usize) -> Result<()> + Sync,
    finish: impl Fn(W) -> R + Sync,
) -> Result<Vec<R>> {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    // The failure of the first task, so that a message does not depend on the threads.
    let failure: Mutex<Option<(usize, anyhow::Error)>> = Mutex::new(None);
    let work = || {
        let mut tools = None;
        while !failed.load(Ordering::Relaxed) {
            let index = next.fetch_add(1, Ordering::Relaxed);
            if index >= count {
                break;
            }
            let result = check_cancel(cancel).and_then(|()| {
                if tools.is_none() {
                    tools = Some(prepare()?);
                }
                run(tools.as_mut().expect("tools were prepared"), index)
            });
            if let Err(error) = result {
                failed.store(true, Ordering::Relaxed);
                let mut first = failure.lock().unwrap_or_else(PoisonError::into_inner);
                if first.as_ref().is_none_or(|(i, _)| index < *i) {
                    *first = Some((index, error));
                }
            }
        }
        tools.map(&finish)
    };
    let workers = threads.min(count).clamp(1, MAX_THREADS);
    let done = if workers == 1 {
        vec![work()]
    } else {
        pool_for(workers)?.broadcast(|_| work())
    };
    check_cancel(cancel)?;
    match failure.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some((_, error)) => Err(error),
        None => Ok(done.into_iter().flatten().collect()),
    }
}

/// Like [`map_indexed`], for tasks that share expensive tools. Every worker makes its own with
/// `prepare`, and then takes one task after the other in the order of their index.
pub(crate) fn map_with<W, T: Send>(
    threads: usize,
    count: usize,
    cancel: &AtomicBool,
    prepare: impl Fn() -> Result<W> + Sync,
    run: impl Fn(&mut W, usize) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let parts = take_turns(
        threads,
        count,
        cancel,
        || Ok((prepare()?, Vec::new())),
        |(tools, done), index| {
            done.push((index, run(tools, index)?));
            Ok(())
        },
        |(_, done)| done,
    )?;
    let mut done: Vec<(usize, T)> = parts.into_iter().flatten().collect();
    done.sort_unstable_by_key(|(index, _)| *index);
    anyhow::ensure!(done.len() == count, "a worker task was skipped");
    Ok(done.into_iter().map(|(_, result)| result).collect())
}

/// Like [`map_with`], for workers that collect their results in their tools. Which worker does
/// which task is up to chance.
pub(crate) fn collect_with<W: Send>(
    threads: usize,
    count: usize,
    cancel: &AtomicBool,
    prepare: impl Fn() -> Result<W> + Sync,
    run: impl Fn(&mut W, usize) -> Result<()> + Sync,
) -> Result<Vec<W>> {
    take_turns(threads, count, cancel, prepare, run, |tools| tools)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread::sleep, time::Duration};

    #[test]
    fn workers_keep_their_tools_and_results_keep_their_order() {
        let made = AtomicUsize::new(0);
        let results = map_with(
            4,
            100,
            &AtomicBool::new(false),
            || Ok(made.fetch_add(1, Ordering::Relaxed)),
            |_, index| {
                sleep(Duration::from_micros(200));
                Ok(index)
            },
        );
        assert_eq!(results.unwrap(), (0..100).collect::<Vec<_>>());
        assert!(made.into_inner() <= 4);

        let parts = collect_with(
            4,
            100,
            &AtomicBool::new(false),
            || Ok(Vec::new()),
            |tools, index| {
                tools.push(index);
                Ok(())
            },
        );
        let mut all: Vec<usize> = parts.unwrap().into_iter().flatten().collect();
        all.sort_unstable();
        assert_eq!(all, (0..100).collect::<Vec<_>>());

        let failure = map_with(
            4,
            100,
            &AtomicBool::new(false),
            || Ok(()),
            |(), index| {
                anyhow::ensure!(index < 50, "task {index} failed");
                Ok(index)
            },
        );
        assert_eq!(failure.unwrap_err().to_string(), "task 50 failed");

        let cancelled = map_with(
            4,
            9,
            &AtomicBool::new(true),
            || Ok(()),
            |(), index| Ok(index),
        );
        assert!(cancelled.unwrap_err().to_string().contains("cancel"));
    }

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
