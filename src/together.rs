//! What the files of a mosaic share, so that many of them do not need much more than one.
use crate::{open_files::OpenFiles, parallel::Permits, shared_chunks::Family};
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
}

impl Together {
    /// For so many rasters, and so many requests at the same time.
    pub(crate) fn new(rasters: usize, requests: usize) -> Self {
        Self {
            requests: Arc::new(Permits::new(requests)),
            chunks: Arc::new(Family::of_many()),
            files: Arc::new(OpenFiles::new()),
            downloads_kept: DOWNLOADS_KEPT / rasters.max(1),
        }
    }
}
