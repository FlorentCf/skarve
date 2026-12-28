# Numerical and transport checks · `3071aa4`

[Tested commit](https://github.com/FlorentCf/skarve/commit/3071aa403975049a5a64cbc714c989d969875615) · [Diagnostics](https://github.com/FlorentCf/skarve/actions/runs/52344731751) · [TIFF and vector controls](https://github.com/FlorentCf/skarve/actions/runs/52344744994) · [Affine controls](https://github.com/FlorentCf/skarve/actions/runs/52344758672) · [Full accounting](../data/recheck/export/verification.json)

Counts refer to designed inputs. They do not measure exposure in user data. Differences from strictly positive overlap and reversals during expansion answer separate questions. A monotone edge tolerance could remove reversals while still missing positive intersections. A change to the number or placement of requests need not be an error.

[Initial results](VALIDATION.md) use the same test definitions. The first two numeric columns below retain both passes of that build. The detailed sections below this table cover the new build.

| Observation | Initial 1 | Initial 2 | 3071aa4 · 1 | 3071aa4 · 2 |
| --- | --- | --- | --- | --- |
| Failed checks in the standalone CLI reproducer | 34 | 34 | 0 | 0 |
| Sweep transitions that lose the higher maximum | 4 | 4 | 0 | 0 |
| Sweep maxima different from strict positive area | 100 | 100 | 176 | 176 |
| Sweep transitions with decreasing sum | 4 | 4 | 0 | 0 |
| Sweep transitions with decreasing coverage | 4 | 4 | 0 | 0 |
| Losses of max support in the six-field bundle | 2 | 2 | 0 | 0 |
| Losses of mean support in the six-field bundle | 2 | 2 | 0 | 0 |
| Losses of median support in the six-field bundle | 2 | 2 | 0 | 0 |
| TIF carve · incorrect rank vectors in 49 diamonds | 23 | 23 | 0 | 0 |
| TIF carve · incorrect majorities in 49 diamonds | 21 | 21 | 0 | 0 |
| TIF table · incorrect medians in 49 diamonds | 6 | 6 | 0 | 0 |
| TIF table · incorrect majorities in 49 diamonds | 8 | 8 | 0 | 0 |
| TIF table · incorrect minorities in 49 diamonds | 6 | 6 | 0 | 0 |
| SKV carve · incorrect rank vectors in 49 diamonds | 23 | 23 | 0 | 0 |
| SKV carve · incorrect majorities in 49 diamonds | 21 | 21 | 0 | 0 |
| SKV table · incorrect medians in 49 diamonds | 6 | 6 | 0 | 0 |
| SKV table · incorrect majorities in 49 diamonds | 8 | 8 | 0 | 0 |
| SKV table · incorrect minorities in 49 diamonds | 6 | 6 | 0 | 0 |
| Explicit HTTP pairs with different GET counts, out of 25 | 15 | 15 | 13 | 13 |
| Explicit HTTP pairs with different byte unions, out of 25 | 1 | 1 | 0 | 0 |
| HTTP gap profiles reading a byte more than once, out of 20 | 2 | 2 | 0 | 0 |
| Sharded operation answers verified | 48 | 48 | 48 | 48 |

The two diagnostic records were identical. Sections with changed counts or traces included in the replay summary · none. The detailed tables use the first pass unless a change requires both. [Raw inputs and answers](../data/recheck/public/probes/probes.json) · [Reader](../probe_review.py).

## Diagnostic pass 1

### Widening rectangles

A one-metre grid, two origins, two directions and steps 0–40 of 2⁻³¹ metres. The maximum is 7 at contact and 8,192 after any positive expansion under the mathematical rule. A reversal requires a decrease from one step to the next. [Sweep driver](../edge_sweep.py) · [CLI checks](../check_candidate.py).

| Origin | Path | Axis | Wrong maxima | Lost maximum | Sum falls | Count falls |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | direct | east | 0 | 0 | 0 | 0 |
| 0 | direct | north | 0 | 0 | 0 | 0 |
| 0 | direct-carve | east | 0 | 0 | 0 | 0 |
| 0 | direct-carve | north | 0 | 0 | 0 | 0 |
| 0 | skv | east | 0 | 0 | 0 | 0 |
| 0 | skv | north | 0 | 0 | 0 | 0 |
| 0 | skv-carve | east | 0 | 0 | 0 | 0 |
| 0 | skv-carve | north | 0 | 0 | 0 | 0 |
| 4000000 | direct | east | 22 | 0 | 0 | 0 |
| 4000000 | direct | north | 22 | 0 | 0 | 0 |
| 4000000 | direct-carve | east | 22 | 0 | 0 | 0 |
| 4000000 | direct-carve | north | 22 | 0 | 0 | 0 |
| 4000000 | skv | east | 22 | 0 | 0 | 0 |
| 4000000 | skv | north | 22 | 0 | 0 | 0 |
| 4000000 | skv-carve | east | 22 | 0 | 0 | 0 |
| 4000000 | skv-carve | north | 22 | 0 | 0 | 0 |

The [half-height controls](../contact_probe.py) measure the first step with maximum 8,192, a defined mean or a lower median of 8,192. The exact first step is 1. A dash means no detected contact. Count incorrect outputs over all sampled steps. Both metre cases end at 40 and both 10 m UTM cases end at 300. This table uses the six-field request. All field combinations are in the full accounting.

| Grid | Path | Test | Steps incl. zero | First | Reversals | Wrong field |
| --- | --- | --- | --- | --- | --- | --- |
| zero | tif-6 | max | 41 | 1 | 0 | 0 |
| zero | tif-6 | mean | 41 | 1 | 0 | 0 |
| zero | tif-6 | median | 41 | 1 | 0 | 0 |
| zero | skv-6 | max | 41 | 1 | 0 | 0 |
| zero | skv-6 | mean | 41 | 1 | 0 | 0 |
| zero | skv-6 | median | 41 | 1 | 0 | 0 |
| shift | tif-6 | max | 41 | 23 | 0 | 22 |
| shift | tif-6 | mean | 41 | 23 | 0 | 22 |
| shift | tif-6 | median | 41 | 23 | 0 | 22 |
| shift | skv-6 | max | 41 | 23 | 0 | 22 |
| shift | skv-6 | mean | 41 | 23 | 0 | 22 |
| shift | skv-6 | median | 41 | 23 | 0 | 22 |
| equator | tif-6 | max | 301 | 23 | 0 | 22 |
| equator | tif-6 | mean | 301 | 23 | 0 | 22 |
| equator | tif-6 | median | 301 | 23 | 0 | 22 |
| equator | skv-6 | max | 301 | 23 | 0 | 22 |
| equator | skv-6 | mean | 301 | 23 | 0 | 22 |
| equator | skv-6 | median | 301 | 23 | 0 | 22 |
| north | tif-6 | max | 301 | 23 | 0 | 22 |
| north | tif-6 | mean | 301 | 23 | 0 | 22 |
| north | tif-6 | median | 301 | 23 | 0 | 22 |
| north | skv-6 | max | 301 | 23 | 0 | 22 |
| north | skv-6 | mean | 301 | 23 | 0 | 22 |
| north | skv-6 | median | 301 | 23 | 0 | 22 |

### Discrete decisions

Wrong answers per 49 geometries in the bundled table request. Each type also ran in SKV with and without a constant weight. Short and tall change the upper point by 1/4096 of a pixel. Changing a ring’s starting vertex or direction preserves its areas. [Rank inputs](../rank_symmetry.py) · [Separate and combined requests](../rank_table.py).

| Table | Shape | p25 | p50 | p75 | p95 | median | majority | minority |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tif_combined | box | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_combined | diamond | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_combined | reverse | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_combined | rotate | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_combined | short | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_combined | tall | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_weighted_combined | box | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_weighted_combined | diamond | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_weighted_combined | reverse | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_weighted_combined | rotate | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_weighted_combined | short | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tif_weighted_combined | tall | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_combined | box | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_combined | diamond | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_combined | reverse | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_combined | rotate | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_combined | short | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_combined | tall | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_weighted_combined | box | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_weighted_combined | diamond | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_weighted_combined | reverse | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_weighted_combined | rotate | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_weighted_combined | short | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| skv_weighted_combined | tall | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### HTTP transactions

Paired values list carve first and zonal_stats second at identical explicit settings. The same union means the two readers requested the same set of distinct byte positions. The same ranges also requires the same intervals and conditional GET flags, ignoring order. Extra bytes count every transmission beyond the first. At least twice counts distinct positions. Read-ahead can overlap metadata even when groups do not overlap. [Settings](../open_policy.py) · [Full trace](../data/recheck/public/probes/probes.json).

| Case | Profile | GETs | Body B | Extra B | At least twice B | At least thrice B | Same union | Same ranges |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| three | source | 2 / 2 | 2,765,782 / 2,765,782 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| three | table | 2 / 2 | 2,830,294 / 2,830,294 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| three | tuned | 2 / 2 | 2,797,526 / 2,797,526 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| three | gap32 | 2 / 2 | 2,830,294 / 2,830,294 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| three | gap256 | 2 / 2 | 2,830,294 / 2,830,294 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| thirty | source | 4 / 4 | 8,843,535 / 8,843,535 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| thirty | table | 3 / 3 | 8,908,047 / 8,908,047 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| thirty | tuned | 3 / 3 | 8,875,279 / 8,875,279 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| thirty | gap32 | 3 / 3 | 8,908,047 / 8,908,047 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| thirty | gap256 | 3 / 3 | 8,908,047 / 8,908,047 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| landsat | source | 19 / 13 | 8,721,509 / 8,721,509 | 774 / 774 | 774 / 774 | 0 / 0 | Yes | No |
| landsat | table | 10 / 5 | 8,773,476 / 8,773,476 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| landsat | tuned | 10 / 5 | 8,740,708 / 8,740,708 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| landsat | gap32 | 10 / 5 | 8,773,476 / 8,773,476 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| landsat | gap256 | 10 / 5 | 8,773,476 / 8,773,476 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| fragments | source | 154 / 153 | 3,727,653 / 3,727,653 | 774 / 774 | 774 / 774 | 0 / 0 | Yes | No |
| fragments | table | 145 / 145 | 3,753,099 / 3,753,099 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| fragments | tuned | 146 / 146 | 3,753,099 / 3,753,099 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | Yes |
| fragments | gap32 | 54 / 42 | 6,438,450 / 6,438,450 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| fragments | gap256 | 21 / 5 | 8,166,255 / 8,166,255 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| stack | source | 141 / 128 | 60,935,771 / 60,935,771 | 742 / 742 | 742 / 742 | 0 / 0 | Yes | No |
| stack | table | 124 / 121 | 60,959,111 / 60,959,111 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| stack | tuned | 125 / 122 | 60,959,111 / 60,959,111 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| stack | gap32 | 124 / 121 | 60,959,111 / 60,959,111 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |
| stack | gap256 | 124 / 121 | 60,959,111 / 60,959,111 | 0 / 0 | 0 / 0 | 0 / 0 | Yes | No |

### Sharded Zarr

Request counts include HEAD and GET. Each pair is the first call and the repeat on the same open source. The capped trial permits at most 14 requests. [Access](../shard_access.py) · [Additional operations](../shard_operations.py).

| Reader | Cap | Answers | Requests | GETs | Body B |
| --- | --- | --- | --- | --- | --- |
| carve | — | 2 | 10 / 2 | 8 / 0 | 1,801,839 / 0 |
| carve | 14 | 2 | 10 / 2 | 8 / 0 | 1,801,839 / 0 |
| zonal_stats | — | 2 | 10 / 2 | 8 / 0 | 1,801,839 / 0 |
| zonal_stats | 14 | 2 | 10 / 2 | 8 / 0 | 1,801,839 / 0 |
| zarr-python | — | 2 | 4 / 4 | 4 / 4 | 1,801,839 / 1,801,839 |

## Additional regression controls

Each codec pass plans 32 TIFFs and 320 windows, including partial strips and masked samples. The mixed GeoPackage contains 416 records. Each of three vector trials also tries a separate invalid file. The two near-threshold controls have 102 cases each, on two formats and two CPU budgets. Missing results are shown as dashes. Check exceptions before interpreting a zero. [Raw ledger](../data/recheck/public/challenge/probes.json) · [Verification](../challenge_review.py).

| Pass | Exceptions | Images | Windows | Window differences | Table differences | In order | Vector differences | Invalid rejected | Geometry errors | Weight errors |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0 | 32 | 320 | 0 | 0 | 3 | 0 | 3 | 0 | 0 |
| 2 | 0 | 32 | 320 | 0 | 0 | 3 | 0 | 3 | 0 | 0 |

### Affine geometry and masks

Of 168 planned tables, 168 returned rows, 168 passed and 0 failed to return a table. Among 18,144 returned rows, 0 had a mismatch. That covers 0 distinct combinations of footprint and value pattern, or 0 when distinguishing grids. Differences between equivalent ring representations affected 0 discrete fields. Repeated table changes · 0. [All settings](../data/recheck/export/affine_checks.csv) · [Rational reference](../affine_oracle.py).

## Splitting a polygon across four windows

All four windows come from the same raster. The [run](https://github.com/FlorentCf/skarve/actions/runs/52344770596) reads a stripped and a tiled LZW TIFF and two SKVs with 64- or 256-pixel chunks. Every case has a whole request, a ranks-only request and two different splits. All 24 permutations of each set of four parts use the same [geometry and class values](../partition_probe.py). [Raw outputs](../data/recheck/public/partitions/probes.json) · [Independent replay](../partition_review.py).

The partials are combined once per order. A whole call and a merge can agree on a wrong answer. Wrong compares against exact areas using strict ranks and classes and the registered numerical bound for additive fields. Different compares a complete vector of returned fields with the whole request, including final digits. A changed order means more than one such vector across the permutations. Missing answers have no score. The two negative controls omit and duplicate the southeastern window. Each part covers a positive area.

Each pass plans 60 whole and 60 rank-only calls, 120 splits and 2,880 full merges. The last two columns count correct handling of 120 tests each.

| Build | Pass | Whole | Wrong | Rank only | Wrong | Merges | Wrong | Compared | Different | Changed orders | Missing completion | Omission flagged | Duplicate rejected |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 63efb72 | 1 | 60 | 24 | 60 | 8 | 2880 | 1152 | 2880 | 0 | 0 | 0 | 120 | 120 |
| 63efb72 | 2 | 60 | 24 | 60 | 8 | 2880 | 1152 | 2880 | 0 | 0 | 0 | 120 | 120 |
| 3071aa4 | 1 | 60 | 0 | 60 | 0 | 2880 | 0 | 2880 | 0 | 0 | 0 | 120 | 120 |
| 3071aa4 | 2 | 60 | 0 | 60 | 0 | 2880 | 0 | 2880 | 0 | 0 | 0 | 120 | 120 |

### Partition detail · pass 1

The two passes produced identical records.

Each case row combines four formats and 192 planned full merges. Each format row combines all 15 cases. Bundle changes count differences on common rank fields between the two whole requests. The full accounting includes returned and compared counts per row.

| Group | Wrong whole | Wrong ranks | Bundle changes | Merges | Wrong merges | Different from whole | Changed orders |
| --- | --- | --- | --- | --- | --- | --- | --- |
| rectangle_2_5 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| tenths_2_5 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| diamond_2_5 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| short_2_5 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| tall_2_5 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| rectangle_67_149 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| tenths_67_149 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| diamond_67_149 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| short_67_149 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| tall_67_149 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| rectangle_225_215 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| tenths_225_215 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| diamond_225_215 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| short_225_215 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| tall_225_215 | 0 | 0 | 0 | 192 | 0 | 0 | 0 |
| strips | 0 | 0 | 0 | 720 | 0 | 0 | 0 |
| tiles | 0 | 0 | 0 | 720 | 0 | 0 | 0 |
| skv64 | 0 | 0 | 0 | 720 | 0 | 0 | 0 |
| skv256 | 0 | 0 | 0 | 720 | 0 | 0 | 0 |

## Small windows in large LZW blocks

The [additional run](https://github.com/FlorentCf/skarve/actions/runs/52344784631) starts with a shallow request. Each of the [nine images](../strip_windows.py) has a separate pass through 24 windows on one handle and eight fresh table calls of 129 zones each. Test shallow then mixed batches. Each uses one thread, then four threads with three zone orders. Each rectangle is small. Some groups need the last row of the first block. The test makes no claim about which optimizations ran.

For each window compare typed little-endian samples and mask bytes with [a coordinate-based calculation](../strip_review.py). For each zone and band compare the sum, count, minimum and maximum. Dyadic values make these small sums exactly representable. Empty zones allow null or zero sums with no extrema. Failures before a result count separately. A difference across orders counts a returned table whose reordered digest differs from the first available for that batch. [Raw outputs](../data/recheck/public/prefixes/probes.json).

All nine compressed input files match the original byte for byte.

| Build | Pass | Windows | Samples | Wrong windows | Failed raw handles | Window errors | Tables | Failed tables | Zone rows | Zone and band pairs | Wrong pairs | Order differences |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 63efb72 | 1 | 216 | 100382 | 0 | 0 | 0 | 72 | 0 | 9288 | 15480 | 0 | 0 |
| 63efb72 | 2 | 216 | 100382 | 0 | 0 | 0 | 72 | 0 | 9288 | 15480 | 0 | 0 |
| 3071aa4 | 1 | 216 | 100382 | 0 | 0 | 0 | 72 | 0 | 9288 | 15480 | 0 | 0 |
| 3071aa4 | 2 | 216 | 100382 | 0 | 0 | 0 | 72 | 0 | 9288 | 15480 | 0 | 0 |

Both passes returned identical observations on this build.

### Small window detail · pass 1

| Image | Windows | Samples | Wrong windows | Failed raw handles | Window errors | Tables | Failed tables | Zone rows | Zone and band pairs | Wrong pairs | Order differences |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| binary | 24 | 33332 | 0 | 0 | 0 | 8 | 0 | 1032 | 1032 | 0 | 0 |
| seven | 24 | 9530 | 0 | 0 | 0 | 8 | 0 | 1032 | 3096 | 0 | 0 |
| twelve | 24 | 6794 | 0 | 0 | 0 | 8 | 0 | 1032 | 3096 | 0 | 0 |
| fifteen | 24 | 16948 | 0 | 0 | 0 | 8 | 0 | 1032 | 1032 | 0 | 0 |
| run | 24 | 8744 | 0 | 0 | 0 | 8 | 0 | 1032 | 1032 | 0 | 0 |
| population | 24 | 8744 | 0 | 0 | 0 | 8 | 0 | 1032 | 1032 | 0 | 0 |
| bands | 24 | 6794 | 0 | 0 | 0 | 8 | 0 | 1032 | 3096 | 0 | 0 |
| double | 24 | 4652 | 0 | 0 | 0 | 8 | 0 | 1032 | 1032 | 0 | 0 |
| tiled | 24 | 4844 | 0 | 0 | 0 | 8 | 0 | 1032 | 1032 | 0 | 0 |
