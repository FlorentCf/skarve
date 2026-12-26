//! What the files of a mosaic share, and all rasters of one call, so that many of them do not need
//! much more than one.
use crate::{
    open_files::OpenFiles,
    parallel::Permits,
    shared_chunks::{Family, KEPT_CHUNKS_BYTES},
    source::SharedSource,
};
use serde_json::{Value, json};
use std::sync::Arc;

/// Memory for the last downloads of all files together.
const DOWNLOADS_KEPT: usize = 64 << 20;

/// Shared by rasters that are read together, see
/// [`WindowSource::join`](crate::source::WindowSource::join).
#[doc(hidden)]
#[derive(Clone)]
pub struct Together {
    /// For requests at the same time.
    pub(crate) requests: Arc<Permits>,
    /// Their decoded chunks.
    pub(crate) chunks: Arc<Family>,
    pub(crate) files: Arc<OpenFiles>,
    /// How many bytes each of them can keep of what it has downloaded.
    pub(crate) downloads_kept: usize,
    /// What each of them counts for the decoded chunks that they keep together.
    pub(crate) chunks_kept: usize,
}

impl Together {
    /// For so many rasters, and so many requests at the same time.
    pub(crate) fn new(rasters: usize, requests: usize) -> Self {
        Self {
            requests: Arc::new(Permits::new(requests)),
            chunks: Arc::new(Family::of_many()),
            files: Arc::new(OpenFiles::new()),
            downloads_kept: DOWNLOADS_KEPT / rasters.max(1),
            chunks_kept: KEPT_CHUNKS_BYTES / rasters.max(1),
        }
    }
}

/// What was sent to servers and received from them for some rasters, or nothing if none of them is
/// on a server.
pub(crate) fn traffic<'a>(rasters: impl Iterator<Item = &'a SharedSource>) -> Value {
    const COUNTED: [&str; 7] = [
        "requests",
        "head_requests",
        "get_requests",
        "failed_requests",
        "retries",
        "received_bytes",
        "accepted_bytes",
    ];
    let mut counts = None;
    for raster in rasters.filter(|raster| raster.requests_at_once() > 0) {
        let own = &raster.diagnostics()["remote"];
        let counts = counts.get_or_insert([0; COUNTED.len()]);
        for (count, name) in counts.iter_mut().zip(COUNTED) {
            *count += own[name].as_u64().unwrap_or(0);
        }
    }
    counts.map_or(Value::Null, |counts| {
        let counts = COUNTED.into_iter().zip(counts);
        counts
            .map(|(name, count)| (name.to_owned(), json!(count)))
            .collect()
    })
}
