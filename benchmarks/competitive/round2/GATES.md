# Independent correctness verdict · HOLD

[All 13 gate runs and readbacks](RUNS.md) · [Scores](export/gates.json) ·
[Failed rows](export/step-failures.csv) · [HTTP counts](export/http.csv) ·
[Offline verification](METHODS.md)

The [earlier release reproducer](../v06/check_release.py) exits **0** on
`23155a0`. Both origins passed all 288 rows each. The native files differ
when the keys are swapped. The original reflected rectangles pass too.
Two independent extensions still fail, each sufficient to withhold sign-off.

1. **Numerical support.** In [the stepped ring](STEP.md), a valid
   five-ULP sliver in column 3 disappears when a distant horizontal segment
   moves over entirely invalid pixels. The masked maximum goes from 8192
   to null, the other maximum from 8192 to 7, and the rank median from
   8192 to 7. Exact rational clipping of the TIFF fixture confirms equal
   valid area in all 144 flat, near and far triples. Both signs of y fail
   at 5–8 ULPs. Transposed cases pass. The 528 wrong rows out of 9,504
   are repeated manifestations across the 22 projections.
2. **Cross-binding identity.** [Six exact integer keys](IDENTITY.md)
   survive the SKZP v2 payload and both Python readers. The Node reader
   binds the six outputs to only four unique keys. The first repeated key
   combines two different features with sums 16 and 18. Records and columns
   agree on the wrong values. Decimal-string inputs work. A damaged-file
   check or a successful sum alone cannot detect this.

The frozen candidate's [numerical contract](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/docs/NUMERICS.md#L23-L27)
bounds rounding by four ULPs for each edge through the pixel. Its
[API table](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/docs/api.md#L17)
promises ordered feature identity in the shared v2 format. The numerical
failure changes the statistic for a valid observation. The identity
failure makes two rows indistinguishable by key even with correct values.

## Required retest

Keep the original numerical examples. Require [check_step.py](check_step.py)
to exit 0 and require all 9,504 projections to agree with the exact reference.
Snap through four ULPs on the specified grid and preserve the positive sliver
from five. The answer must be invariant under moving an edge that touches
only NoData, for both signs, orientations, storage modes and plan tile sizes.

Use [check_keys.py](check_keys.py) on the original Python-written v2 files.
Require lossless integer keys and feature order in records and columns,
or explicit rejection before returning any unrepresentable key. Check both
signed and unsigned examples, keep string IDs lossless and rerun the damage,
resource and session-recovery controls.

## Earlier examples and expanded controls

The counts below refer to different fixtures, projections or repeated passes.
They should be read separately.

| Control | Observed on the frozen candidate |
|---|---|
| [CLI examples and sweeps](public/probes) | Both CLI examples passed twice. No support loss beyond the four-ULP bound on the original sweeps. Checked 392 rank vectors and 2,352 table rows per pass. |
| [Standalone Python check](public/next-smoke) | At 4,000,002 and 4,194,294 both numerical and key errors were zero. Files with exchanged IDs differed. |
| [Boundary and ties](public/next-gate) | All 26,100 contact rows and 14,112 expanded rank and class rows passed across fresh queries, RAM and reloaded plans. The critical 0, 4, 5, 22 and 23 ULP controls pass on both CPUs and both axes of the translated grid. |
| [Padding](public/next-depth) and [opposite endpoint](public/next-extent) | North and west each passed 2,100 rows. East and south each passed 1,800. Both previously failing [rectangle fixtures](../v06/PADDING.md) are fixed. |
| [Affine](public/affine) and [partitions](public/partitions) | All 168 affine trials and 18,144 rows agreed. Per pass all 2,880 merges agreed, including the 512 × 512 multi-chunk diamond. All 120 incomplete and 120 duplicate controls behaved as required. |
| [Geometry and weights](public/challenge) | Each pass had 102 geometry and 102 weight cases. All 408 rows in each group agreed across TIFF and SKV at both CPU budgets. |
| [Changing data](public/next-gate) and [tile sizes](public/next-depth) | All 1,352 rows across 169 calls and another 3,240 multi-chunk rows passed. These checks require the native disk IDs too. Changed grids and incompatible choices were refused. Cancellation released retained state and the retry succeeded. |
| [Projected and geographic](public/next-depth) | The 24 projection rows matched. Mismatched CRS without opt-in was refused. The 48 geographic-area rows agreed with independent quadrature on two differently masked layers. |
| [Orthogonal blocks](public/round-orthogonal) | The independent integer-area oracle and GEOS agreed across 368 zones. All 360 queries and 132,480 rows passed. Plans covered 63, 30, 6 and 1 tiles, producing identical saved bytes across builds at 1 and 4 threads for each shape. Both fresh and planned paths rejected all four ambiguous inputs. |
| [Native v2 and limits](public/round-identity) | Python preserved the six fixtures, ordered attributes and on-disk round trips. ID swaps changed the checksum. Admission matched the 3,132-byte boundary. All 40 Python/native and 14 Node limits passed. Damaged files, unsupported version and oversize inputs were refused. |

## Samples, layouts and transport

* [TIFF](public/challenge) passed 32 images, 320 typed windows,
  34,987,546 sample positions and 6,336 table rows per pass. The
  [partial LZW strip](public/prefixes), mask and packed-sample controls
  matched in 216 windows and 72 tables per pass, including 100,382 window
  samples. The separate array check regenerated the expected typed buffers.
* [Automatic SKV](public/next-gate) verified 52 files including eight
  RC controls. All 1,792 query rows passed. The selector applies byte delta
  to compressed samples at least two bytes wide and none to byte samples or
  uncompressed data. This chooses a predictor on the fixed layout.
  [Additional integer widths](public/next-extent) passed on 36 files with
  2,000,200 positions and 80 rows.
* [Metadata](public/next-metadata) verified 65 files, 630 descriptors, 224
  reverse-order windows, 22,855,602 scalar and mask positions and 140 rows.
  The 145 budget challenges were refused. These are admission and correctness
  checks. They do not establish a bound on total process memory.
* [HTTP](public/probes) matched the answers and byte unions for all 25 paired
  policy checks. Carve issued fewer GETs than on d4207ab in seven profiles.
  Carve and the table path still differed in GET count on ten. Explicit
  gap profiles showed zero payload overlap. Nine other profiles still read
  duplicate bytes. Both capped and uncapped band-planar tests used eight
  cold GETs and zero repeat GETs, or ten and two requests including HEAD.
  All 48 shard operations passed. These are loopback transport diagnostics.
