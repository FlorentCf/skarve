# Correctness verdict on d4207ab

**HOLD.** The original [positive-support example](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8158430691)
passes. Two release conditions remain unmet. A larger polygon can still lose
a previously valid maximum and a saved named plan cannot prove the identity
of its rows. Both can change a user's answer. The independent assessments
of [3071aa4](../RECHECK.md) and [63efb72](../AUDIT.md) stand.

[Handed-off SHA](handoff.json) · [independent gate](gate.py) ·
[stored answers](public/next-gate) · [scoring](gate_review.py) ·
[locked checks](legacy_checks.py) · [verification steps](METHODS.md)

## Reproduce both failures in one process

The [small test](check_release.py) writes two 804-byte TIFFs with the
[original fixture writer](../check_candidate.py). It uses the Skarve
binding and the Python standard library. With the candidate binding and
its native library installed, run this from the evaluation checkout root.

```bash
python -B benchmarks/competitive/v06/check_release.py
```

For a source build on Linux, set `PYTHONPATH` to the candidate’s
`bindings/python` and `SKARVE_LIBRARY` to its compiled
`target/release/libraster_engine.so`. Use `python -BS` to exclude site
packages. The [public run](https://github.com/FlorentCf/skarve/actions/runs/52428452429)
used this mode. The enclosing job saved the process exit code and results.
The test itself returned **1** on d4207ab. The [readback](https://github.com/FlorentCf/skarve/actions/runs/52429733257)
preserves [all returned rows](public/next-smoke/probes.json). Run
`python -BS benchmarks/competitive/v06/smoke_review.py` to check the stored
rows offline.

| Left pixel boundary | Numerically wrong rows | Missing IDs after reload | Identical file after an ID swap |
|---:|---:|---:|---|
| 4,000,006 | 0 / 288 | 108 / 108 | yes |
| 4,194,298 | 64 / 288 | 108 / 108 | yes |

These are repeated checks of the same issues discussed below. The second
test puts the far edge of the wide box beyond 2²². For each of the mask
and rank rows, the four offsets from 5 through 8 fail in all eight tables,
including two ID-swap tables that request only the sum. A passing run on a
new object should return zero, preserve keys and distinguish the two files.
Retain the full padding, sign, projection and tie checks as separate gates.

## Positive support and exact ties

The translated unit-grid test uses a coordinate of 4,000,006 and a width
increment of 2⁻³¹. Both axes were checked at 1 and 4 CPUs on TIFF and SKV
through fresh queries, in-memory plans and loaded plans. The 24 paths
agree on every entry below. The rank control has samples 7, 8192, 8192.
Only the high-valued sliver is valid in the masked control.

| ULPs | Masked support | Masked sum | Masked mean, min, max and median | Rank median |
|---:|---:|---:|---:|---:|
| 0 | 0 | 0 | null | 7 |
| 4 | 0 | 0 | null | 7 |
| 5 | 5 × 2⁻³² | 5 × 2⁻¹⁹ | 8192 | 8192 |
| 22 | 22 × 2⁻³² | 22 × 2⁻¹⁹ | 8192 | 8192 |
| 23 | 23 × 2⁻³² | 23 × 2⁻¹⁹ | 8192 | 8192 |

The expanded contact set passed 26,100 rows. The 32 differences from a
strictly positive mathematical maximum in each legacy sweep are inside the
permitted rounding region. The [small independent CLI fixture](../check_candidate.py)
reported zero failures on both passes. The diamond, weighted-rank, category
and tie controls passed all 14,112 expanded rows. The old checks agreed on
392 rank vectors and 2,352 table rows per pass. The independent split tests
passed all 2,880 merges per pass, including the 512 × 512 case. Another
3,240 rows varied plan tile size and input representation. No rank or
class disagreement was observed there.

**Blocker A.** The [two reproducible counterexamples](PADDING.md) isolate
the grid origin and the opposite polygon endpoint. Crossing 2²² doubles the
coordinate spacing used for snapping even though the relevant corner does
not move. At 5–8 local ULPs, valid support vanishes, the masked maximum
changes from 8192 to null and a lower median falls from 8192 to 7. Adding
empty rows or columns broke 336 of 4,200 rows. Extending a box solely across
invalid cells on one fixed raster broke 288 of 3,600. Every tested table
path reproduced each failure. Require unchanged answers under both
transformations, including reflected coordinates, and keep the original
0/4/5/22/23 expectations.

## Reusable plans and feature identity

The [eight-feature test](gate.py#L211-L269) includes a hole, multipart and
overlapping polygons, a clipped feature, a subpixel area, contact and an empty
geometry. It requests `include=["zone_id"]`. The two relevant rows are as follows.

| Input | RAM plan | Native disk round trip |
|---|---|---|
| Original | outer → 523776, hole → 239181 | 523776, 239181 |
| Swap ID values only | hole → 523776, outer → 239181 | 523776, 239181 |

**Blocker B.** The two files were identical, 3,799 bytes each with SHA-256
`af337f5ac56acdee47483db9d3e453ef5abee6c90eceabc646fd95df6e387a29`.
Reversing the geometry order changed the file but still lost all eight IDs.
All three loaded tables failed the schema check. All positional values
matched. A checksum on identical files cannot detect the wrong join.
The [binding](https://github.com/FlorentCf/skarve/blob/d4207ab/bindings/python/skarve/zonal.py#L429-L459)
creates empty columns for a loaded plan. Passing a replacement include
list at application is refused.

This is a mismatch with the independent identity criterion. The candidate's
[Python test](https://github.com/FlorentCf/skarve/blob/d4207abdd091f4b67aad7f8b9edd692af6289c0a/tests/test_zonal_plan.py#L199-L207)
and [Node test](https://github.com/FlorentCf/skarve/blob/d4207abdd091f4b67aad7f8b9edd692af6289c0a/bindings/node/zonal.test.mjs#L777-L785)
explicitly compare loaded plans with a fresh query that omits the included
columns. They can pass on a positional file. The independent measurement
here uses Python. The Node statement is from source inspection.

Preserve ordered feature identity and included columns across serialization,
or require a verified mapping and reject an equal-length swap. The measured
disk adapter separately pays to save and verify that mapping. It does not
demonstrate native persistence of IDs.

The [announced Python signature](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8166491999)
also claims a per-call `max_bytes` parameter. This object rejects it with
`TypeError`. The session budget rejected an oversized file. Seven other
file-damage tests rejected corrupt data without retaining state. Cancellation
restored resident state and the same session then computed a valid result.
Reconcile the per-call API and resource-limit documentation before release.
These tests do not establish that every possible allocation is bounded.

## Plan arithmetic, grid, masks and validity

* All 1,352 rows across 169 calls matched the independent per-pixel reference.
  The tests varied values, raw NoData, scale and offset, invalid and nonfinite
  cells, ordered bands, external weights, area weighting, return to a previous
  layer, thread budget, NumPy, TIFF and SKV. The loaded-plan numeric result is
  conditional on positional identity. There was no numerical disagreement
  against fresh rows in these tests.
* All 16 RAM and disk incompatibility probes rejected changes to the affine
  transform including a single ULP and half a pixel, rotation, reversal, width,
  height, CRS or fixed choices. The two explicitly reprojected polygons
  matched the independent PROJ and GEOS reference on 24 rows. Without
  opt-in the mismatched CRS was rejected. The affine check passed 9,072
  rows per pass, 18,144 across both passes.
* A nonconstant WGS84 example checked 48 rows using independent 24-point
  quadrature of ellipsoidal pixel area and fractional coverage on two
  differently masked layers. Worst scaled error was below 4 × 10⁻¹⁶.
  See [depth.py](depth.py) and [the review](depth_review.py).

## SKV and scalar preservation

The default fixes the tile edge at 256, band layout and group parameter 4.
For compressed stacks with every scalar at least two bytes wide, auto selects
byte delta. Byte, Int8 and uncompressed auto select none. An explicit predictor
overrides this rule. This selects a predictor, with no search over tile sizes
or groups. Speed and crossover still depend on the workload.

| Check | Evidence |
|---|---|
| Four-stack contract | [52 files](public/next-gate) including eight RC files passed verification, typed sample and mask comparison and the requested projections. All 1,792 query rows passed. Invalid predictor and working-budget refusals left no output. |
| Raw metadata and limits | [65 files](public/next-metadata) including ten RC files and a 21-band scaled stack. Across TIFF and SKV, 630 band descriptors, 224 reverse-order windows, 22,855,602 scalar and mask positions and 140 reduction rows passed. All 145 budget challenges rejected. |
| Additional integer widths | [36 SKVs](public/next-extent) plus source TIFFs covered Int8, UInt16, Int32 and UInt32. Independently assembled sample bytes, masks and projected answers matched on 2,000,200 positions and 80 rows. |
| Native TIFF and partial strips | [32 images](public/challenge), 320 typed windows, 34,987,546 samples and 6,336 table rows per pass. [Partial LZW prefixes](public/prefixes), masks and packed samples agreed in 216 windows and 72 table calls per pass. |

The file counts describe overlapping controls. The original metadata loop
looked up unused field names. The [supplemental reader](metadata.py) instead
checks the actual binary64 NoData, scale and offset bit patterns, original
band index, type, mask flags, description and units against Rasterio and
literal expectations. An absent unit is null in both raw readers. The old
receipt lacks tile width and group size, so the [review](metadata_review.py)
checks those two values in the reopened file and requires both fields in
new receipts.

Peak reported predictor workspace was 288,768 bytes in each direction.
The largest reported compiler working bound was 32 MiB. The largest
reserved read window was 27,198,764 bytes. Temporary file space peaked at
2,211,669 bytes. These are fixture-specific counters. They do not measure
the entire process or prove a worst case for arbitrary input sizes.

## HTTP and band-planar access

Both passes matched the answers and byte unions for all 25 paired policy
checks. GET counts differed for 13. No profile with an explicit gap setting
reread a payload byte across the 20 tests. Nine other profiles showed
small duplicate reads. Keep those transport costs visible. On the sharded
source each Skarve path used 8 cold GETs and 0 repeat GETs, including under
the cap. Counting HEAD as well gives 10 and 2 requests. All 48 operation
answers matched. This is verified local
loopback behavior. It makes no claim about public Internet latency.
See [policy](../open_policy.py), [shards](../shard_access.py) and
[raw diagnostics](public/probes).
