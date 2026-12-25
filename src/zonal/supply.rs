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
            let ext = self
                .engine
                .external_weights
                .filter(|ew| ew.source.requests_at_once() > 0);
            let value_remote = query.source.requests_at_once() > 0;
            let budget = if value_remote && ext.is_some() {
                (self.most / 2).max(1)
            } else {
                self.most
            };
            let Ahead {
                mut enough_for,
                mut held,
                ..
            } = if value_remote {
                query.source.download(&parts, budget, query.cancel)?
            } else {
                Ahead::nothing_for(parts.len())
            };
            if let Some(ew) = ext {
                let weight_band = [ew.band];
                let mut mapped: Vec<(usize, [usize; 4])> = Vec::new();
                for (i, part) in parts.iter().take(enough_for.max(1)).enumerate() {
                    if let Some((w_win, _, _)) = ew.overlap(part.window)
                        && mapped.last().is_none_or(|(_, prev)| *prev != w_win)
                    {
                        mapped.push((i, w_win));
                    }
                }
                if !mapped.is_empty() {
                    let w_parts: Vec<Wanted<'_>> = mapped
                        .iter()
                        .map(|(_, win)| Wanted {
                            window: *win,
                            bands: &weight_band,
                        })
                        .collect();
                    let w_ahead = ew.source.download(&w_parts, budget, query.cancel)?;
                    if w_ahead.enough_for < mapped.len() {
                        enough_for = enough_for.min(mapped[w_ahead.enough_for].0);
                    }
                    held.extend(w_ahead.held);
                }
            }
            (self.parts, self.held) = (enough_for.max(1), held);
            self.begin()?;
        }
        self.parts -= 1;
        Ok(())
    }
}
