//! Downloads what is read next, if the raster is on a server.
//!
//! There are more workers than processors then. Some of them wait for the server, and only as many
//! as there are processors compute at the same time.
use super::Engine;
use crate::{
    parallel::Permit,
    source::{Ahead, Held, Wanted},
};
use anyhow::Result;

/// Memory for what all workers have downloaded and not used yet.
pub(super) const DOWNLOADED_BYTES: usize = 256 << 20;
/// Most parts to look at for one download.
pub(super) const MOST_PARTS: usize = 4096;

/// What a worker has downloaded, and its permit to compute.
pub(super) struct Supply<'a> {
    engine: &'a Engine<'a>,
    /// Most bytes to download at a time, or one part.
    most: usize,
    processor: Option<Permit<'a>>,
    /// How many more parts can be read with what is here.
    parts: usize,
    held: Held,
}

impl<'a> Supply<'a> {
    /// For one of so many workers.
    pub fn new(engine: &'a Engine<'a>, workers: usize) -> Self {
        Self {
            engine,
            most: DOWNLOADED_BYTES / workers.max(1),
            processor: None,
            parts: 0,
            held: Held::new(),
        }
    }

    /// Wait until this worker can compute.
    pub fn begin(&mut self) -> Result<()> {
        if self.processor.is_none() {
            let permits = self.engine.processors.as_ref();
            let permit = permits.map(|permits| permits.take(self.engine.query.cancel));
            self.processor = permit.transpose()?;
        }
        Ok(())
    }

    /// Let others compute, and forget what was downloaded.
    pub fn end(&mut self) {
        self.processor = None;
        self.parts = 0;
        self.held.clear();
    }

    /// Make sure that the first of some parts can be read. The others are read after it.
    pub fn get<'b>(&mut self, parts: impl Iterator<Item = Wanted<'b>>) -> Result<()> {
        if self.engine.requests == 0 {
            return Ok(());
        }
        if self.parts == 0 {
            self.end();
            let parts: Vec<Wanted<'_>> = parts.take(MOST_PARTS).collect();
            let query = self.engine.query;
            let Ahead {
                enough_for, held, ..
            } = (query.source).download(&parts, self.most, query.cancel)?;
            (self.parts, self.held) = (enough_for.max(1), held);
            self.begin()?;
        }
        self.parts -= 1;
        Ok(())
    }
}
