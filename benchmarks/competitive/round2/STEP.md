# A distant horizontal step erases valid support

**HOLD 23155a0.** The original [padding and extent examples](../v06/PADDING.md)
passed all 7,800 rows. A six-corner orthogonal polygon still loses a valid
pixel when only a distant edge in the same row moves into NoData. Both
horizontal orientations fail. Transposing the raster and polygon restores
the correct answer.

[Small standalone test](check_step.py) · [Full fixture](step.py) ·
[Public run](https://github.com/FlorentCf/skarve/actions/runs/52497423087) ·
[Readback](https://github.com/FlorentCf/skarve/actions/runs/52498695945) ·
[Stored answers](public/round-step/probes.json) · [Independent score](geometry_review.py)

## Reproduce

With the candidate Python binding and matching library, run from the
evaluation checkout. No geospatial dependencies are required.

```bash
python -B benchmarks/competitive/round2/check_step.py
```

The driver ran this test in a separate interpreter with site packages
disabled. It exited **1**. Six cases failed at five ULPs. The enclosing
Actions job saved the actual rows and exit code.

Use EPSG:3857, unit cells and a 16 × 16 Int16 TIFF. Count from the bottom
left starting at zero. Put the lower left at (4194297.75, 4194297.75).
The boundary below row 6 is y = 4194303.75, exactly a quarter below 2²².
Call its spacing *u* = 2⁻³¹. In the masked control the **only valid pixel**
is column 3, row 6, with value 8192. Every other cell has NoData −9999.

Coordinates below are offsets from the lower left. Close the ring
`(1,4) (12,4) (12,h) (8,h) (8,6+k·u) (1,6+k·u)`.
Set *h* first to 6.125 and then to 6.75. This moves the plateau from
below to above 2²². Only columns 8–11 change. Column 3 is untouched and
has a single horizontal edge through the pixel. The valid area at *k* = 5
is exactly 5 × 2⁻³¹. The [four-ULP contract](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/docs/NUMERICS.md#L23-L27)
therefore requires positive support.

| Same valid column at k = 5 | Flat top | Near step | Far step | Required |
|---|---:|---:|---:|---:|
| Masked count | 5 × 2⁻³¹ | 5 × 2⁻³¹ | 0 | 5 × 2⁻³¹ |
| Masked sum | 0.000019073486328125 | 0.000019073486328125 | 0 | 0.000019073486328125 |
| Masked maximum | 8192 | 8192 | null | 8192 |
| Maximum with two lower cells of 7 | 8192 | 8192 | 7 | 8192 |
| Median with lower cells of 7 and 8192 | 8192 | 8192 | 7 | 8192 |

The rank control has mass 1 on 7 and mass 1 + 5 × 2⁻³¹ on 8192. No
floating-point tolerance can make 7 the correct inverse-CDF median.

## Scope and next test

The independent matrix found **528 wrong rows of 9,504**. Every error
was on the far step at *k* = 5, 6, 7 or 8, with 132 per step. Results
were wrong for increasing and reflected y. All east and west rotations
passed. Each of 22 paths had 24 wrong rows. The paths span Direct TIFF,
automatic SKV, RAM and reloaded plans, 4 × 4 and 16 × 16 plan tiles,
one and four threads, and single-zone carve on each file. The carve
projection checks sum and maximum. The plan and fresh tables also check
count, minimum and median. These rows repeat one mechanism.

A likely cause is the [shared horizontal minimum and maximum](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/src/coverage.rs#L1318-L1334)
and the [per-column test](https://github.com/FlorentCf/skarve/blob/23155a0104652c80d4603c5bdca6d126e077a106/src/coverage.rs#L1165-L1175).
A distant segment supplies an eight-ULP bound at the measured column.
Track uncertainty only from edges through each pixel. Check both the
bucketed and ordinary scans and the analogous general-edge path. Require
that every 5–8 ULP case survives, with 0–4 still snapped, across signs,
axis swaps, tile sizes and reader paths. Retain the prior rectangle gates.

## Independent area check

[Exact clipping](support_oracle.py) reads the georeference and the signed
samples from each fixture TIFF. For all 432 geometries it clips the actual
world-coordinate ring against each valid cell with rational arithmetic and
uses the shoelace formula. In all 144 matched triples the flat edge, near
step and far step give **identical valid area by value** before any
rounding rule is applied. Applying the four-ULP convention to the
full-width sliver then reproduces all analytic expectations including the
lower median. Run `python -BS benchmarks/competitive/round2/support_oracle.py`
from the evaluation checkout.

## Separate multi-block control

The [orthogonal matrix](orthogonal.py) returned 132,480 correct feature
rows in 360 queries. It used 368 zones on a 517 × 389 grid and a second
layer with changed data and missing cells. The [integer reference](ortho_cases.py)
partitions each ring into disjoint intervals on an eighth-cell lattice.
GEOS independently confirmed every clipped area. The checks cover reversals,
clipping, coincident boundaries, holes, repeated vertices, multipart gaps,
staircases, thin rows and columns, and 343 additional district shapes.
Tiled and stripped LZW TIFF, SKV at 64 and 256, and arrays agree with new
and persisted plans. The four plan sizes produced 63, 30, 6 and 1 tiles.
The single-tile request was clamped to the grid. File hashes agreed
between one- and four-thread construction for each tile size. Fresh and
planned calls both refused all four ambiguous inputs.

[Run](https://github.com/FlorentCf/skarve/actions/runs/52497840649) ·
[Readback](https://github.com/FlorentCf/skarve/actions/runs/52498706111) ·
[Returned rows](public/round-orthogonal/probes.json)
