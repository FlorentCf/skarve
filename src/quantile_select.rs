//! Exact unweighted quantiles over whole pixels, in memory that does not grow with the zone.
//!
//! Every requested probability keeps an interval that certainly contains its quantile. A pass over
//! the tiles counts pixels in ordered buckets of that interval, then each end of the interval moves
//! to the bucket that holds it. Once the distinct values left inside the intervals fit in memory,
//! they are kept exactly. Pixels outside every interval are kept as counts with their extrema, so
//! the final selection in [`Reducers`] still sees exact ranks.
use crate::{
    aggregate::Acc,
    coverage::{Cell, Span},
    downloads::in_waves,
    model::check_cancel,
    reducers::Reducers,
    source::{Ahead, NativeTileTask, ReadMetrics, WindowSource},
    typed_reduce::{TypedBandView, reduce_typed_tile_into},
};
use anyhow::{Result, ensure};
use std::{borrow::Borrow, sync::atomic::AtomicBool};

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

    #[inline]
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
}

#[derive(Clone, Copy)]
struct Limits {
    /// Buckets per interval, as a power of two.
    bucket_bits: u32,
    /// Distinct values kept exactly. More than this and the intervals are narrowed first.
    distinct: usize,
}

const LIMITS: Limits = Limits {
    bucket_bits: 16,
    distinct: 262_144,
};

/// Most memory used by all selections that run together.
pub(crate) const STATE_BYTES: usize = 256 << 20;

/// How [`STATE_BYTES`] is shared.
#[derive(Clone, Copy)]
pub(crate) struct Share {
    /// Bands selected together.
    pub(crate) bands: usize,
    /// Distinct values kept for each of them.
    pub(crate) values: usize,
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
        let values = if remote {
            (STATE_BYTES / bands).saturating_sub(histograms) / value_bytes
        } else {
            0
        };
        Self {
            bands,
            values: values.max(LIMITS.distinct),
            remote,
        }
    }

    fn limits(self) -> Limits {
        Limits {
            distinct: self.values,
            ..LIMITS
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

/// Exact quantile selection for one band.
pub(crate) struct Selection {
    /// Ascending probabilities, so ranks are ascending too.
    targets: Vec<Target>,
    /// Masses that do not come from whole pixels in the tiles, sorted by key before the first use.
    fixed: Vec<(u64, f64)>,
    fixed_sorted: bool,
    /// Whether the first pass found `fixed`, or the caller already owns it.
    surveyed: bool,
    surveying: bool,
    tiles: Vec<Extent>,
    unread: Vec<bool>,
    /// Sorted, disjoint, and covering every target interval.
    ranges: Vec<Range>,
    /// Pixels before, between and after the ranges.
    gaps: Vec<Extent>,
    found: Distinct,
    counting: bool,
    passes: u32,
    limits: Limits,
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
        selection.gaps = vec![Extent::default(); 2];
        selection.unread.fill(true);
        selection.found.full = true;
        selection.counting = true;
        selection.surveyed = true;
        selection.surveying = true;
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
        selection.begin_pass();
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
            surveying: false,
            tiles,
            ranges: vec![],
            gaps: vec![],
            found: Distinct::new(distinct),
            counting: false,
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
        let mut extent = Extent::default();
        if self.surveying {
            let everything = &mut self.ranges[0];
            band.each_pixel(spans, |value| {
                let key = key_of(value);
                extent.add(key, 1);
                everything.counts[(key >> everything.shift) as usize] += 1;
                self.found.add(key, 1);
            });
            band.each_cell(cells, |value, fraction| {
                self.fixed.push((key_of(value), fraction))
            });
            self.tiles[tile] = extent;
        } else {
            band.each_pixel(spans, |value| {
                extent.count += 1;
                self.add(key_of(value), 1);
            });
            ensure!(
                extent.count == self.tiles[tile].count,
                "tile pixel count changed during exact quantile selection"
            );
        }
        self.unread[tile] = false;
        Ok(())
    }

    #[inline]
    fn add(&mut self, key: u64, count: u64) {
        let i = self.ranges.partition_point(|r| r.hi < key);
        match self.ranges.get_mut(i) {
            Some(range) if range.lo <= key => {
                if self.counting {
                    let bucket = range.bucket(key);
                    range.counts[bucket] += count;
                }
                self.found.add(key, count);
            }
            _ => self.gaps[i].add(key, count),
        }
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
            gaps: vec![Extent::default(); self.gaps.len()],
            found: Distinct {
                entries: Vec::new(),
                limit: (self.found.limit / workers).max(LIMITS.distinct),
                full: self.found.full,
            },
            ..*self
        }
    }

    /// Take over what a fork has found.
    fn absorb(&mut self, fork: Self) {
        for (tile, unread) in self.unread.iter_mut().enumerate() {
            if *unread && !fork.unread[tile] {
                *unread = false;
                self.tiles[tile] = fork.tiles[tile];
            }
        }
        self.fixed.extend(fork.fixed);
        for (range, more) in self.ranges.iter_mut().zip(fork.ranges) {
            for (count, more) in range.counts.iter_mut().zip(more.counts) {
                *count += more;
            }
        }
        for (gap, more) in self.gaps.iter_mut().zip(&fork.gaps) {
            gap.merge(more);
        }
        if fork.found.full {
            self.found.full = true;
            self.found.entries = Vec::new();
        }
        for (key, count) in fork.found.entries {
            self.found.add(key, count);
        }
    }

    /// Settle the tiles whose extrema are enough, and mark the others for reading.
    fn begin_pass(&mut self) {
        self.gaps = vec![Extent::default(); self.ranges.len() + 1];
        self.found = Distinct::new(self.limits.distinct);
        let mut constant = Vec::new();
        let mut inside = 0u64;
        for (tile, unread) in self.tiles.iter().zip(&mut self.unread) {
            *unread = false;
            if tile.count == 0 {
                continue;
            }
            let i = self.ranges.partition_point(|r| r.hi < tile.min);
            if self.ranges.get(i).is_none_or(|r| r.lo > tile.max) {
                self.gaps[i].merge(tile);
            } else if tile.min == tile.max {
                constant.push((tile.min, tile.count));
                inside += 1;
            } else {
                *unread = true;
                inside += tile.count;
            }
        }
        // Buckets are only needed if the values inside the ranges might not fit.
        self.counting = inside > self.limits.distinct as u64;
        for range in &mut self.ranges {
            let buckets = if self.counting { range.buckets() } else { 0 };
            range.counts = vec![0; buckets];
        }
        for (key, count) in constant {
            self.add(key, count);
        }
    }

    /// Finish a pass. Returns whether every value that can be a quantile is now known exactly;
    /// if not, another pass has started.
    fn end_pass(&mut self) -> Result<bool> {
        ensure!(
            self.unread.iter().all(|u| !u),
            "exact quantile selection skipped a tile"
        );
        self.surveying = false;
        if !self.found.full {
            return Ok(true);
        }
        // Each pass removes `bucket_bits` bits from the width of an interval.
        self.passes += 1;
        ensure!(
            self.passes <= 64 / self.limits.bucket_bits + 3,
            "exact quantile selection did not converge"
        );
        self.narrow()?;
        self.begin_pass();
        Ok(false)
    }

    /// Move both ends of every interval to the bucket that certainly holds them.
    fn narrow(&mut self) -> Result<()> {
        self.sort_fixed();
        let pixels = self.pixels();
        let mut sweep = Sweep::new(&mut self.targets, &self.fixed, pixels);
        for (gap, range) in self.gaps.iter().zip(&self.ranges) {
            sweep.before(range.lo, gap.count);
            for (bucket, &count) in range.counts.iter().enumerate() {
                sweep.through(range.bucket_keys(bucket).1, count);
            }
        }
        sweep.through(u64::MAX, self.gaps[self.ranges.len()].count);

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
        for (lo, hi) in merged(covers) {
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
        Ok(())
    }

    /// The bucket holding `key`, which lies in a range, with the pixels before and through it.
    fn locate(&self, key: u64) -> Located {
        let i = self.ranges.partition_point(|r| r.hi < key);
        let range = &self.ranges[i];
        let bucket = range.bucket(key);
        let before = self.gaps[..=i].iter().map(|g| g.count).sum::<u64>()
            + self.ranges[..i].iter().flat_map(|r| &r.counts).sum::<u64>()
            + range.counts[..bucket].iter().sum::<u64>();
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

    /// Whole pixels counted in this pass.
    fn pixels(&self) -> u64 {
        self.gaps.iter().map(|g| g.count).sum::<u64>()
            + self.ranges.iter().flat_map(|r| &r.counts).sum::<u64>()
    }

    /// Hand the selected masses to `out`, which computes and certifies the quantiles.
    pub(crate) fn finish(mut self, out: &mut Reducers) -> Result<()> {
        if self.surveyed {
            for &(key, fraction) in &self.fixed {
                out.push_quantile_sample(value_of(key), fraction, None)?;
            }
        }
        // Every value inside the ranges is known, so few of them can still be a quantile.
        self.sort_fixed();
        self.found.compact();
        let pixels = self.gaps.iter().map(|g| g.count).sum::<u64>()
            + self.found.entries.iter().map(|f| f.1).sum::<u64>();
        let mut sweep = Sweep::new(&mut self.targets, &self.fixed, pixels);
        let mut found = self.found.entries.iter().copied().peekable();
        for (gap, range) in self.gaps.iter().zip(&self.ranges) {
            sweep.before(range.lo, gap.count);
            while let Some((key, count)) = found.next_if(|f| f.0 <= range.hi) {
                sweep.before(key, 0);
                sweep.through(key, count);
            }
            sweep.through(range.hi, 0);
        }
        sweep.through(u64::MAX, self.gaps[self.ranges.len()].count);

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
        for block in blocks.iter().chain(&self.gaps) {
            if let Some((min, max, count)) = block.bounds() {
                out.push_pruned_quantile_block(min, max, count)?;
            }
        }
        Ok(())
    }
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

    /// Visit the valid ones of some whole pixels.
    fn each_pixel(&self, spans: &[Span], each: impl FnMut(f64)) {
        fn visit(
            spans: &[Span],
            sample: impl Fn(usize, usize) -> (f64, bool),
            mut each: impl FnMut(f64),
        ) {
            for span in spans {
                for col in span.start..span.end {
                    let (value, valid) = sample(span.row, col);
                    if valid {
                        each(value);
                    }
                }
            }
        }
        // One loop per kind, so the choice is not repeated for every pixel.
        match *self {
            Self::Native(view) => visit(spans, |row, col| view.sample_normalized(row, col), each),
            Self::NativeOffset { view, dy, dx } => visit(
                spans,
                |row, col| view.sample_normalized(row + dy, col + dx),
                each,
            ),
            Self::Window { .. } => visit(spans, |row, col| self.sample(row, col), each),
        }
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

/// One tile shared across multiple zones for multi-zone radix quantile selection in `batch.rs`.
pub(crate) struct BatchQuantileTile<'a> {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    /// `(phys_ty, phys_tx, local_y, local_x)` when contained inside one physical native tile.
    pub phys_tile: Option<(usize, usize, usize, usize)>,
    /// `(slot, spans, cells)` for large zones handled by `Selection` (slot in `0..num_large`).
    pub large_entries: Vec<(usize, &'a [Span], &'a [Cell])>,
    /// `(zone_index, spans, cells)` for co-resident small zones collected directly on pass 0.
    pub small_entries: Vec<(usize, &'a [Span], &'a [Cell])>,
}

/// Multi-zone shared-tile radix quantile selection for `batch.rs`.
///
/// `selections` has length `num_large * bands.len()`, indexed by `slot * bands.len() + bi`.
/// On pass 0, any co-resident small zones also push their exact samples into `small_sink`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_batch(
    source: &dyn WindowSource,
    tiles: &[BatchQuantileTile<'_>],
    bands: &[usize],
    num_large: usize,
    selections: &mut [Selection],
    max_bytes: usize,
    cancel: &AtomicBool,
    mut small_sink: impl FnMut(usize, usize, f64, f64) -> Result<()>,
) -> Result<Reads> {
    let mut reads = Reads::default();
    let nb = bands.len();
    debug_assert_eq!(selections.len(), num_large * nb);
    let mut open: Vec<usize> = (0..selections.len()).collect();
    let mut pass = 0usize;
    while !open.is_empty() || pass == 0 {
        for (ti, tile) in tiles.iter().enumerate() {
            let mut band_needed = vec![false; nb];
            let has_small = pass == 0 && !tile.small_entries.is_empty();
            if has_small {
                band_needed.fill(true);
            } else {
                for &(slot, _, _) in &tile.large_entries {
                    let base = slot * nb;
                    for bi in 0..nb {
                        if !band_needed[bi] && selections[base + bi].needs(ti) {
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
                        let mut err: Option<anyhow::Error> = None;
                        band.each_pixel(spans, |v| {
                            if err.is_none()
                                && let Err(e) = small_sink(zone_idx, bi, v, 1.0)
                            {
                                err = Some(e);
                            }
                        });
                        if let Some(e) = err {
                            return Err(e);
                        }
                        band.each_cell(cells, |v, frac| {
                            if err.is_none()
                                && let Err(e) = small_sink(zone_idx, bi, v, frac)
                            {
                                err = Some(e);
                            }
                        });
                        if let Some(e) = err {
                            return Err(e);
                        }
                    }
                }
                for &(slot, spans, cells) in &tile.large_entries {
                    let sel = &mut selections[slot * nb + bi];
                    if sel.needs(ti) {
                        sel.observe(ti, spans, cells, &band)?;
                    }
                }
                Ok(())
            };
            read_batch_tile(
                source, tile, bands, &wanted, max_bytes, cancel, &mut reads, &mut visit,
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
    source: &dyn WindowSource,
    tile: &BatchQuantileTile<'_>,
    bands: &[usize],
    wanted: &[usize],
    max_bytes: usize,
    cancel: &AtomicBool,
    reads: &mut Reads,
    visit: &mut impl FnMut(usize, TileBand<'_>) -> Result<()>,
) -> Result<()> {
    check_cancel(cancel)?;
    for wanted in wanted.chunks(source.max_read_bands().max(1)) {
        let group: Vec<usize> = wanted.iter().map(|&i| bands[i]).collect();
        let native = if let Some((pty, ptx, ly, lx)) = tile.phys_tile {
            source.visit_native_tile(pty, ptx, &group, max_bytes, cancel, &mut |views| {
                ensure!(
                    views.len() == wanted.len(),
                    "source returned incompatible tile band count"
                );
                for (&i, view) in wanted.iter().zip(views) {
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
            })?
        } else {
            None
        };
        let metrics = match native {
            Some(metrics) => metrics,
            None => {
                let (raster, metrics) = source.read_selected_window_cancellable(
                    tile.x,
                    tile.y,
                    tile.width,
                    tile.height,
                    &group,
                    max_bytes,
                    cancel,
                )?;
                ensure!(
                    raster.bands.len() == wanted.len(),
                    "source returned incompatible tile band count"
                );
                for (&i, band) in wanted.iter().zip(&raster.bands) {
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
        reads.pixels += (tile.width * tile.height * wanted.len()) as u64;
        reads.metrics.raster_io_calls += metrics.raster_io_calls;
        reads.metrics.read_decode_ms += metrics.read_decode_ms;
    }
    Ok(())
}

/// Read tiles until every selection is exact. `bands[i]` belongs to `selections[i]`, and one read
/// serves every band that needs the tile.
pub(crate) fn run<T: Borrow<NativeTileTask>>(
    source: &dyn WindowSource,
    tasks: &[T],
    bands: &[usize],
    selections: &mut [Selection],
    max_bytes: usize,
    cancel: &AtomicBool,
) -> Result<Reads> {
    let mut reads = Reads::default();
    let mut open: Vec<usize> = (0..selections.len()).collect();
    while !open.is_empty() {
        for (ti, task) in tasks.iter().enumerate() {
            let task = task.borrow();
            let wanted: Vec<usize> = open
                .iter()
                .copied()
                .filter(|&i| selections[i].needs(ti))
                .collect();
            let visit = |i: usize, band: TileBand<'_>| {
                selections[i].observe(ti, &task.spans, &task.cells, &band)
            };
            read_tile(
                source, task, bands, &wanted, max_bytes, cancel, &mut reads, visit,
            )?;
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
                selections[open[position]].absorb(fork);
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
    source: &dyn WindowSource,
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
            let mut extent = Extent::default();
            band.each_pixel(&task.spans, |value| extent.add(key_of(value), 1));
            surveys[i].tiles.push(extent);
            band.each_cell(&task.cells, |value, fraction| {
                surveys[i].cells.push((value, fraction))
            });
            Ok(())
        };
        read_tile(
            source, task, bands, &all, max_bytes, cancel, &mut reads, visit,
        )?;
    }
    Ok((surveys, reads))
}

/// Decode one tile for the bands at positions `wanted`, and pass each of them to `visit`.
#[allow(clippy::too_many_arguments)]
fn read_tile(
    source: &dyn WindowSource,
    task: &NativeTileTask,
    bands: &[usize],
    wanted: &[usize],
    max_bytes: usize,
    cancel: &AtomicBool,
    reads: &mut Reads,
    mut visit: impl FnMut(usize, TileBand<'_>) -> Result<()>,
) -> Result<()> {
    check_cancel(cancel)?;
    for wanted in wanted.chunks(source.max_read_bands().max(1)) {
        let group: Vec<usize> = wanted.iter().map(|&i| bands[i]).collect();
        let native = source.visit_native_tile(
            task.tile_y,
            task.tile_x,
            &group,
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
                let (raster, metrics) = source.read_selected_window_cancellable(
                    task.x,
                    task.y,
                    task.width,
                    task.height,
                    &group,
                    max_bytes,
                    cancel,
                )?;
                ensure!(
                    raster.bands.len() == wanted.len(),
                    "source returned incompatible tile band count"
                );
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
            if !selection.surveying {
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
                forks.into_iter().for_each(|fork| selection.absorb(fork));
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
