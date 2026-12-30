# Correctness evidence for 8a91b07

**All 20 executable studies passed.** Independent review of the public measurement artifacts finished before the first performance dispatch. The tests found no incorrect numerical result. A separate [source check](#remaining-source-question) remains open.

[Plan](PLAN.md) · [Verification code](gates.py) · [Additional oracle](span_oracle.py) · [Public evidence](public) · [Handoff](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8226682483)

## What changed

**SKV now detects a write during a cached Rust tile visit before the call returns.** On [516d5cc](../CHECKS.md), four of the eight cases reported the change only at the final identity check. On [8a91b07](public/local516) all eight failed at the call itself. All 98 mutations already present at entry were refused. Four readers made 384 concurrent visits with 7,393 checked samples. Independent [Python and Node queries](public/query516) blocked all 36 and 48 calls respectively, including 12 Node transactions with a change inside the callback. These counts apply to each tested binary.

**Auto layout now requires both dimensions to exceed 512 pixels** before choosing 128-pixel chunks for multi-band, multi-byte sources. Single bands and one-byte sources stayed at 256. The [13 original fixtures](public/surface060) retained the expected fields, raw samples and validity masks in all 91 cross-version reads. These fixtures all select 256 under the new rule. They include 4,053,027 input samples, incorrect option refusals, CLI checks and the Rust metadata and URL controls. The [12 additional fixtures](public/spans-check) test the new boundary directly. For each raster the approved build read the new default, explicit auto and both fixed edges. All 48 reads matched the regenerated samples and masks. The selected fixed layout also matched default and explicit auto for all recorded receipt fields and bytes of storage.

| Width × height | Data | Bands | Auto edge | Predictor |
|---|---|---:|---:|---|
| 511 × 513, 512 × 513, 513 × 511, 513 × 512, 512 × 512 | UInt16 | 2 | 256 | Byte delta |
| 513 × 513 | UInt16 | 2 | 128 | Byte delta |
| 513 × 513 | UInt8 | 5 | 256 | None |
| 515 × 517 | Float32 | 1 | 256 | Byte delta |
| 517 × 515 | Float32 | 3 | 128 | Byte delta |
| 648 × 389 | Float32 | 7 | 256 | Byte delta |
| 389 × 648 | Int16 | 3 | 256 | Byte delta |
| 521 × 530 | Float64 | 2 | 128 | Byte delta |

**The new clipping and interleaved-band checks agree with the approved version.** The [additional study](public/spans-check) requests all bands in reverse order from five-band UInt8 and seven-band Float32 rasters with or without NoData. These are native pixel-interleaved LZW TIFFs with 128-pixel tiles. It also checks both SKV tile sizes and a prepared plan. The four paths, two worker counts and four metric sets cover **55,296 values per build**. No output changed between builds or with worker count. This checks public behavior and does not instrument the CPU dispatch choice.

The independent reference clips each of 32 polygons to unit squares with exact fractions. It checks area conservation and visits 30,432 cells with positive area. The shapes include reflected 15-, 16- and 17-vertex polygons centered on four-tile intersections, a full tile, two other slanted shapes and 17 widths ending at the last pixel. Maximum absolute error against the rational reference was 1.46 × 10⁻¹¹ for UInt8 and 5.69 × 10⁻¹⁴ for Float32, within the [registered bounds](PLAN.md). Pixel counts and extrema agreed exactly. On the [separate compact areas and masks](public/local516), all 236,640 outputs per build agreed exactly over 320 calls.

## Locked cases

| Evidence | What the independent review established |
|---|---|
| [Candidate](public/probes) and [release](public/next-smoke) | Both standalone checks passed, including 576 release rows. |
| [Contacts, ranks and classes](public/next-gate) | Direct, SKV and prepared plans passed the positive-support contract, including 4, 5, 22 and 23 ULPs. All 26,100 contact and 14,112 tie rows passed. The older strict-positive comparison still differs at 32 points inside the documented blur rule. |
| [Step](public/round-step) | All 9,504 rows and 432 exact clips passed. The 528 previous errors stayed corrected and 8,976 previously correct answers were unchanged. |
| [Transfer](public/final-transfer) | All 15,840 geometry rows passed. Node 22.23.5 and 24.22.3 retained 16 mixed IDs including 11 BigInts. Both passed 14 table checks, 23 exports, six Python reads and seven refusal cases. Both failing controls on the old version still failed as expected. |
| [SKZP v2](public/round-identity) | Six wide IDs stayed distinct. The 40 Python/native and 14 Node budget checks passed. The five damage classes were rejected. |
| [Orthogonal](public/round-orthogonal) | The four tile grids and two thread budgets agreed across 132,480 rows. |
| [Padding](public/next-depth), [extent](public/next-extent) | Passed 7,800 directional checks, 48 area, 24 projection and 3,240 multi-chunk rows. |
| [Affine](public/affine), [partitions](public/partitions) | No incorrect results in 18,144 affine rows or the partition and merge checks, including the 512 × 512 diamond. |
| [Codecs](public/challenge), [strip prefixes](public/prefixes) | Agreed on 320 typed windows, 34,987,546 samples and 6,336 table rows per codec pass. The separate prefix check covers 216 windows, 100,382 window samples, 72 tables, masks and packed samples. |
| [Stacks](public/next-gate), [metadata](public/next-metadata) | The original 1,792 query rows and all metadata checks passed. |
| [Original HTTP](public/probes) | All 65 profiles matched `c49fa75`. Nine retain overlapping bytes. |
| [Automatic SKV](public/remote-repeat), [fixed 128](public/remote-128) | Both corrected SKHD studies passed signed URL, invalid input, mutation and quarantine checks. Each tested 65 invalid inputs, 28 mutations and eight explicit transactions across COG and SKV. Cached opens made zero requests. |

## Remaining source question

I [flagged this on PR #20](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8226600237) before the handoff. The new [byte](https://github.com/FlorentCf/skarve/blob/8a91b079d5c5652b2430c2292e8ede65ce8dfb0c/src/typed_reduce.rs#L2989-L3074) and [AVX2 Float32](https://github.com/FlorentCf/skarve/blob/8a91b079d5c5652b2430c2292e8ede65ce8dfb0c/src/typed_reduce.rs#L3155-L3225) loops advance a raw pointer after consuming the last group or scalar. The assertions cover the last read. A full-stride advance after the last pixel can land beyond one past a tightly allocated buffer for a later band. The [view definition](https://github.com/FlorentCf/skarve/blob/8a91b079d5c5652b2430c2292e8ede65ce8dfb0c/src/typed_reduce.rs#L25-L42) specifies a band offset and a stride without requiring trailing allocation space.

Rust’s [`add` safety precondition](https://doc.rust-lang.org/std/primitive.pointer.html#method.add) applies when forming a pointer, even if it is never used again. The successful end-of-row cases show agreement on returned values. They cannot establish this allocation invariant. Before sign-off, provide a guarantee covering all callers or avoid advancing the pointer beyond the last read. Keep tests for exact groups of four and residual samples at the last row in later bands. The evaluation makes no engine edits.
