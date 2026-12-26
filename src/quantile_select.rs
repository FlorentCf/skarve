//! Exact unweighted quantiles over whole pixels, in memory that does not grow with the zone.
//!
//! Every requested probability keeps an interval that certainly contains its quantile. A pass over
//! the tiles counts pixels in ordered buckets of that interval, then each end of the interval moves
//! to the bucket that holds it. Once the values left inside the intervals fit in memory, or the
//! distinct ones with their numbers, they are kept exactly. Pixels outside every interval are only
//! counted, so the final selection in [`Reducers`] still sees exact ranks.
use crate::{
    aggregate::Acc,
    batch::SliceIo,
    coverage::{Cell, Span},
    downloads::in_waves,
    model::check_cancel,
    reducers::{Reducers, Whole},
    source::{Ahead, NativeTileTask, ReadMetrics, Scan, Wanted, WindowSource, read_checked_window},
    typed_reduce::{self, BLOCK, TypedBandView, reduce_typed_tile_into},
    vectors::wide_vectors,
};
use anyhow::{Result, ensure};
use std::{
    borrow::Borrow,
    sync::{Arc, atomic::AtomicBool},
};

const EPS: f64 = f64::EPSILON;

/// Order-preserving integer key of a finite value. Both zeros share one key.
#[inline]
pub(crate) fn key_of(value: f64) -> u64 {
    let bits = if value == 0.0 { 0 } else { value.to_bits() };
    if bits >> 63 != 0 {
        !bits
    } else {
        bits ^ (1 << 63)
    }
}

#[inline]
pub(crate) fn value_of(key: u64) -> f64 {
    f64::from_bits(if key >> 63 != 0 {
        key ^ (1 << 63)
    } else {
        !key
    })
}

wide_vectors! {
    /// Write the keys of some values to `keys`.
    fn find_keys(values: &[f64], keys: &mut [u64]) {
        for (key, &value) in keys.iter_mut().zip(values) {
            *key = key_of(value);
        }
    }
}

wide_vectors! {
    /// Extend `extrema` so that all these values are between them.
    fn extend(extrema: &mut [f64; 2], values: &[f64]) {
        const LANES: usize = 16;
        let [mut min, mut max] = extrema.map(|value| [value; LANES]);
        let (groups, rest) = values.as_chunks::<LANES>();
        for group in groups {
            for i in 0..LANES {
                min[i] = if group[i] < min[i] { group[i] } else { min[i] };
                max[i] = if group[i] > max[i] { group[i] } else { max[i] };
            }
        }
        let min = min.iter().chain(rest).copied().fold(f64::INFINITY, f64::min);
        let max = max.iter().chain(rest).copied().fold(f64::NEG_INFINITY, f64::max);
        *extrema = [min, max];
    }
}

/// How many pixels a set holds, and its smallest and largest key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Extent {
    count: u64,
    min: u64,
    max: u64,
}

impl Default for Extent {
    fn default() -> Self {
        Self {
            count: 0,
            min: u64::MAX,
            max: 0,
        }
    }
}

impl Extent {
    pub(crate) fn new(count: u64, min: f64, max: f64) -> Self {
        Self {
            count,
            min: key_of(min),
            max: key_of(max),
        }
    }

    /// Smallest value, largest value and pixel count, unless the set is empty.
    pub(crate) fn bounds(&self) -> Option<(f64, f64, u64)> {
        (self.count > 0).then(|| (value_of(self.min), value_of(self.max), self.count))
    }

    fn add(&mut self, key: u64, count: u64) {
        self.count += count;
        self.min = self.min.min(key);
        self.max = self.max.max(key);
    }

    fn merge(&mut self, other: &Self) {
        self.count += other.count;
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }

    /// The whole pixels of a tile.
    fn of(band: &TileBand<'_>, spans: &[Span]) -> Result<Self> {
        let (mut count, mut extrema) = (0, [f64::INFINITY, f64::NEG_INFINITY]);
        band.each_block(spans, |values| {
            count += values.len() as u64;
            extend(&mut extrema, values);
            Ok(())
        })?;
        Ok(if count == 0 {
            Self::default()
        } else {
            Self::new(count, extrema[0], extrema[1])
        })
    }
}

#[derive(Clone, Copy)]
struct Limits {
    /// Buckets per interval, as a power of two.
    bucket_bits: u32,
    /// Distinct values that are kept with their numbers.
    distinct: usize,
    /// Values that are kept one by one. If the intervals hold more, they are narrowed first.
    values: usize,
}

const LIMITS: Limits = Limits {
    bucket_bits: 16,
    distinct: 262_144,
    values: 262_144,
};

/// Most memory used by all selections that run together.
pub(crate) const STATE_BYTES: usize = 256 << 20;

/// How [`STATE_BYTES`] is shared.
#[derive(Clone, Copy)]
pub(crate) struct Share {
    /// Bands selected together.
    pub(crate) bands: usize,
    /// Distinct values kept for each of them.
    pub(crate) distinct: usize,
    values: usize,
    bucket_bits: u32,
    /// Whether reading a tile again means downloading it again.
    remote: bool,
}

impl Share {
    pub(crate) fn new(source: &dyn WindowSource, probabilities: usize, bands: usize) -> Self {
        let remote = source.registered_http_identity().is_some();
        Self::with(remote, probabilities, bands)
    }

    fn with(remote: bool, probabilities: usize, bands: usize) -> Self {
        // `Distinct` compacts at twice its limit, and an interval has at most two histograms.
        let value_bytes = 2 * std::mem::size_of::<(u64, u64)>();
        let histograms = 2 * probabilities * (std::mem::size_of::<u64>() << LIMITS.bucket_bits);
        let least = histograms + LIMITS.distinct * value_bytes;
        let bands = (STATE_BYTES / least).clamp(1, bands.max(1));
        // Another pass is cheap on local files. Elsewhere it is worth all of the memory.
        let distinct = if remote {
            (STATE_BYTES / bands).saturating_sub(histograms) / value_bytes
        } else {
            0
        };
        // Values are needed twice for a moment when all the threads are put together.
        let values = STATE_BYTES / bands / (2 * std::mem::size_of::<f64>());
        Self {
            bands,
            distinct: distinct.max(LIMITS.distinct),
            values: values.max(LIMITS.values),
            bucket_bits: LIMITS.bucket_bits,
            remote,
        }
    }

    /// A batch finishes its rows only after verifying the source. Values passed
    /// to a reducer by an earlier group therefore still occupy space while the
    /// next group is read. Divide by *all* large zone-band pairs, not just the
    /// ones read together. A smaller share takes more passes over the tiles.
    pub(crate) fn for_batch(
        source: &dyn WindowSource,
        probabilities: usize,
        pairs: usize,
        zone_tiles: usize,
        available: usize,
    ) -> Result<(Self, usize)> {
        let mut share = Self::new(source, probabilities, pairs);
        let bytes = available.min(STATE_BYTES);
        // The former and new lookup tables can coexist while the new Arc
        // is made. Each tile has an extent, read flag, and at most one
        // constant mass. Also allow for ranges, gaps and candidate ranks.
        let tables = 3 * (size_of::<u16>() << 16);
        let tile_bytes = zone_tiles.saturating_mul(192);
        let each = (bytes.saturating_sub(tile_bytes) / pairs)
            .saturating_sub(tables + (probabilities + 1) * 8192);
        // Count and collect are separate passes. In a count pass each end
        // of a target interval can have a histogram. Distinct holds up to
        // twice its limit. Allow for turning these entries into samples too.
        let per_key = 2 * (size_of::<(u64, u64)>() + 3 * size_of::<crate::reducers::Sample>());
        let least = 4 * (probabilities + 1);
        let histograms = 2 * probabilities.max(1) * size_of::<u64>();
        let bits = (8..=LIMITS.bucket_bits)
            .rev()
            .find(|&bits| (histograms << bits) + least.next_power_of_two() * per_key <= each)
            .ok_or_else(|| anyhow::anyhow!("batch quantile working budget exceeded"))?;
        let distinct = (each - (histograms << bits)) / per_key;
        // A power of two also bounds the capacity of the growing Vec.
        share.distinct = 1 << share.distinct.min(distinct).ilog2();
        share.bucket_bits = bits;
        // Whole grows in parts, which may have spare capacity. Its final
        // selection may require one contiguous copy while the parts are live.
        share.values = share.values.min(each / (3 * size_of::<f64>()));
        Ok((share, bytes))
    }

    fn limits(self) -> Limits {
        Limits {
            distinct: self.distinct,
            values: self.values,
            bucket_bits: self.bucket_bits,
        }
    }
}

/// A probability strictly between 0 and 1. Its quantile lies in `lo..=hi`.
struct Target {
    p: f64,
    lo: u64,
    hi: u64,
}

/// Keys `lo..=hi`, split into ordered buckets of `1 << shift` keys.
struct Range {
    lo: u64,
    hi: u64,
    shift: u32,
    counts: Vec<u64>,
}

impl Range {
    fn new(lo: u64, hi: u64, bucket_bits: u32) -> Self {
        let width_bits = 64 - (hi - lo).leading_zeros();
        Self {
            lo,
            hi,
            shift: width_bits.saturating_sub(bucket_bits).min(63),
            counts: Vec::new(),
        }
    }

    fn buckets(&self) -> usize {
        ((self.hi - self.lo) >> self.shift) as usize + 1
    }

    #[inline]
    fn bucket(&self, key: u64) -> usize {
        ((key - self.lo) >> self.shift) as usize
    }

    fn bucket_keys(&self, bucket: usize) -> (u64, u64) {
        let lo = self.lo + ((bucket as u64) << self.shift);
        (lo, lo.saturating_add((1 << self.shift) - 1).min(self.hi))
    }

    /// Use the common high bits of the keys seen in the survey. As more
    /// values arrive we can lose high bits, never gain them. Each old bucket
    /// then belongs entirely to one new bucket. Fold adjacent counts in
    /// place before moving them to their new offset.
    fn cover(&mut self, mut lo: u64, mut hi: u64, first: bool) {
        if !first {
            if self.lo <= lo && hi <= self.hi {
                return;
            }
            lo = lo.min(self.lo);
            hi = hi.max(self.hi);
        }
        let n = self.counts.len();
        let shared_bits = (lo ^ hi | (n - 1) as u64).leading_zeros();
        let mask = u64::MAX >> shared_bits;
        let shift = 64 - shared_bits - n.ilog2();
        let start = lo & !mask;
        if !first {
            let stride = 1 << (shift - self.shift).min(n.ilog2());
            let kept = n / stride;
            for i in 0..kept {
                self.counts[i] = self.counts[i * stride..(i + 1) * stride].iter().sum();
            }
            let offset = ((self.lo - start) >> shift) as usize;
            self.counts.copy_within(..kept, offset);
            self.counts[..offset].fill(0);
            self.counts[offset + kept..].fill(0);
        }
        self.lo = start;
        self.hi = hi | mask;
        self.shift = shift;
    }
}

/// Exact pixel counts of distinct keys, up to a limit.
struct Distinct {
    entries: Vec<(u64, u64)>,
    limit: usize,
    full: bool,
}

impl Distinct {
    fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
            full: false,
        }
    }

    #[inline]
    fn add(&mut self, key: u64, count: u64) {
        if self.full {
            return;
        }
        if let Some(last) = self.entries.last_mut() {
            if last.0 == key {
                last.1 += count;
                return;
            }
        }
        if self.entries.len() >= 2 * self.limit {
            self.compact();
            if self.entries.len() > self.limit {
                self.full = true;
                self.entries = Vec::new();
                return;
            }
        }
        self.entries.push((key, count));
    }

    fn compact(&mut self) {
        self.entries.sort_unstable_by_key(|e| e.0);
        self.entries.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            if same {
                kept.1 += next.1;
            }
            same
        });
    }
}

/// What a pass over the tiles does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// Nothing is known yet: get the extent of every tile, its partly covered pixels, and count all
    /// others in coarse buckets.
    Survey,
    /// Too many pixels are in the ranges: count them in buckets, and keep the distinct values as
    /// long as these fit.
    Count,
    /// Keep all values in the ranges.
    Collect,
}

/// Exact quantile selection for one band.
pub(crate) struct Selection {
    /// Ascending probabilities, so ranks are ascending too.
    targets: Vec<Target>,
    /// Masses that do not come from whole pixels in the tiles, sorted by key before the first use.
    fixed: Vec<(u64, f64)>,
    fixed_sorted: bool,
    /// Whether the first pass found `fixed`, or the caller already owns it.
    surveyed: bool,
    pass: Pass,
    tiles: Vec<Extent>,
    unread: Vec<bool>,
    /// Sorted, disjoint, and covering every target interval.
    ranges: Vec<Range>,
    /// Pixels before the first range, in it, between it and the second one, and so on.
    pixels: Vec<u64>,
    /// Where keys with the same first 16 bits belong in `pixels`, or [`UNCLEAR`].
    places: Arc<[u16]>,
    found: Distinct,
    /// The other values in the ranges, if they are collected.
    values: Whole,
    passes: u32,
    limits: Limits,
}

const UNCLEAR: u16 = u16::MAX;

/// Compute [`Selection::places`].
fn places_of(ranges: &[Range]) -> Arc<[u16]> {
    const REST: u64 = u64::MAX >> 16;
    let mut places = vec![2 * ranges.len() as u16; 1 << 16];
    let mut done = 0;
    for (i, range) in ranges.iter().enumerate() {
        let (first, last) = ((range.lo >> 48) as usize, (range.hi >> 48) as usize);
        places[done.min(first)..first].fill(2 * i as u16);
        places[first..=last].fill(2 * i as u16 + 1);
        if range.lo & REST != 0 {
            places[first] = UNCLEAR;
        }
        if range.hi & REST != REST {
            places[last] = UNCLEAR;
        }
        done = last + 1;
    }
    places.into()
}

impl Selection {
    /// Nothing is known about the tiles, so the first pass reads all of them.
    pub(crate) fn survey(probabilities: &[f64], tiles: usize, share: Share) -> Self {
        let mut selection = Self::survey_with(probabilities, tiles, share.limits());
        // Sorting every value is only worth it when it can save a download.
        selection.found.full = !share.remote;
        selection
    }

    fn survey_with(probabilities: &[f64], tiles: usize, limits: Limits) -> Self {
        let targets = probabilities.iter().map(|&p| (p, 0, u64::MAX)).collect();
        let mut selection = Self::new(targets, vec![Extent::default(); tiles], vec![], limits);
        let mut everything = Range::new(0, u64::MAX, limits.bucket_bits);
        everything.counts = vec![0; everything.buckets()];
        selection.ranges = vec![everything];
        selection.pixels = vec![0; 3];
        selection.unread.fill(true);
        selection.found.full = true;
        selection.surveyed = true;
        selection
    }

    /// Tile extrema are known, and so is an interval that certainly holds each quantile.
    /// `fixed` lists every other mass that the caller keeps itself.
    pub(crate) fn resume(
        targets: Vec<(f64, u64, u64)>,
        tiles: Vec<Extent>,
        fixed: Vec<(u64, f64)>,
        share: Share,
    ) -> Self {
        Self::resume_with(targets, tiles, fixed, share.limits())
    }

    fn resume_with(
        targets: Vec<(f64, u64, u64)>,
        tiles: Vec<Extent>,
        fixed: Vec<(u64, f64)>,
        limits: Limits,
    ) -> Self {
        let mut selection = Self::new(targets, tiles, fixed, limits);
        let covers = merged(selection.targets.iter().map(|t| (t.lo, t.hi)).collect());
        selection.ranges = covers
            .into_iter()
            .map(|(lo, hi)| Range::new(lo, hi, limits.bucket_bits))
            .collect();
        selection.begin_pass(u64::MAX);
        selection
    }

    fn new(
        targets: Vec<(f64, u64, u64)>,
        tiles: Vec<Extent>,
        fixed: Vec<(u64, f64)>,
        limits: Limits,
    ) -> Self {
        // The minimum and maximum are always kept, so 0 and 1 need no interval.
        let mut targets: Vec<Target> = targets
            .into_iter()
            .filter(|t| t.0 > 0.0 && t.0 < 1.0)
            .map(|(p, lo, hi)| Target { p, lo, hi })
            .collect();
        targets.sort_by(|a, b| a.p.total_cmp(&b.p));
        // Intervals can end as two single keys each, which must always fit.
        let distinct = limits.distinct.max(4 * (targets.len() + 1));
        Self {
            unread: vec![false; tiles.len()],
            targets,
            fixed,
            fixed_sorted: false,
            surveyed: false,
            pass: Pass::Survey,
            tiles,
            ranges: vec![],
            pixels: vec![],
            places: Arc::default(),
            found: Distinct::new(distinct),
            values: Whole::default(),
            passes: 0,
            limits: Limits { distinct, ..limits },
        }
    }

    /// Whether the current pass still has to read this tile.
    pub(crate) fn needs(&self, tile: usize) -> bool {
        self.unread[tile]
    }

    /// Record what one tile holds for this band.
    fn observe(
        &mut self,
        tile: usize,
        spans: &[Span],
        cells: &[Cell],
        band: &TileBand<'_>,
    ) -> Result<()> {
        if self.pass == Pass::Survey {
            let (mut count, mut extrema) = (0, [f64::INFINITY, f64::NEG_INFINITY]);
            band.each_block(spans, |values| {
                if values.is_empty() {
                    return Ok(());
                }
                count += values.len() as u64;
                extend(&mut extrema, values);
                let first = self.pixels[1] == 0 && self.fixed.is_empty();
                self.ranges[0].cover(key_of(extrema[0]), key_of(extrema[1]), first);
                self.survey_block(values);
                Ok(())
            })?;
            let first = self.pixels[1] == 0 && self.fixed.is_empty();
            let (mut lo, mut hi) = (u64::MAX, 0);
            band.each_cell(cells, |value, fraction| {
                let key = key_of(value);
                lo = lo.min(key);
                hi = hi.max(key);
                self.fixed.push((key, fraction));
            });
            if lo <= hi {
                self.ranges[0].cover(lo, hi, first);
            }
            if count > 0 {
                self.tiles[tile] = Extent::new(count, extrema[0], extrema[1]);
            }
        } else {
            let mut count = 0;
            band.each_block(spans, |values| {
                count += values.len() as u64;
                self.add_block(values)
            })?;
            ensure!(
                count == self.tiles[tile].count,
                "tile pixel count changed during exact quantile selection"
            );
        }
        self.unread[tile] = false;
        Ok(())
    }

    /// Count some pixels in the first pass.
    fn survey_block(&mut self, values: &[f64]) {
        let mut keys = [0; BLOCK];
        let keys = &mut keys[..values.len()];
        find_keys(values, keys);
        self.pixels[1] += values.len() as u64;
        let everything = &mut self.ranges[0];
        for &key in &*keys {
            let bucket = everything.bucket(key);
            everything.counts[bucket] += 1;
        }
        if !self.found.full {
            keys.iter().for_each(|&key| self.found.add(key, 1));
        }
    }

    /// Count some pixels, and look closer at those in the ranges.
    fn add_block(&mut self, values: &[f64]) -> Result<()> {
        let mut keys = [0; BLOCK];
        let keys = &mut keys[..values.len()];
        find_keys(values, keys);
        let (mut inside, mut found) = ([0.; BLOCK], 0);
        for (&key, &value) in keys.iter().zip(values) {
            let place = self.place(key);
            self.pixels[place] += 1;
            inside[found] = value;
            // Ranges have odd places.
            found += place % 2;
        }
        let inside = &inside[..found];
        if self.pass == Pass::Collect {
            return self.values.push(inside);
        }
        inside
            .iter()
            .for_each(|&value| self.count(key_of(value), 1));
        Ok(())
    }

    /// Where a key belongs in `pixels`.
    #[inline]
    fn place(&self, key: u64) -> usize {
        let place = self.places[(key >> 48) as usize];
        if place != UNCLEAR {
            return place.into();
        }
        let i = self.ranges.partition_point(|r| r.hi < key);
        2 * i + usize::from(self.ranges.get(i).is_some_and(|r| r.lo <= key))
    }

    /// Count some pixels with the same value, which is in a range.
    #[inline]
    fn count(&mut self, key: u64, count: u64) {
        let place = self.place(key);
        if self.pass == Pass::Count {
            let range = &mut self.ranges[place / 2];
            let bucket = range.bucket(key);
            range.counts[bucket] += count;
        }
        self.found.add(key, count);
    }

    /// A selection that takes some tiles of the current pass off this one. `workers` of them share
    /// the memory for distinct values.
    fn fork(&self, workers: usize) -> Self {
        let empty = |range: &Range| Range {
            counts: vec![0; range.counts.len()],
            ..*range
        };
        Self {
            targets: Vec::new(),
            fixed: Vec::new(),
            tiles: self.tiles.clone(),
            unread: self.unread.clone(),
            ranges: self.ranges.iter().map(empty).collect(),
            pixels: vec![0; self.pixels.len()],
            places: Arc::clone(&self.places),
            found: Distinct {
                entries: Vec::new(),
                limit: (self.found.limit / workers).max(LIMITS.distinct),
                full: self.found.full,
            },
            values: Whole::default(),
            ..*self
        }
    }

    /// Take over what a fork has found.
    fn absorb(&mut self, mut fork: Self) -> Result<()> {
        for (tile, unread) in self.unread.iter_mut().enumerate() {
            if *unread && !fork.unread[tile] {
                *unread = false;
                self.tiles[tile] = fork.tiles[tile];
            }
        }
        if self.pass == Pass::Survey && (fork.pixels[1] > 0 || !fork.fixed.is_empty()) {
            // Both surveys must use the same buckets before adding counts.
            let first = self.pixels[1] == 0 && self.fixed.is_empty();
            let (own, other) = (&mut self.ranges[0], &mut fork.ranges[0]);
            own.cover(other.lo, other.hi, first);
            other.cover(own.lo, own.hi, false);
        }
        self.fixed.extend(fork.fixed);
        for (range, more) in self.ranges.iter_mut().zip(fork.ranges) {
            for (count, more) in range.counts.iter_mut().zip(more.counts) {
                *count += more;
            }
        }
        for (count, more) in self.pixels.iter_mut().zip(fork.pixels) {
            *count += more;
        }
        if fork.found.full {
            self.found.full = true;
            self.found.entries = Vec::new();
        }
        for (key, count) in fork.found.entries {
            self.found.add(key, count);
        }
        self.values.append(fork.values)
    }

    /// Settle the tiles whose extrema are enough, and mark the others for reading. At most `inside`
    /// pixels are in the ranges.
    fn begin_pass(&mut self, inside: u64) {
        self.pixels = vec![0; 2 * self.ranges.len() + 1];
        self.places = places_of(&self.ranges);
        let mut constant = Vec::new();
        let mut read = 0u64;
        for (tile, unread) in self.tiles.iter().zip(&mut self.unread) {
            *unread = false;
            if tile.count == 0 {
                continue;
            }
            let i = self.ranges.partition_point(|r| r.hi < tile.min);
            if self.ranges.get(i).is_none_or(|r| r.lo > tile.max) {
                self.pixels[2 * i] += tile.count;
            } else if tile.min == tile.max {
                self.pixels[2 * i + 1] += tile.count;
                constant.push((tile.min, tile.count));
            } else {
                *unread = true;
                read += tile.count;
            }
        }
        let mut distinct = self.limits.distinct;
        self.pass = Pass::Count;
        if read.min(inside) <= self.limits.values as u64 {
            self.pass = Pass::Collect;
            distinct = distinct.max(constant.len());
        }
        self.found = Distinct::new(distinct);
        for range in &mut self.ranges {
            let is_counted = self.pass == Pass::Count;
            range.counts = vec![0; if is_counted { range.buckets() } else { 0 }];
        }
        for (key, count) in constant {
            self.count(key, count);
        }
    }

    /// Finish a pass. Returns whether every value that can be a quantile is now known exactly;
    /// if not, another pass has started.
    fn end_pass(&mut self) -> Result<bool> {
        ensure!(
            self.unread.iter().all(|u| !u),
            "exact quantile selection skipped a tile"
        );
        if self.pass == Pass::Survey {
            for target in &mut self.targets {
                target.lo = self.ranges[0].lo;
                target.hi = self.ranges[0].hi;
            }
        }
        if self.pass == Pass::Collect || !self.found.full {
            return Ok(true);
        }
        // Each pass removes `bucket_bits` bits from the width of an interval.
        self.passes += 1;
        ensure!(
            self.passes <= 64 / self.limits.bucket_bits + 3,
            "exact quantile selection did not converge"
        );
        let inside = self.narrow()?;
        self.begin_pass(inside);
        Ok(false)
    }

    /// Move both ends of every interval to the bucket that certainly holds them. Returns how many
    /// pixels are in the new ranges.
    fn narrow(&mut self) -> Result<u64> {
        self.sort_fixed();
        let pixels = self.pixels.iter().sum();
        let mut sweep = Sweep::new(&mut self.targets, &self.fixed, pixels);
        for (i, range) in self.ranges.iter().enumerate() {
            sweep.before(range.lo, self.pixels[2 * i]);
            for (bucket, &count) in range.counts.iter().enumerate() {
                sweep.through(range.bucket_keys(bucket).1, count);
            }
        }
        sweep.through(u64::MAX, self.pixels[2 * self.ranges.len()]);

        // Refine only the two end buckets. Nothing between them holds a whole pixel, unless
        // rounding was too coarse to tell; then the interval stays in one piece.
        let mut fine = Vec::with_capacity(2 * self.targets.len());
        let mut covers = Vec::with_capacity(self.targets.len());
        for t in &self.targets {
            ensure!(t.lo <= t.hi, "exact quantile interval is inconsistent");
            let (low, high) = (self.locate(t.lo), self.locate(t.hi));
            if low.keys == high.keys || high.before > low.through {
                fine.push((t.lo, t.hi));
            } else {
                fine.push((t.lo, low.keys.1));
                fine.push((high.keys.0, t.hi));
            }
            covers.push((t.lo, t.hi));
        }
        let mut fine = merged(fine).into_iter().peekable();
        let mut ranges = Vec::new();
        let mut inside = 0;
        for (lo, hi) in merged(covers) {
            inside += self.locate(hi).through - self.locate(lo).before;
            let mut next = lo;
            while let Some((a, b)) = fine.next_if(|f| f.1 <= hi) {
                if next < a {
                    ranges.push(Range::new(next, a - 1, 0));
                }
                ranges.push(Range::new(a, b, self.limits.bucket_bits));
                next = b.saturating_add(1);
            }
        }
        self.ranges = ranges;
        Ok(inside)
    }

    /// The bucket holding `key`, which lies in a range, with the pixels before and through it.
    fn locate(&self, key: u64) -> Located {
        let i = self.ranges.partition_point(|r| r.hi < key);
        let range = &self.ranges[i];
        let bucket = range.bucket(key);
        let before =
            self.pixels[..=2 * i].iter().sum::<u64>() + range.counts[..bucket].iter().sum::<u64>();
        Located {
            keys: range.bucket_keys(bucket),
            before,
            through: before + range.counts[bucket],
        }
    }

    fn sort_fixed(&mut self) {
        if !self.fixed_sorted {
            self.fixed.sort_unstable_by_key(|f| f.0);
            self.fixed_sorted = true;
        }
    }

    /// Hand the selected masses to `out`, which computes and certifies the quantiles.
    pub(crate) fn finish(mut self, out: &mut Reducers) -> Result<()> {
        if self.surveyed {
            for &(key, fraction) in &self.fixed {
                out.push_quantile_sample(value_of(key), fraction, None)?;
            }
        }
        let mut all = Extent::default();
        self.tiles.iter().for_each(|tile| all.merge(tile));
        let mut next = 0;
        for (i, count) in self.pixels.iter().step_by(2).enumerate() {
            let range = self.ranges.get(i);
            let last = range.map_or(u64::MAX, |r| r.lo.saturating_sub(1));
            if *count > 0 {
                push_gap(out, next.max(all.min), last.min(all.max), *count, all.min)?;
            }
            next = range.map_or(u64::MAX, |r| r.hi.saturating_add(1));
        }
        self.found.compact();
        if self.pass == Pass::Collect {
            for &(key, count) in &self.found.entries {
                out.push_pruned_quantile_mass(value_of(key), count)?;
            }
            return out.push_quantile_values(self.values);
        }

        // Every value inside the ranges is known, so few of them can still be a quantile.
        self.sort_fixed();
        let pixels = self.pixels.iter().sum();
        let mut sweep = Sweep::new(&mut self.targets, &self.fixed, pixels);
        let mut found = self.found.entries.iter().copied().peekable();
        for (i, range) in self.ranges.iter().enumerate() {
            sweep.before(range.lo, self.pixels[2 * i]);
            while let Some((key, count)) = found.next_if(|f| f.0 <= range.hi) {
                sweep.before(key, 0);
                sweep.through(key, count);
            }
            sweep.through(range.hi, 0);
        }
        sweep.through(u64::MAX, self.pixels[2 * self.ranges.len()]);

        let kept = merged(self.targets.iter().map(|t| (t.lo, t.hi)).collect());
        let mut blocks = vec![Extent::default(); kept.len() + 1];
        for &(key, count) in &self.found.entries {
            let i = kept.partition_point(|k| k.1 < key);
            if kept.get(i).is_some_and(|k| k.0 <= key) {
                out.push_pruned_quantile_mass(value_of(key), count)?;
            } else {
                blocks[i].add(key, count);
            }
        }
        for (min, max, count) in blocks.iter().filter_map(Extent::bounds) {
            out.push_pruned_quantile_block(min, max, count)?;
        }
        Ok(())
    }
}

/// Tell `out` about pixels with a key in `first..=last`. A quantile is only among them if it is the
/// smallest or the largest of all values.
fn push_gap(out: &mut Reducers, first: u64, last: u64, count: u64, smallest: u64) -> Result<()> {
    // This would be the key of -0, which has that of 0 instead.
    const NOTHING: u64 = (1 << 63) - 1;
    let first = if first == NOTHING { first + 1 } else { first };
    let last = if last == NOTHING { last - 1 } else { last };
    ensure!(first <= last, "there is no value for some pixels");
    let max = value_of(last);
    if first == smallest {
        return out.push_pruned_quantile_block(value_of(first), max, count);
    }
    out.push_pruned_quantile_mass(max, count)?;
    out.mark_uncertain(value_of(first).next_down(), max);
    Ok(())
}

struct Located {
    keys: (u64, u64),
    before: u64,
    through: u64,
}

/// Walks over all keys in ascending order and shrinks every target interval to the cells that can
/// hold its quantile: not below the first cell whose cumulative mass may reach the rank, nor above
/// the first whose mass surely exceeds it.
struct Sweep<'a> {
    /// Ascending probabilities. The ends of the first `lows` and `highs` are done.
    targets: &'a mut [Target],
    lows: usize,
    highs: usize,
    /// Masses that are not part of the cells, by ascending key.
    fixed: &'a [(u64, f64)],
    /// Bounds of the total mass. Whole masses are added as integers, so only fractions can round,
    /// by at most `slack`.
    least: f64,
    most: f64,
    slack: f64,
    /// First key of the next cell, and the mass below it.
    next: u64,
    whole: u64,
    fraction: f64,
}

impl<'a> Sweep<'a> {
    /// `pixels` is the sum over all cells that will follow.
    fn new(targets: &'a mut [Target], fixed: &'a [(u64, f64)], pixels: u64) -> Self {
        let mut whole = pixels;
        let (mut fraction, mut fractions) = (0.0f64, 0usize);
        for &(_, mass) in fixed {
            if mass.fract() == 0.0 {
                whole += mass as u64;
            } else {
                fraction += mass;
                fractions += 1;
            }
        }
        let slack = (fractions as f64 + 4.0) * EPS * fraction.max(1.0);
        let total = whole as f64 + fraction;
        Self {
            targets,
            lows: 0,
            highs: 0,
            fixed,
            least: (total - slack).max(0.0) * (1.0 - 8.0 * EPS),
            most: (total + slack) * (1.0 + 8.0 * EPS),
            slack,
            next: 0,
            whole: 0,
            fraction: 0.0,
        }
    }

    /// The next cell ends just below `key`, unless the last one already did.
    fn before(&mut self, key: u64, pixels: u64) {
        if self.next < key {
            self.through(key - 1, pixels);
        }
    }

    /// The next cell ends at `hi` and holds `pixels`.
    fn through(&mut self, hi: u64, pixels: u64) {
        self.whole += pixels;
        while let Some((&(key, mass), rest)) = self.fixed.split_first() {
            if key > hi {
                break;
            }
            if mass.fract() == 0.0 {
                self.whole += mass as u64;
            } else {
                self.fraction += mass;
            }
            self.fixed = rest;
        }
        let mass = self.whole as f64 + self.fraction;
        let at_most = (mass + self.slack) * (1.0 + 4.0 * EPS);
        let at_least = (mass - self.slack) * (1.0 - 4.0 * EPS);
        while let Some(t) = self.targets.get_mut(self.lows) {
            if at_most < t.p * self.least {
                break;
            }
            t.lo = t.lo.max(self.next);
            self.lows += 1;
        }
        while let Some(t) = self.targets.get_mut(self.highs) {
            if at_least <= t.p * self.most {
                break;
            }
            t.hi = t.hi.min(hi);
            self.highs += 1;
        }
        self.next = hi.saturating_add(1);
    }
}

/// Union of inclusive key intervals, sorted. Intervals that only touch stay separate.
fn merged(mut intervals: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    intervals.sort_unstable();
    let mut out: Vec<(u64, u64)> = Vec::with_capacity(intervals.len());
    for (lo, hi) in intervals {
        match out.last_mut() {
            Some(last) if lo <= last.1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

/// Tiles and pixels read, with repeated reads counted each time.
#[derive(Default)]
pub(crate) struct Reads {
    pub(crate) tiles: usize,
    pub(crate) pixels: u64,
    pub(crate) metrics: ReadMetrics,
}

/// One band of a decoded tile.
enum TileBand<'a> {
    Native(&'a TypedBandView<'a>),
    NativeOffset {
        view: &'a TypedBandView<'a>,
        dy: usize,
        dx: usize,
    },
    Window {
        values: &'a [f64],
        valid: &'a [bool],
        width: usize,
    },
}

impl TileBand<'_> {
    #[inline]
    fn sample(&self, row: usize, col: usize) -> (f64, bool) {
        match *self {
            Self::Native(view) => view.sample_normalized(row, col),
            Self::NativeOffset { view, dy, dx } => view.sample_normalized(row + dy, col + dx),
            Self::Window {
                values,
                valid,
                width,
            } => (values[row * width + col], valid[row * width + col]),
        }
    }

    /// Write the values of some pixels in a row to `out`. A pixel without data becomes NaN.
    fn read_row(&self, row: usize, start: usize, out: &mut [f64]) -> Result<()> {
        match *self {
            Self::Native(view) => typed_reduce::read_row(view, row, start, out),
            Self::NativeOffset { view, dy, dx } => {
                typed_reduce::read_row(view, row + dy, start + dx, out);
            }
            Self::Window {
                values,
                valid,
                width,
            } => {
                let first = row * width + start;
                let pixels = values[first..].iter().zip(&valid[first..]);
                for (out, (&value, &valid)) in out.iter_mut().zip(pixels) {
                    ensure!(!valid || value.is_finite(), "invalid reducer contribution");
                    *out = if valid { value } else { f64::NAN };
                }
            }
        }
        Ok(())
    }

    /// Visit the values of some whole pixels, up to [`BLOCK`] at a time.
    fn each_block(&self, spans: &[Span], each: impl FnMut(&[f64]) -> Result<()>) -> Result<()> {
        let read = |row: usize, start: usize, out: &mut [f64]| self.read_row(row, start, out);
        typed_reduce::each_block(spans, read, each)
    }

    /// Visit the value and covered fraction of the valid ones of some partly covered pixels.
    fn each_cell(&self, cells: &[Cell], mut each: impl FnMut(f64, f64)) {
        for cell in cells.iter().filter(|c| c.fraction > 0.0) {
            let (value, valid) = self.sample(cell.row, cell.col);
            if valid {
                each(value, cell.fraction);
            }
        }
    }
}

/// One zone's part of a shared tile. A selection numbers only the tiles
/// touching its own zone, independently of those needed by the other zones.
pub(crate) struct BatchQuantileEntry<'a> {
    pub slot: usize,
    pub zone_tile: usize,
    pub spans: &'a [Span],
    pub cells: &'a [Cell],
}

/// One tile shared across multiple zones for multi-zone radix quantile selection in `batch.rs`.
pub(crate) struct BatchQuantileTile<'a> {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    /// `(phys_ty, phys_tx, local_y, local_x)` when contained inside one physical native tile.
    pub phys_tile: Option<(usize, usize, usize, usize)>,
    pub large_entries: Vec<BatchQuantileEntry<'a>>,
    /// `(zone_index, spans, cells)` for co-resident small zones collected directly on pass 0.
    pub small_entries: Vec<(usize, &'a [Span], &'a [Cell])>,
}

/// Multi-zone shared-tile radix quantile selection for `batch.rs`.
///
/// `selections` has length `num_large * bands.len()`, indexed by `slot * bands.len() + bi`.
/// On pass 0, any co-resident small zones also push their values into `small_sink`, with the covered
/// fraction of these pixels.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_batch(
    scan: &Scan<'_>,
    tiles: &[BatchQuantileTile<'_>],
    bands: &[usize],
    num_large: usize,
    selections: &mut [Selection],
    io: &mut SliceIo,
    cancel: &AtomicBool,
    mut small_sink: impl FnMut(usize, usize, &[f64], f64) -> Result<()>,
) -> Result<Reads> {
    let mut reads = Reads::default();
    let nb = bands.len();
    debug_assert_eq!(selections.len(), num_large * nb);
    let mut open: Vec<usize> = (0..selections.len()).collect();
    let mut pass = 0usize;
    while !open.is_empty() || pass == 0 {
        for tile in tiles {
            check_cancel(cancel)?;
            let mut band_needed = vec![false; nb];
            let has_small = pass == 0 && !tile.small_entries.is_empty();
            if has_small {
                band_needed.fill(true);
            } else {
                for entry in &tile.large_entries {
                    let base = entry.slot * nb;
                    for bi in 0..nb {
                        if !band_needed[bi] && selections[base + bi].needs(entry.zone_tile) {
                            band_needed[bi] = true;
                        }
                    }
                }
            }
            let wanted: Vec<usize> = (0..nb).filter(|&bi| band_needed[bi]).collect();
            if wanted.is_empty() {
                continue;
            }
            let mut visit = |bi: usize, band: TileBand<'_>| -> Result<()> {
                if has_small {
                    for &(zone_idx, spans, cells) in &tile.small_entries {
                        band.each_block(spans, |values| small_sink(zone_idx, bi, values, 1.0))?;
                        let mut err: Option<anyhow::Error> = None;
                        band.each_cell(cells, |v, frac| {
                            if err.is_none()
                                && let Err(e) = small_sink(zone_idx, bi, &[v], frac)
                            {
                                err = Some(e);
                            }
                        });
                        if let Some(e) = err {
                            return Err(e);
                        }
                    }
                }
                for entry in &tile.large_entries {
                    let sel = &mut selections[entry.slot * nb + bi];
                    if sel.needs(entry.zone_tile) {
                        sel.observe(entry.zone_tile, entry.spans, entry.cells, &band)?;
                    }
                }
                Ok(())
            };
            read_batch_tile(
                scan, tile, bands, &wanted, io, cancel, &mut reads, &mut visit,
            )?;
        }
        let mut undecided = Vec::with_capacity(open.len());
        for i in open {
            if !selections[i].end_pass()? {
                undecided.push(i);
            }
        }
        open = undecided;
        pass += 1;
    }
    Ok(reads)
}

#[allow(clippy::too_many_arguments)]
fn read_batch_tile(
    scan: &Scan<'_>,
    tile: &BatchQuantileTile<'_>,
    bands: &[usize],
    mut wanted: &[usize],
    io: &mut SliceIo,
    cancel: &AtomicBool,
    reads: &mut Reads,
    visit: &mut impl FnMut(usize, TileBand<'_>) -> Result<()>,
) -> Result<()> {
    let source = scan.source;
    let max_bytes = io.tile_bytes;
    while !wanted.is_empty() {
        check_cancel(cancel)?;
        let n = wanted.len().min(source.max_read_bands().max(1));
        let mut group: Vec<usize> = wanted[..n].iter().map(|&i| bands[i]).collect();
        while source.read_buffer_bound(tile.width, tile.height, &group)? > max_bytes {
            ensure!(
                group.len() > 1,
                "batch tile allocation budget exceeded even for one band"
            );
            group.pop();
        }
        let (positions, rest) = wanted.split_at(group.len());
        wanted = rest;
        io.reserve(tile.width, tile.height, group.len())?;
        let request = Wanted {
            window: [tile.x, tile.y, tile.width, tile.height],
            bands: &group,
        };
        let mut accept = |views: &[crate::typed_reduce::TypedBandView<'_>], ly, lx| {
            ensure!(
                views.len() == positions.len(),
                "source returned incompatible tile band count"
            );
            for (&i, view) in positions.iter().zip(views) {
                let tb = if ly == 0 && lx == 0 {
                    TileBand::Native(view)
                } else {
                    TileBand::NativeOffset {
                        view,
                        dy: ly,
                        dx: lx,
                    }
                };
                visit(i, tb)?;
            }
            Ok(())
        };
        let mut native = scan.visit_window(request, max_bytes, cancel, &mut |v| accept(v, 0, 0))?;
        // A normalized subwindow fitting the budget says nothing about
        // the size of the physical tile that contains it.
        if native.is_none()
            && let Some((pty, ptx, ly, lx)) = tile.phys_tile
            && let Some((pw, ph)) = source.native_tile_grid()
        {
            let grid = &source.metadata().grid;
            let w = pw.min(grid.width - ptx * pw);
            let h = ph.min(grid.height - pty * ph);
            if (w, h) == (tile.width, tile.height)
                || source
                    .read_buffer_bound(w, h, &group)
                    .is_ok_and(|bound| bound <= max_bytes)
            {
                native = scan.visit_physical(pty, ptx, request, max_bytes, cancel, &mut |v| {
                    accept(v, ly, lx)
                })?;
            }
        }
        let metrics = match native {
            Some(metrics) => metrics,
            None => {
                let (raster, metrics) = read_checked_window(source, request, max_bytes, cancel)?;
                for (&i, band) in positions.iter().zip(&raster.bands) {
                    let tb = TileBand::Window {
                        values: &band.values,
                        valid: &band.valid,
                        width: tile.width,
                    };
                    visit(i, tb)?;
                }
                metrics
            }
        };
        reads.tiles += 1;
        reads.pixels += (tile.width * tile.height * positions.len()) as u64;
        reads.metrics.raster_io_calls += metrics.raster_io_calls;
        reads.metrics.read_decode_ms += metrics.read_decode_ms;
    }
    Ok(())
}

/// Read tiles until every selection is exact. `bands[i]` belongs to `selections[i]`, and one read
/// serves every band that needs the tile.
pub(crate) fn run<T: Borrow<NativeTileTask> + Sync>(
    scan: &Scan<'_>,
    tasks: &[T],
    bands: &[usize],
    selections: &mut [Selection],
    max_bytes: usize,
    cancel: &AtomicBool,
) -> Result<Reads> {
    let budget = ReadBudget {
        shared: None,
        bytes: max_bytes,
        windows: usize::MAX,
        threads: 1,
    };
    run_bounded(scan, tasks, bands, selections, budget, cancel)
}

pub(crate) struct ReadBudget<'a> {
    pub(crate) shared: Option<&'a crate::source::SharedSource>,
    pub(crate) bytes: usize,
    pub(crate) windows: usize,
    pub(crate) threads: usize,
}

/// A collection pass has no worker histograms and discovers no new boundary
/// cells. Its forks share the allowance for values. Fit their tile states and
/// simultaneous reads in the existing read buffer. On a server keep the
/// original request order.
fn collection_workers<T: Borrow<NativeTileTask>>(
    source: &dyn WindowSource,
    tasks: &[T],
    bands: &[usize],
    selections: &[Selection],
    budget: &ReadBudget<'_>,
) -> Option<(usize, usize)> {
    if budget.threads <= 1
        || source.requests_at_once() != 0
        || bands.len() > source.max_read_bands()
        || selections.iter().any(|s| s.pass != Pass::Collect)
    {
        return None;
    }
    let mut scratch = 4096usize;
    for selection in selections {
        let state = selection.tiles.len() * (size_of::<Extent>() + 1)
            + selection.ranges.len() * size_of::<Range>()
            + selection.pixels.len() * size_of::<u64>()
            + size_of::<Selection>();
        scratch = scratch.checked_add(state)?;
    }
    let mut bound = 0;
    let mut wanted = 0;
    for (i, task) in tasks.iter().enumerate() {
        if selections.iter().any(|s| s.needs(i)) {
            let task = task.borrow();
            bound = bound.max(
                source
                    .read_buffer_bound(task.width, task.height, bands)
                    .ok()?,
            );
            wanted += 1;
        }
    }
    let workers = budget
        .threads
        .min(wanted)
        .min(budget.bytes / scratch.checked_add(bound)?);
    (workers > 1).then(|| (workers, budget.bytes / workers - scratch))
}

/// Read only tiles still needed by a band. Repeated passes share one limit.
pub(crate) fn run_bounded<T: Borrow<NativeTileTask> + Sync>(
    scan: &Scan<'_>,
    tasks: &[T],
    bands: &[usize],
    selections: &mut [Selection],
    budget: ReadBudget<'_>,
    cancel: &AtomicBool,
) -> Result<Reads> {
    let source = scan.source;
    let mut reads = Reads::default();
    let mut open: Vec<usize> = (0..selections.len()).collect();
    while !open.is_empty() {
        check_cancel(cancel)?;
        if budget.windows != usize::MAX {
            let mut left = budget.windows.saturating_sub(reads.tiles);
            let group = source.max_read_bands().max(1);
            for ti in 0..tasks.len() {
                if ti % 1024 == 0 {
                    check_cancel(cancel)?;
                }
                let count = open.iter().filter(|&&i| selections[i].needs(ti)).count();
                left = left
                    .checked_sub(count.div_ceil(group))
                    .ok_or_else(|| anyhow::anyhow!("source summary read budget exceeded"))?;
            }
        }
        let read =
            |scan: &Scan<'_>, ti: usize, states: &mut [Selection], reads: &mut Reads, max_bytes| {
                let task = tasks[ti].borrow();
                let wanted: Vec<usize> = open
                    .iter()
                    .copied()
                    .filter(|&i| states[i].needs(ti))
                    .collect();
                let visit = |i: usize, band: TileBand<'_>| {
                    states[i].observe(ti, &task.spans, &task.cells, &band)
                };
                read_tile(scan, task, bands, &wanted, max_bytes, cancel, reads, visit)
            };
        if open.len() == selections.len()
            && let Some(reader) = budget.shared
            && let Some((workers, bytes)) =
                collection_workers(source, tasks, bands, selections, &budget)
        {
            let parts = crate::parallel::take_turns(
                workers,
                tasks.len(),
                cancel,
                || {
                    Ok((
                        Scan::bounded(reader),
                        selections
                            .iter()
                            .map(|s| s.fork(workers))
                            .collect::<Vec<_>>(),
                        Reads::default(),
                    ))
                },
                |(worker, forks, counted), ti| read(worker, ti, forks, counted, bytes),
                |(_, forks, counted)| (forks, counted),
            )?;
            for (forks, counted) in parts {
                for (selection, fork) in selections.iter_mut().zip(forks) {
                    selection.absorb(fork)?;
                }
                reads.tiles += counted.tiles;
                reads.pixels += counted.pixels;
                reads.metrics.raster_io_calls += counted.metrics.raster_io_calls;
                reads.metrics.read_decode_ms += counted.metrics.read_decode_ms;
            }
        } else {
            for ti in 0..tasks.len() {
                read(scan, ti, selections, &mut reads, budget.bytes)?;
            }
        }
        let mut undecided = Vec::with_capacity(open.len());
        for i in open {
            if !selections[i].end_pass()? {
                undecided.push(i);
            }
        }
        open = undecided;
    }
    Ok(reads)
}

/// The tiles of a zone, for several threads to read.
pub(crate) trait Tiles: Sync {
    fn len(&self) -> usize;
    /// The whole and the partly covered pixels of the zone in a tile.
    fn pixels(&self, tile: usize) -> (&[Span], &[Cell]);
    /// Get what the first of these reads need from a server, up to about [`WAVE_BYTES`]. Each is a
    /// tile with some bands.
    fn download(&self, reads: &[(usize, Vec<usize>)]) -> Result<Ahead>;
    /// Read some bands of a tile. `visit` gets each with its position in `bands`.
    fn read(
        &self,
        tile: usize,
        bands: &[usize],
        visit: &mut dyn FnMut(usize, &TypedBandView<'_>) -> Result<()>,
    ) -> Result<()>;
}

/// Most memory for the counts of all threads in [`run_parallel`].
const FORK_BYTES: usize = 1 << 30;
/// What is downloaded together, while the threads use what came before it.
pub(crate) const WAVE_BYTES: usize = 64 << 20;
/// Most memory for downloads that are kept for the next pass.
const KEPT_BYTES: usize = 256 << 20;

/// Like [`run`], on several threads. There is one selection for each band.
pub(crate) fn run_parallel(
    tiles: &impl Tiles,
    selections: &mut [Selection],
    threads: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    let mut open: Vec<usize> = (0..selections.len()).collect();
    let (mut kept, mut kept_bytes) = (Vec::new(), 0);
    while !open.is_empty() {
        let bands_of = |tile: usize| {
            let bands = open.iter().copied();
            bands
                .filter(|&i| selections[i].needs(tile))
                .collect::<Vec<_>>()
        };
        let reads: Vec<(usize, Vec<usize>)> = (0..tiles.len())
            .map(|tile| (tile, bands_of(tile)))
            .filter(|(_, bands)| !bands.is_empty())
            .collect();
        let buckets = |i: &usize| {
            let ranges = selections[*i].ranges.iter();
            ranges.map(|r| r.counts.len()).sum::<usize>()
        };
        let counts: usize = open.iter().map(buckets).sum();
        let threads = threads.min(FORK_BYTES / (8 * counts).max(1)).max(1);
        let download = |first: usize| tiles.download(&reads[first..]);
        in_waves(reads.len(), download, |wave, Ahead { bytes, held, .. }| {
            let shared = &*selections;
            let forks = crate::parallel::collect_with(
                threads,
                wave.len(),
                cancel,
                || {
                    let forks = open.iter().map(|&i| shared[i].fork(threads));
                    Ok(forks.collect::<Vec<_>>())
                },
                |forks, i| {
                    let (tile, bands) = &reads[wave.start + i];
                    let (spans, cells) = tiles.pixels(*tile);
                    tiles.read(*tile, bands, &mut |i, view| {
                        let position = open.binary_search(&bands[i]).expect("an open band");
                        forks[position].observe(*tile, spans, cells, &TileBand::Native(view))
                    })
                },
            )?;
            for (position, fork) in forks.into_iter().flat_map(|f| f.into_iter().enumerate()) {
                selections[open[position]].absorb(fork)?;
            }
            if kept_bytes + bytes <= KEPT_BYTES {
                kept_bytes += bytes;
                kept.push(held);
            }
            Ok(())
        })?;
        let mut undecided = Vec::with_capacity(open.len());
        for i in open {
            if !selections[i].end_pass()? {
                undecided.push(i);
            }
        }
        open = undecided;
    }
    Ok(())
}

/// What one band holds in a set of tiles.
#[derive(Default)]
pub(crate) struct Survey {
    /// Extent of the valid whole pixels, per tile.
    pub(crate) tiles: Vec<Extent>,
    /// Value and covered fraction of every valid partly covered cell.
    pub(crate) cells: Vec<(f64, f64)>,
}

/// Read every tile once for all bands, and reduce it into `accumulators` at the same time.
#[allow(clippy::too_many_arguments)]
pub(crate) fn survey(
    scan: &Scan<'_>,
    tasks: &[NativeTileTask],
    bands: &[usize],
    accumulators: &mut [Acc],
    max_bytes: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<Survey>, Reads)> {
    let mut reads = Reads::default();
    let mut surveys: Vec<Survey> = bands.iter().map(|_| Survey::default()).collect();
    let all: Vec<usize> = (0..bands.len()).collect();
    for task in tasks {
        let visit = |i: usize, band: TileBand<'_>| {
            let TileBand::Native(view) = band else {
                anyhow::bail!("source stopped serving native tiles");
            };
            reduce_typed_tile_into(
                &mut accumulators[i],
                view,
                &task.spans,
                &task.cells,
                None,
                cancel,
            )?;
            surveys[i].tiles.push(Extent::of(&band, &task.spans)?);
            band.each_cell(&task.cells, |value, fraction| {
                surveys[i].cells.push((value, fraction))
            });
            Ok(())
        };
        read_tile(
            scan, task, bands, &all, max_bytes, cancel, &mut reads, visit,
        )?;
    }
    Ok((surveys, reads))
}

/// Decode one tile for the bands at positions `wanted`, and pass each of them to `visit`.
#[allow(clippy::too_many_arguments)]
fn read_tile(
    scan: &Scan<'_>,
    task: &NativeTileTask,
    bands: &[usize],
    wanted: &[usize],
    max_bytes: usize,
    cancel: &AtomicBool,
    reads: &mut Reads,
    mut visit: impl FnMut(usize, TileBand<'_>) -> Result<()>,
) -> Result<()> {
    let source = scan.source;
    check_cancel(cancel)?;
    for wanted in wanted.chunks(source.max_read_bands().max(1)) {
        let group: Vec<usize> = wanted.iter().map(|&i| bands[i]).collect();
        let request = Wanted {
            window: [task.x, task.y, task.width, task.height],
            bands: &group,
        };
        let native = scan.visit_physical(
            task.tile_y,
            task.tile_x,
            request,
            max_bytes,
            cancel,
            &mut |views| {
                ensure!(
                    views.len() == wanted.len(),
                    "source returned incompatible tile band count"
                );
                for (&i, view) in wanted.iter().zip(views) {
                    visit(i, TileBand::Native(view))?;
                }
                Ok(())
            },
        )?;
        let metrics = match native {
            Some(metrics) => metrics,
            None => {
                let (raster, metrics) = read_checked_window(source, request, max_bytes, cancel)?;
                for (&i, band) in wanted.iter().zip(&raster.bands) {
                    let band = TileBand::Window {
                        values: &band.values,
                        valid: &band.valid,
                        width: task.width,
                    };
                    visit(i, band)?;
                }
                metrics
            }
        };
        reads.tiles += 1;
        reads.pixels += (task.width * task.height * wanted.len()) as u64;
        reads.metrics.raster_io_calls += metrics.raster_io_calls;
        reads.metrics.read_decode_ms += metrics.read_decode_ms;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        aggregate::{Options, Recipe},
        coverage::{Cell, Span},
    };
    use num_bigint::BigInt;
    use num_rational::BigRational;
    use num_traits::Zero;

    #[test]
    fn widening_the_survey_retains_every_count_in_its_new_bucket() {
        for bits in [2, 8, 16] {
            let mut range = Range::new(0, u64::MAX, bits);
            range.counts = vec![0; range.buckets()];
            let mut seen = Vec::new();
            let center = key_of(-1024.);
            let keys = (0..64).map(|bit| center ^ (1 << bit));
            for key in [center, center]
                .into_iter()
                .chain(keys)
                .chain([0, u64::MAX])
            {
                range.cover(key, key, seen.is_empty());
                let i = range.bucket(key);
                range.counts[i] += 1;
                seen.push(key);
                let mut expected = vec![0; 1 << bits];
                for &value in &seen {
                    let bucket = range.bucket(value);
                    let (lo, hi) = range.bucket_keys(bucket);
                    assert!((lo..=hi).contains(&value));
                    expected[bucket] += 1;
                }
                assert_eq!(range.counts, expected);
            }
        }
    }

    struct Random(u64);
    impl Random {
        /// SplitMix64.
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
        fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
        fn sign(&mut self) -> f64 {
            if self.below(2) == 0 { -1.0 } else { 1.0 }
        }
    }

    const FAMILIES: u64 = 8;

    /// Distributions that are awkward for buckets on the bits of a float.
    fn value(random: &mut Random, family: u64) -> f64 {
        let u = random.unit();
        match family {
            0 => u,
            1 => 1000.0 * u - 500.0,
            // Few distinct values, including both zeros.
            2 => random.sign() * (u * 4.0).floor(),
            // A narrow range inside one exponent.
            3 => 1024.0 + u,
            // Two clusters, so a rank can fall exactly between them.
            4 => random.sign() * (1.0 + u),
            5 => random.sign() * f64::from_bits(random.below(40)),
            6 if random.below(10) < 8 => 0.0,
            6 => u * 1e300,
            // Neighbouring floats.
            _ => 1.0 + random.below(5) as f64 * EPS,
        }
    }

    struct Case {
        tiles: Vec<Vec<f64>>,
        cells: Vec<(f64, f64)>,
        probabilities: Vec<f64>,
        limits: Limits,
    }

    impl Case {
        fn random(random: &mut Random) -> Self {
            let family = random.below(FAMILIES);
            let mut tiles: Vec<Vec<f64>> = Vec::new();
            for _ in 0..1 + random.below(9) {
                let flat = random.below(5) == 0;
                let first = value(random, family);
                let n = random.below(60);
                tiles.push(
                    (0..n)
                        .map(|_| if flat { first } else { value(random, family) })
                        .collect(),
                );
            }
            let mut cells = Vec::new();
            for _ in 0..random.below(3) * random.below(12) {
                // Quarters give exact ties; arbitrary fractions give rounded sums.
                let fraction = match random.below(2) {
                    0 => (1 + random.below(4)) as f64 / 4.0,
                    _ => 1.0 - random.unit(),
                };
                cells.push((value(random, family), fraction));
            }
            let mut probabilities: Vec<f64> = (0..1 + random.below(5))
                .map(|_| match random.below(8) {
                    0 => 0.0,
                    1 => 1.0,
                    2 => 0.5,
                    3 => random.unit(),
                    // Close together, and often an exact rank.
                    _ => random.below(101) as f64 / 100.0,
                })
                .collect();
            probabilities.sort_by(f64::total_cmp);
            probabilities.dedup();
            Self {
                tiles,
                cells,
                probabilities,
                limits: Limits {
                    bucket_bits: 2 + random.below(3) as u32,
                    distinct: 1 + random.below(8) as usize,
                    values: random.below(3) as usize * random.below(50) as usize,
                },
            }
        }

        /// The smallest value whose cumulative mass reaches `p` times the total, in exact arithmetic
        /// and with `p` as the decimal number that is written.
        fn expected(&self) -> Vec<Option<f64>> {
            let exact = |x: f64| BigRational::from_float(x).unwrap();
            let decimal = |p: f64| {
                let text = p.to_string();
                let decimals = text
                    .split_once('.')
                    .map_or(0, |(_, decimals)| decimals.len());
                let digits: BigInt = text.replace('.', "").parse().unwrap();
                BigRational::new(digits, BigInt::from(10).pow(decimals as u32))
            };
            let mut masses: Vec<(f64, f64)> = self.cells.clone();
            masses.extend(self.tiles.iter().flatten().map(|&v| (v, 1.0)));
            for m in &mut masses {
                m.0 += 0.0;
            }
            masses.sort_by(|a, b| a.0.total_cmp(&b.0));
            let total = masses
                .iter()
                .fold(BigRational::zero(), |sum, m| sum + exact(m.1));
            self.probabilities
                .iter()
                .map(|&p| {
                    let rank = decimal(p) * &total;
                    let mut cumulative = BigRational::zero();
                    masses
                        .iter()
                        .find(|m| {
                            cumulative += exact(m.1);
                            cumulative >= rank
                        })
                        .map(|m| m.0)
                })
                .collect()
        }

        fn extents(&self) -> Vec<Extent> {
            self.tiles
                .iter()
                .map(|tile| {
                    let mut extent = Extent::default();
                    for &v in tile {
                        extent.add(key_of(v), 1);
                    }
                    extent
                })
                .collect()
        }

        /// One row holding the tile's whole pixels. The last tile also holds the partial cells.
        fn task(&self, i: usize, tile: &[f64]) -> (NativeTileTask, Vec<f64>) {
            let mut values = tile.to_vec();
            let mut cells = Vec::new();
            if i + 1 == self.tiles.len() {
                for &(v, fraction) in &self.cells {
                    let (row, col) = (0, values.len());
                    cells.push(Cell { row, col, fraction });
                    values.push(v);
                }
            }
            let whole = Span {
                row: 0,
                start: 0,
                end: tile.len(),
            };
            let task = NativeTileTask {
                tile_y: 0,
                tile_x: i,
                x: 0,
                y: 0,
                width: values.len(),
                height: 1,
                spans: vec![whole],
                cells,
            };
            (task, values)
        }

        fn run(&self, selection: Selection) -> Result<Vec<Option<f64>>> {
            self.run_with(0, selection)
        }

        fn run_with(&self, workers: usize, mut selection: Selection) -> Result<Vec<Option<f64>>> {
            let options = Options {
                statistics: Some(vec!["quantiles".into()]),
                quantiles: Some(self.probabilities.clone()),
                ..Default::default()
            };
            let mut reducers = Reducers::new(&Recipe::new(&options));
            if !selection.surveyed {
                for &(v, fraction) in &self.cells {
                    reducers.push_quantile_sample(v, fraction, None)?;
                }
            }
            loop {
                let mut forks: Vec<_> = (0..workers).map(|_| selection.fork(workers)).collect();
                for (i, tile) in self.tiles.iter().enumerate() {
                    if selection.needs(i) {
                        let (task, values) = self.task(i, tile);
                        let band = TileBand::Window {
                            values: &values,
                            valid: &vec![true; values.len()],
                            width: values.len(),
                        };
                        // Without forks the selection does all itself.
                        let worker = match workers {
                            0 => &mut selection,
                            _ => &mut forks[i % workers],
                        };
                        worker.observe(i, &task.spans, &task.cells, &band)?;
                    }
                }
                for fork in forks {
                    selection.absorb(fork)?;
                }
                if selection.end_pass()? {
                    break;
                }
            }
            selection.finish(&mut reducers)?;
            let result = reducers.finish(&AtomicBool::new(false))?;
            Ok(result.quantiles.unwrap().values)
        }

        fn resume(&self, intervals: impl Iterator<Item = (u64, u64)>) -> Result<Vec<Option<f64>>> {
            let targets = self
                .probabilities
                .iter()
                .zip(intervals)
                .map(|(&p, (lo, hi))| (p, lo, hi))
                .collect();
            let fixed = self.cells.iter().map(|c| (key_of(c.0), c.1)).collect();
            self.run(Selection::resume_with(
                targets,
                self.extents(),
                fixed,
                self.limits,
            ))
        }
    }

    #[test]
    fn keys_keep_the_order_and_the_value() {
        let values = [
            f64::MIN,
            -1.5,
            -f64::MIN_POSITIVE,
            -f64::from_bits(1),
            0.0,
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            1.5,
            f64::MAX,
        ];
        assert!(values.windows(2).all(|w| key_of(w[0]) < key_of(w[1])));
        assert!(values.iter().all(|&v| value_of(key_of(v)) == v));
        assert_eq!(key_of(-0.0), key_of(0.0));
    }

    #[test]
    fn a_survey_matches_the_definition() {
        let mut random = Random(1);
        for i in 0..1500 {
            let case = Case::random(&mut random);
            for workers in [0, 1, 3] {
                let selection =
                    Selection::survey_with(&case.probabilities, case.tiles.len(), case.limits);
                let found = case.run_with(workers, selection).unwrap();
                assert_eq!(found, case.expected(), "case {i}, {workers} workers");
            }
        }
    }

    #[test]
    fn known_intervals_give_the_same_result() {
        let mut random = Random(2);
        for i in 0..1500 {
            let case = Case::random(&mut random);
            let expected = case.expected();
            // Any interval that holds the quantile must work, from one value to everything.
            let intervals: Vec<(u64, u64)> = expected
                .iter()
                .map(|v| {
                    let key = key_of(v.unwrap_or(0.0));
                    let mut slack = || random.next() >> random.below(65).min(63);
                    (key.saturating_sub(slack()), key.saturating_add(slack()))
                })
                .collect();
            assert_eq!(
                case.resume(intervals.into_iter()).unwrap(),
                expected,
                "case {i}"
            );
        }
    }

    /// If the caller's interval is wrong, the result must be an error, never a wrong value.
    #[test]
    fn wrong_intervals_never_give_a_wrong_value() {
        let mut random = Random(3);
        let mut rejected = 0;
        for i in 0..1500 {
            let case = Case::random(&mut random);
            let family = random.below(FAMILIES);
            let intervals: Vec<(u64, u64)> = case
                .probabilities
                .iter()
                .map(|_| {
                    let (a, b) = (value(&mut random, family), value(&mut random, family));
                    (key_of(a.min(b)), key_of(a.max(b)))
                })
                .collect();
            match case.resume(intervals.into_iter()) {
                Ok(values) => assert_eq!(values, case.expected(), "case {i}"),
                Err(_) => rejected += 1,
            }
        }
        assert!(rejected > 300, "only {rejected} intervals were rejected");
    }
}
