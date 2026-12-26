//! Bounded exact-adjacency prefetch for two already-required native boundary leaves.
//! All returned rasters, decoding and numerical consumption remain in the ordinary path.
use super::*;
use std::collections::BTreeSet;

impl SkvSource {
    // Build only the ordinary reader's exact physical demand ranges. This
    // bounded prepass never materializes windows or decodes payloads. Large
    // windows stay on the existing path rather than growing a global plan.
    pub(super) fn prepare_native_window(
        &self,
        window: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let Some(remote) = self.remote() else {
            return Ok(());
        };
        {
            let source = remote.source();
            if source.cache_byte_capacity() == 0 || source.max_concurrency() < 2 {
                return Ok(());
            }
        }
        let [x, y, w, h] = window;
        let edge = self.header.chunk_edge;
        let tiles = ((x + w - 1) / edge - x / edge + 1)
            .checked_mul((y + h - 1) / edge - y / edge + 1)
            .context("SKV plan overflow")?;
        if tiles > 128 || (tiles == 1 && bands.len() == 1) {
            return Ok(());
        }
        let Some(mut demands) = self.demands(window, bands, 128, cancel)? else {
            return Ok(());
        };
        demands.retain(|range| remote.ahead.find(range).is_none());
        if demands.is_empty() {
            return Ok(());
        }
        demands.sort_unstable();
        demands.dedup();
        if demands.windows(2).any(|w| w[0].0 + w[0].1 > w[1].0) {
            return Ok(());
        }
        // No decoder/output coexist here. Existing8MiB per-read scratch,
        // minus descriptors/directory/planner overhead; cache is unchanged.
        let scratch = (8 << 20) - (256 << 10);
        (remote.source()).prefetch_exact_ranges(&demands, scratch, cancel)?;
        Ok(())
    }

    /// The parts of the file that reading a window asks for, or `None` if there are more than
    /// `most`.
    fn demands(
        &self,
        [x, y, w, h]: [usize; 4],
        bands: &[usize],
        most: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<Bytes>>> {
        let edge = self.header.chunk_edge;
        let nx = self.metadata.grid.width.div_ceil(edge);
        let mut limit = self.state().store.raw_range_limit();
        if self.header.grouped() {
            limit = limit.min(group::MAX_BYTES);
        }
        let mut demands = Vec::new();
        let (mut offset, mut length, mut count) = (0, 0usize, 0usize);
        for ty in y / edge..=(y + h - 1) / edge {
            for tx in x / edge..=(x + w - 1) / edge {
                let mut selected = self
                    .selected_leaf_records(ty * nx + tx, bands, cancel)?
                    .into_iter();
                while let Some(entry) = selected.next() {
                    let members =
                        selected_group_members(self.header.grouped(), &entry, selected.as_slice());
                    let size = u32_at(&entry.record, 8) as usize;
                    ensure!(
                        size <= limit,
                        "SKV payload exceeds per-request byte budget (configured range limit)"
                    );
                    if count > 0
                        && !pending_range_fits(offset, length, count, &entry, members, limit)
                    {
                        if demands.len() == most {
                            return Ok(None);
                        }
                        demands.push((offset, length as u64));
                        count = 0;
                    }
                    if count == 0 {
                        offset = u64_at(&entry.record, 0);
                        length = 0;
                    }
                    length += size;
                    count += members;
                    for _ in 1..members {
                        selected.next().expect("counted group member");
                    }
                }
            }
        }
        if count > 0 {
            if demands.len() == most {
                return Ok(None);
            }
            demands.push((offset, length as u64));
        }
        Ok(Some(demands))
    }

    /// Download what a scan reads next, see [`WindowSource::download`].
    pub(super) fn download_from(
        &self,
        remote: &Remote,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        // The directory says how small everything is. Ask for enough of it at once.
        let mut likely = 0usize;
        let begins = |part: &&Wanted<'_>| {
            let before = likely;
            let cells = part.window[2] * part.window[3];
            let bands = part.bands.iter();
            let per_cell: usize = bands
                .map(|&band| self.raw_metadata.bands[band].scalar_type.byte_width())
                .sum();
            likely = likely.saturating_add(cells * per_cell / 8);
            before <= max_bytes
        };
        let wanted = &wanted[..wanted.iter().take_while(begins).count()];
        let mut held = self.download_directory(remote, wanted, cancel)?;
        let (mut payloads, mut bytes, mut enough_for) = (BTreeSet::new(), 0usize, 0);
        for part in wanted {
            let demands = self.demands(part.window, part.bands, usize::MAX, cancel)?;
            let demands = demands.unwrap_or_default().into_iter();
            let new: BTreeSet<Bytes> = demands.filter(|part| !payloads.contains(part)).collect();
            let more: u64 = new.iter().map(|(_, length)| length).sum();
            if enough_for > 0 && bytes + more as usize > max_bytes {
                break;
            }
            enough_for += 1;
            bytes += more as usize;
            payloads.extend(new);
        }
        let payloads = payloads.into_iter().collect();
        let place = |part: &Bytes| *part;
        let more = RangeSource::download(&remote.source, &remote.ahead, payloads, place, 0, cancel);
        held.extend(more?);
        Ok(Ahead {
            enough_for,
            bytes,
            held,
        })
    }

    /// Download the pages of the directory with the records of some windows.
    fn download_directory(
        &self,
        remote: &Remote,
        wanted: &[Wanted<'_>],
        cancel: &AtomicBool,
    ) -> Result<Held> {
        let edge = self.header.chunk_edge;
        let nx = self.metadata.grid.width.div_ceil(edge);
        let mut records = BTreeSet::new();
        for part in wanted {
            let [x, y, w, h] = part.window;
            self.validate_window(x, y, w, h, part.bands)?;
            for ty in y / edge..=(y + h - 1) / edge {
                for tx in x / edge..=(x + w - 1) / edge {
                    let first = (ty * nx + tx) * self.header.bands();
                    records.extend(part.bands.iter().map(|&band| first + self.mapping[band]));
                }
            }
        }
        // A record is checked against others.
        let mut pages = BTreeSet::new();
        for id in records {
            let (leader, _) = self.header.canonical_group(id)?;
            pages.extend([id, leader].map(|id| id / RECORDS_PER_PAGE));
            if self.header.ordered_large_payloads() {
                let (before, after) = self.header.physical_neighbors(leader)?;
                let neighbors = [before, after].into_iter().flatten();
                pages.extend(neighbors.map(|id| id / RECORDS_PER_PAGE));
            }
        }
        let at_once = self.state().store.directory_range_pages();
        ensure!(at_once > 0, "SKV directory page exceeds range limit");
        let all = self.header.pages()?;
        let blocks: BTreeSet<usize> = pages.into_iter().map(|page| page / at_once).collect();
        let place = |block: &usize| {
            let first = block * at_once;
            let count = at_once.min(all - first);
            let offset = BOOTSTRAP as u64 + first as u64 * PAGE as u64;
            (offset, (count * PAGE) as u64)
        };
        let blocks: Vec<Bytes> = blocks.iter().map(place).collect();
        let place = |block: &Bytes| *block;
        let held = RangeSource::download(&remote.source, &remote.ahead, blocks, place, 0, cancel)?;
        remote.keep_directory(&held);
        Ok(held)
    }

    pub(super) fn selected_leaf_records(
        &self,
        tile: usize,
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<Vec<Pending>> {
        let bounds = self.bounds(tile)?;
        let mut selected = Vec::with_capacity(bands.len());
        for (out_index, &band) in bands.iter().enumerate() {
            let id = tile * self.header.bands() + self.mapping[band];
            selected.push(Pending {
                out_index,
                band,
                id,
                bounds,
                record: self.record(id, cancel)?,
            });
        }
        selected.sort_unstable_by_key(|entry| u64_at(&entry.record, 0));
        Ok(selected)
    }

    // Produce the *whole* ranges the ordinary single-leaf window call will ask
    // for. A later request must fit in one cached response, not several pieces.
    fn leaf_demand_ranges(
        &self,
        tile: usize,
        bands: &[usize],
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<Vec<(u64, u64)>> {
        let mut selected = self.selected_leaf_records(tile, bands, cancel)?.into_iter();
        let mut ranges = Vec::with_capacity(bands.len());
        let (mut offset, mut length, mut count) = (0, 0usize, 0usize);
        while let Some(entry) = selected.next() {
            let members =
                selected_group_members(self.header.grouped(), &entry, selected.as_slice());
            let next_length = u32_at(&entry.record, 8) as usize;
            ensure!(
                next_length <= limit,
                "SKV payload exceeds per-request byte budget (configured range limit)"
            );
            if count > 0 && !pending_range_fits(offset, length, count, &entry, members, limit) {
                ranges.push((offset, length as u64));
                count = 0;
            }
            if count == 0 {
                offset = u64_at(&entry.record, 0);
                length = 0;
            }
            length += next_length;
            count += members;
            for _ in 1..members {
                selected.next().expect("counted canonical group member");
            }
        }
        if count > 0 {
            ranges.push((offset, length as u64));
        }
        Ok(ranges)
    }

    /// Prefetch missing aligned directory blocks for a batch of already-required
    /// record IDs using the existing bounded response cache and parallel HTTP pool.
    /// Never fetches unselected raw payload bytes and never bypasses page checksums.
    pub(super) fn prefetch_directory_for_records(
        &self,
        ids: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        check_cancel(cancel)?;
        if ids.is_empty() {
            return Ok(());
        }
        let total_pages = self.header.pages()?;
        let mut blocks: Vec<(u64, u64)> = Vec::new();
        {
            let state = self.state();
            let Store::Remote(remote) = &state.store else {
                return Ok(());
            };
            if remote.source().cache_byte_capacity() < PAGE + 128 {
                return Ok(());
            }
            let cap = state.store.directory_range_pages();
            if cap == 0 {
                return Ok(());
            }
            let mut needed_firsts: Vec<usize> = Vec::new();
            for &id in ids {
                let page_id = id / RECORDS_PER_PAGE;
                if page_id >= total_pages {
                    continue;
                }
                if state.pages.iter().any(|(n, _)| *n == page_id) {
                    continue;
                }
                let first = page_id / cap * cap;
                needed_firsts.push(first);
            }
            if needed_firsts.is_empty() {
                return Ok(());
            }
            needed_firsts.sort_unstable();
            needed_firsts.dedup();
            for first in needed_firsts {
                let count = cap.min(total_pages - first);
                let offset = BOOTSTRAP as u64 + first as u64 * PAGE as u64;
                let length = (count * PAGE) as u64;
                blocks.push((offset, length));
            }
        }
        if blocks.len() < 2 {
            return Ok(());
        }
        let Some(remote) = self.remote() else {
            return Ok(());
        };
        let scratch = (8 << 20) - (256 << 10);
        for chunk in blocks.chunks(128) {
            if chunk.len() < 2 {
                break;
            }
            (remote.source()).prefetch_exact_ranges(chunk, scratch, cancel)?;
        }
        Ok(())
    }

    pub(super) fn prepare_boundary_wave(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<usize> {
        self.guarded(|| {
            check_cancel(cancel)?;
            self.state().store.verify_local()?;
            let remote = self.remote().filter(|_| self.boundary_read_ahead);
            let Some(remote) = remote else {
                return Ok(windows.len());
            };
            let cache_capacity = remote.source().cache_byte_capacity();
            if cache_capacity < 4096 || windows.len() < 2 || windows.len() > 256 {
                return Ok(windows.len());
            }
            self.state().metrics.boundary_prefetch_calls += 1;
            // Reuse the existing per-read 8MiB scratch reservation. Includes one
            // selected-leaf descriptor vector, all demand ranges, directory page
            // input/copies and the transport planner plus largest response. The
            // response-cache capacity remains in retained_memory_bound(), unchanged.
            const RESERVE: usize = 8 << 20;
            const DESCRIPTORS: usize = 256 * std::mem::size_of::<Pending>()
                + 512 * std::mem::size_of::<(u64, u64)>()
                + PAGE * 10
                + 65_536;
            const _: () = assert!(DESCRIPTORS < 256 << 10);
            if max_bytes < RESERVE {
                return Ok(windows.len());
            }
            let started = Instant::now();
            let edge = self.header.chunk_edge;
            let nx = self.metadata.grid.width.div_ceil(edge);
            let mut tiles = Vec::with_capacity(windows.len());
            for &[x, y, width, height] in windows {
                self.validate_window(x, y, width, height, bands)?;
                if x % edge != 0
                    || y % edge != 0
                    || self.read_buffer_bound(width, height, bands)? > max_bytes
                {
                    return Ok(windows.len());
                }
                let tile = y / edge * nx + x / edge;
                if self.bounds(tile)? != [x, y, x + width, y + height] {
                    return Ok(windows.len());
                }
                tiles.push(tile);
            }
            // Prefetch all missing directory pages for the queued boundary tiles
            // in one parallel/coalesced pass before scanning leaf descriptors.
            {
                let mut dir_ids = Vec::with_capacity(tiles.len().saturating_mul(bands.len()));
                let total_bands = self.header.bands();
                for &tile in &tiles {
                    for &band in bands {
                        dir_ids.push(tile * total_bands + self.mapping[band]);
                    }
                }
                self.prefetch_directory_for_records(&dir_ids, cancel)?;
            }
            let mut limit = self.state().store.raw_range_limit();
            if self.header.grouped() {
                limit = limit.min(group::MAX_BYTES);
            }
            // Keep multi-leaf waves comfortably within the response cache so earlier
            // prefetched leaves in the wave are not evicted before consumption.
            let wave_byte_budget = (cache_capacity as u64).saturating_mul(3) / 4;
            let mut raw_demands: Vec<(u64, u64)> =
                Vec::with_capacity((bands.len() * tiles.len()).min(256));
            let mut covered = 0usize;
            let mut wave_bytes = 0u64;
            for &tile in &tiles {
                let tile_ranges = self.leaf_demand_ranges(tile, bands, limit, cancel)?;
                let mut add_count = 0usize;
                let mut add_bytes = 0u64;
                for &range in &tile_ranges {
                    if !raw_demands.contains(&range) {
                        add_count += 1;
                        add_bytes = add_bytes.saturating_add(range.1).saturating_add(128);
                    }
                }
                if covered >= 2
                    && (raw_demands.len() + add_count > 256
                        || wave_bytes.saturating_add(add_bytes) > wave_byte_budget)
                {
                    break;
                }
                if raw_demands.len() + add_count > 256 {
                    ensure!(
                        covered == 0 && tiles.len() == 2,
                        "SKV boundary prefetch descriptor budget exceeded"
                    );
                    break;
                }
                for range in tile_ranges {
                    if !raw_demands.contains(&range) {
                        raw_demands.push(range);
                    }
                }
                wave_bytes = wave_bytes.saturating_add(add_bytes);
                covered += 1;
            }
            if covered < 2 {
                return Ok(windows.len());
            }
            raw_demands.sort_unstable();
            raw_demands.dedup();
            // When >128 raw leaf ranges are queued (e.g. a large perimeter on fine
            // 64x64 chunks), pre-merge strictly touching runs (zero gap bytes!) so
            // the entire boundary fits in one <=128-demand prefetch_exact_ranges call.
            let mut pre_merged_savings = 0usize;
            let demands: Vec<(u64, u64)> = if raw_demands.len() > 128 {
                let max_len = limit as u64;
                let mut merged: Vec<(u64, u64)> = Vec::with_capacity(raw_demands.len());
                for (off, len) in raw_demands {
                    if let Some((prev_off, prev_len)) = merged.last_mut()
                        && prev_off.checked_add(*prev_len) == Some(off)
                        && prev_len.checked_add(len).is_some_and(|n| n <= max_len)
                    {
                        *prev_len += len;
                        pre_merged_savings += 1;
                    } else {
                        merged.push((off, len));
                    }
                }
                if merged.len() == 1 && merged[0].1 >= 2 {
                    // Preserve >=2 touching pieces so serial concurrency=1 still admits it.
                    let (off, len) = merged[0];
                    let half = len / 2;
                    merged.clear();
                    merged.push((off, half));
                    merged.push((off + half, len - half));
                    pre_merged_savings = pre_merged_savings.saturating_sub(1);
                }
                if merged.len() > 128 {
                    merged.truncate(128);
                }
                merged
            } else {
                raw_demands
            };
            ensure!(
                demands.len() <= 128,
                "SKV boundary prefetch descriptor budget exceeded"
            );
            check_cancel(cancel)?;
            let mut state = self.state();
            state.metrics.boundary_prefetch_plan_ms += started.elapsed().as_secs_f64() * 1000.;
            // Extra preparation calls cannot consume headroom reserved for the
            // subsequent ordinary demands. No physical/logical limit is raised.
            if !state.admits(demands.len() * 2) {
                return Ok(covered);
            }
            let begin_ms = state.started.elapsed().as_secs_f64() * 1000.;
            let scratch = RESERVE - DESCRIPTORS;
            let prepared = (remote.source()).prefetch_exact_ranges(&demands, scratch, cancel)?;
            state.metrics.boundary_prefetch_plan_ms += prepared.planning_ms;
            state.metrics.boundary_prefetch_fetch_ms += prepared.fetch_ms;
            state.metrics.boundary_prefetch_admissions += usize::from(prepared.admitted);
            state.metrics.boundary_prefetch_planned_request_savings += prepared
                .planned_request_savings
                + if prepared.admitted {
                    pre_merged_savings
                } else {
                    0
                };
            if prepared.admitted {
                state.metrics.boundary_prefetch_scratch_bound_bytes = RESERVE;
                state
                    .metrics
                    .boundary_prefetch_demand_cache_charge_peak_bytes = state
                    .metrics
                    .boundary_prefetch_demand_cache_charge_peak_bytes
                    .max(prepared.new_cache_charge_bytes + prepared.protected_cache_charge_bytes);
            }
            for (offset, length, relative_ms, duration_ms) in prepared.events {
                state.metrics.logical_reads += 1;
                state.metrics.logical_bytes += length;
                state.metrics.read_ms += duration_ms;
                state.metrics.boundary_prefetch_ranges += 1;
                state.metrics.boundary_prefetch_encoded_bytes += length;
                if state.metrics.records.len() < 4096 {
                    state.metrics.records.push(ReadRecord {
                        kind: "raw_prefetch",
                        offset,
                        length: length as usize,
                        start_ms: begin_ms + relative_ms,
                        duration_ms,
                    });
                }
            }
            check_cancel(cancel)?;
            Ok(covered)
        })
    }
}
