# Independent checks on `755a6a7`

[Plan](PLAN.md) · [Repeat protocol](../FOLLOWUP.md) · [Full handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8229853677) · [Source check](source_cursor.py) · [Public evidence](public) · [Replay](METHODS.md)

## The six terminal pointer advances are gone

**The specific pointer issue on [8a91b07](../CHECKS.md#remaining-source-question) is resolved.** I reviewed the [complete change](https://github.com/FlorentCf/skarve/compare/8a91b079d5c5652b2430c2292e8ede65ce8dfb0c...755a6a7d59b70385e6618553d69f1fdd4265665d). The single parent and one-file diff are checked again on replay.

For a span ending at the last pixel, let the buffer have `L` bytes, the pixel stride be `s` and the selected band's byte offset be `b`. The last sample starts at `L − s + b`. Another full stride gives `L + b`. When `b > 0` this exceeds one past the allocation. Rust's [pointer addition contract](https://doc.rust-lang.org/std/primitive.pointer.html#method.add) applies when the pointer is formed, even after the last read.

In the replacement, the [byte loops](https://github.com/FlorentCf/skarve/blob/755a6a7d59b70385e6618553d69f1fdd4265665d/src/typed_reduce.rs#L2957-L3121) with and without NoData and the [AVX2 Float32 loop](https://github.com/FlorentCf/skarve/blob/755a6a7d59b70385e6618553d69f1fdd4265665d/src/typed_reduce.rs#L3122-L3301) keep an integer offset. Each forms pointers only for four reads in a group or for a single remaining sample. For a valid interleaved layout, the group guard leaves at least four samples, so the fourth read cannot start after the checked final sample. The byte loops check the last byte. The Float32 loop checks the end of the last four-byte read. A final unused integer increment creates no pointer. The [portable Float32 path](https://github.com/FlorentCf/skarve/blob/755a6a7d59b70385e6618553d69f1fdd4265665d/src/typed_reduce.rs#L3302-L3345) uses indexed bytes and also advances an integer offset.

The [independent model](source_cursor.py) visits every nonempty span ending in the last pixel of a 37 × 19, 128 × 128, 384 × 384 or 647 × 389 tightly stored raster. It covers each band of five-band UInt8 and seven-band Float32. **14,352 spans and 3,510,084 samples** met the read bounds. The former terminal offset would exceed one past the buffer in 11,960 spans. Those counts describe modeled addresses. The previous numerical tests passed. The new [native regression tests](https://github.com/FlorentCf/skarve/blob/755a6a7d59b70385e6618553d69f1fdd4265665d/src/typed_reduce.rs#L4632-L4707) include widths 4 and 8 for whole groups and 1, 3 and 7 for scalar tails on the last row. This review covers the reported terminal advance under valid view dimensions and strides. It is not a general proof for every unsafe operation.

## Executable correctness controls

**All 20 studies passed before timing.** Each [public job](CONTROL_RUNS.md) and its independent artifact review identified `755a6a7d59b70385e6618553d69f1fdd4265665d`. The same candidate library ran on all 20 workers. The [checks](cursor_receipts.py) bind the studies to their immutable versions and earlier control binaries. The prior [step and identity failures](public/final-transfer) still failed on the old control.

### Last pixels, changed files and SKV selection

- The [independent span study](public/spans-check) checked 55,296 values per build against [exact clipping](../span_oracle.py). It covered 32 polygons, 30,432 cells of positive area, reverse band order, with and without NoData, Direct, both SKV edges and the reusable plan on one and four CPUs. It included 17 widths ending at the last pixel. Counts and extrema were exact. Maximum absolute error was 1.46 × 10⁻¹¹ for UInt8 and 5.69 × 10⁻¹⁴ for Float32. No output changed between builds or with worker count. This checks output values without identifying which CPU path ran.
- [Cached tiles](public/local516) caught all eight writes during Rust callbacks before the call returned, including cache hits. All 98 changes present at entry were refused. Four readers made 384 visits and checked 7,393 samples. Across 320 separate numeric calls per version, 236,640 outputs agreed exactly. [Python and Node](public/query516) blocked all 36 and 48 calls respectively, including 12 Node transactions with changes inside callbacks.
- [The 13 original grids](public/surface060) passed 91 compatibility reads covering 4,053,027 source samples. [Twelve additional grids](public/spans-check) passed another 48 reads, including 511, 512 and 513 pixels on each axis. With deflate, multi-band multi-byte grids use 128-pixel chunks only if both dimensions exceed 512. Other tested inputs kept 256. One-byte inputs kept no predictor and multi-byte inputs used byte delta. Default, explicit auto and the selected recipe agreed on samples, masks, recorded receipt fields and storage sizes.

### Locked numerical and transfer controls

| Evidence | Verified result |
|---|---|
| [Candidate](public/probes) and [release](public/next-smoke) | Both standalone checks passed, including 576 release rows. |
| [Boundary and ties](public/next-gate) | Direct, SKV and prepared plans passed 26,100 contact rows and 14,112 tie rows including rank and class decisions. The positive-support checks include 4, 5, 22 and 23 ULPs. The older strict-positive comparison differs at 32 points covered by the documented blur rule. |
| [Steps](public/round-step) | All 9,504 cases and 432 exact clips passed. The 528 previous errors stayed corrected and 8,976 previously correct answers were unchanged. |
| [Projection and padding](public/next-depth), [extent](public/next-extent) | Passed 7,800 directional cases, 48 area, 24 projection and 3,240 multi-chunk rows. |
| [Orthogonal](public/round-orthogonal), [affine](public/affine), [partitions](public/partitions) | No incorrect results across 132,480 multi-block rows with four tile grids, 18,144 affine rows or the partition and merge checks, including the 512 × 512 diamond. |
| [Transfer](public/final-transfer) | All 15,840 geometry rows passed. Node 22.23.5 and 24.22.3 retained 16 mixed IDs including 11 BigInts. Each passed 14 table checks, 23 exports, six Python reads and seven refusal cases. |
| [SKZP v2](public/round-identity) | Six wide IDs remained distinct. All 40 Python/native and 14 Node budget checks passed. All five damage classes were rejected. |
| [Codecs](public/challenge), [strip prefixes](public/prefixes) | Agreed on 320 typed windows, 34,987,546 samples and 6,336 table rows per codec pass. The separate prefix check covers 216 windows, 100,382 window samples, 72 tables, masks and packed samples. |
| [Plan and stack checks](public/next-gate), [metadata](public/next-metadata) | All 1,792 query rows and all metadata checks passed. |

### HTTP and header caches

[All 65 historical HTTP profiles](http.csv) matched the approved version, including nine with overlapping bytes. The [revised default](public/remote-repeat) and [explicit 128](public/remote-128) passed the signed URL, invalid input, mutation and quarantine checks. Each study tested 65 invalid inputs, 28 mutations including 20 HTTP 412 cases, and eight explicit transactions across COG and SKV. Cached opens made zero requests. The [wire report](REMOTE.md) separates open, payload and final checks.

The compressed fixed-128 SKV header was 21,713 bytes here and 21,709 on [the parent](../REMOTE.md). The charged budget stayed at 74,192 bytes and the SKV file at 12,023,116 bytes. The [address saved with each header includes the local server port](https://github.com/FlorentCf/skarve/blob/755a6a7d59b70385e6618553d69f1fdd4265665d/src/header_cache.rs#L108-L122). Compressed snapshot length is reported separately from the required read and identity behavior.

## Release identity and packaging

All four CI jobs and 13 distribution jobs passed on the same SHA. [The attempts](ci-attempts.json) retain the first unassigned macOS job and the 40-minute Linux ExactExtract setup timeout. Neither reached the affected tests before retry. I checked the workflow definitions, job steps, platform roster and [22 artifact metadata records](artifacts.json), including names, source SHA, sizes and digests. The package archives were not independently installed or unpacked.

The release inventory covers Rust, the external example, Python, npm, citation, documentation and the changelog. The source publication audit scanned 1,092 locations with zero findings. The [supplementary comparison](manifest_diff.py) finds only version edits to the five root Rust, Node and Python manifests and locks relative to `c49fa75`. All 203 external Rust packages retain the same names, versions, sources and checksums. Four benchmark and tooling requirements files are unchanged. The external Rust example lock grows from 182 to 198 registry packages. All 16 additions were already in the engine lock. This review does not certify third-party dependency security.
