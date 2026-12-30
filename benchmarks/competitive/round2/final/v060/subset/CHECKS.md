# Correctness and admin on 516d5cc

**Pass for the 17 pre-timing studies.** [The registration](PLAN.md) requires these measurements and their public artifact reviews before the speed tests. The following checks are on the SHA from the [handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8216772879). The timing control is `c49fa75`. The two regression reproducers still fail as expected on `23155a0`. Backward compatibility is also checked with `3071aa4`.

| Evidence | Independent outcome |
|---|---|
| [Candidate](public/probes) and [release](public/next-smoke) | `check_candidate.py` passed. `check_release.py` passed both origins and 576 rows. |
| [Contacts and ties](public/next-gate) | Direct, SKV and plans passed the positive-support contract, including offsets of 4, 5, 22 and 23 ULPs. All 26,100 contact and 14,112 rank/class rows passed. |
| [Stepped edges](public/round-step) | All 9,504 rows passed. This includes 528 previous errors and 8,976 previously correct answers. The 432 exact clips agreed. |
| [Additional shapes and cross-binding checks](public/final-transfer) | All 15,840 rows from 720 geometries passed. Node 22.23.5 and 24.22.3 each retained 16 mixed IDs including 11 BigInts. Each passed 14 table checks, 23 exports, six Python reads and seven refusal cases. |
| [SKZP v2](public/round-identity) | Six wide IDs remained distinct. All 40 Python/native and 14 Node memory cases passed. The five damage classes were rejected. |
| [Multi-block geometry](public/round-orthogonal) | The two worker counts and four tile grids agreed in 132,480 rows. |
| [Padding](public/next-depth) and [reflections and endpoints](public/next-extent) | All 7,800 directional checks, 48 area, 24 projection and 3,240 multi-chunk rows passed. |
| [Affine](public/affine) and [partitions](public/partitions) | No wrong answers in 18,144 affine rows or 2,880 merges per partition pass, including the 512 × 512 diamond. |
| [Codec, geometry and weights](public/challenge) | All 320 typed windows, 34,987,546 samples and 6,336 table rows per pass agreed. The array replay also passed. |
| [Strip prefixes, packed samples and masks](public/prefixes) | Each pass covered 216 windows, 100,382 window samples and 72 tables. |
| [Stacks](public/next-gate) and [metadata](public/next-metadata) | The original 1,792 query rows passed. The metadata study checked 22,855,602 scalar and mask positions on 65 files and enforced all 145 limits. |
| [Extra source formats and versions](public/surface060) | 13 rasters, 4,053,027 input samples and 91 builds. All 91 cross-version reads passed. Default, explicit auto and fixed recipes agreed with their expected settings. Runtime, CLI and manifest identities agreed on 0.6.0. |
| [Original HTTP](public/probes) and [corrected header checks](public/remote-repeat) | All 65 profiles matched `c49fa75`. Nine retain overlapping bytes. The cold band-planar read made eight data GETs and repeat made zero. Both formats passed 28 mutation cases and 65 invalid inputs in total. |
| [Compact areas and local file changes](public/local516) | Both versions returned 236,640 identical values over 320 calls, including NoData, masks, blocked edges and 15/16-area groups. Every value matched the integer-overlap reference exactly. Each version passed 384 concurrent visits with 7,393 checked samples and 98 pre-existing mutations. |

**Low-level behavior changed.** In four of eight write-inside-callback cases the candidate returned from a cached Rust tile visit before reporting the change. The earlier reader rejected those changes inside the primitive. Both builds blocked all eight on the final check. The [local contract](LOCAL.md) and [extra application check](QUERY.md) distinguish those two boundaries. Rust callers should check the identity at the end of the scan before using a result.

## Query boundaries after a local change

[Source](https://github.com/FlorentCf/skarve/actions/runs/52732135977) · [Artifact review](https://github.com/FlorentCf/skarve/actions/runs/52733970627) · [Full records](public/query516) · [Test design](QUERY.md)

The supplemental application check found **no release of a changed result** on either version. For each binary, Python refused 36 of 36 changes and Node refused 48 of 48. These counts include 12 Node `withVerifiedQuery` callbacks that changed the file after reading the window. All 12 failed before returning the provisional answer and closed the source. All 84 affected handles remained blocked after restoring the file. Reopening succeeded. Clean transactions and the sum checks agreed with the independent oracle.

This covers local requests for windows, single polygons and 16-area tables with masks and NoData at both 128 and 256. It tests deliberate changes at known points. It does not prove that every possible concurrent write or filesystem behaves identically. The Rust difference above remains relevant to direct consumers of the low-level visitor.

## Rwanda admin, one CPU

[Source](https://github.com/FlorentCf/skarve/actions/runs/52731759563) · [Artifact review](https://github.com/FlorentCf/skarve/actions/runs/52733288005) · [Complete worker records](public/final-admin)

All three methods excluded a 5% slowdown. Each method used one warm-up and 61 measured adjacent pairs on the same worker. The time columns are separate medians in ms. The change is computed from paired ratios. Positive values mean slower. The simultaneous limits use all three methods.

| Method | `516d5cc` ms | `c49fa75` ms | Change | Time limits |
|---|---:|---:|---:|---:|
| Direct | 14.234920 | 14.320819 | −0.43% | −1.53% to +0.61% |
| Existing SKV | 14.275060 | 14.288821 | +0.04% | −0.92% to +0.72% |
| Construct plan and call four times | 17.249844 | 17.434735 | −1.50% | −2.17% to −0.49% |

The 416-area comparison checked 309,504 output fields. Every paired answer matched and the archive digests agreed. The single-band SKV control retained 256-pixel chunks, byte delta, DEFLATE and 117,938 bytes across all six builds. Conversion time is separate from the query clock.
