# Empty rows change positive support at d4207ab

This supplemental diagnostic followed review of the
[frozen coordinate transform](https://github.com/FlorentCf/skarve/blob/d4207abdd091f4b67aad7f8b9edd692af6289c0a/src/shape.rs#L667-L698).
The original test at 4,000,006 passes. Padding the same data across a power of
two can still erase support beyond the [four-ULP limit](https://github.com/FlorentCf/skarve/blob/d4207abdd091f4b67aad7f8b9edd692af6289c0a/docs/NUMERICS.md#L23-L27).

[Run](https://github.com/FlorentCf/skarve/actions/runs/52416111435) ·
[readback](https://github.com/FlorentCf/skarve/actions/runs/52417699767) ·
[fixture](depth.py) · [raw answers](public/next-depth/probes.json) · [offline scoring](depth_review.py)

## Reproduction

Use EPSG:3857, unit cells, Int16 with NoData −9999. Set the lower left to
(4000000, 4194292) and the width to 16. Test heights 8 and 16. Count rows
from the **bottom**, starting at zero. Put 8192 in column 5, row 6. Keep
the other cells of that column invalid. Query the box from (4000005, 4194296)
to (4000005.5, 4194298 + k × 2⁻³¹). The GPKG coordinates survive a binary64
round trip. Only the eight extra NoData rows and the GeoTIFF top coordinate
differ. The file with 16 rows covers exactly the same world pixels in the box.

| k | 8 rows, count | 16 rows, count | 8 rows, max | 16 rows, max |
|---|---:|---:|---:|---:|
| 4 | 0 | 0 | null | null |
| 5–8 | k × 2⁻³² | 0 | 8192 | null |
| 9–24 | k × 2⁻³² | k × 2⁻³² | 8192 | 8192 |

At k = 5 the missing sum is 0.0000095367431640625. Mean, minimum and median
are also null. A parallel column with 7, 8192, 8192 at rows 4, 5 and 6
returns a median of 7 instead of 8192. With 7, 7, 8192 the maximum becomes 7.
The reflected test at negative x loses the same four steps after adding
eight NoData columns on the west side. The pixel grid within the intersection,
the stored samples and the query coordinates remain unchanged in both tests.

For each orientation, all 12 table paths reproduce the change. These span
1 and 4 CPUs, TIFF and automatic SKV, fresh queries and independently prepared
RAM and reloaded plans. Two single-zone carve paths per orientation reproduce
the sum and maximum failures. Of 4,200 rows scored, 336 fail, all on padded
grids at k = 5 through 8. Positional disk results are checked independently
of the separate ID issue.

The grid origin changes from 4194300 to 4194308. Its spacing doubles across
2²² while the polygon endpoint stays below that boundary. The blur uses the
maximum magnitude of both extent endpoints and the grid origin. Four ULPs
at the larger origin equal eight at the actual endpoint. A regression test
should require invariance under this padding and should also exercise far
endpoints, both signs and axis directions. The original k = 4, 5, 22 and 23
cases must continue to pass.

Run `python -BS v06/depth_review.py` from the competitive directory to
rebuild the scores. The same run passed 3,240 multi-chunk rows, 24 projection
rows and 48 WGS84 area-weighted rows, including changing masks and values.
