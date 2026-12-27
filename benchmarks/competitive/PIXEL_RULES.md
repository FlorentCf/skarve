# When an intersected pixel has a different meaning

A continuous polygon can contain 10% of a pixel without containing its center. An exact planar method gives that pixel weight 0.1. A binary center method gives it zero, a touched-cell method gives it one, and an approximation samples the area. An all-touched mask is useful for detecting *any* possible exposure. Assigning the whole population of each shared cell to every district would overcount. Choose the definition before comparing timings.

[Main report](COMPETITIVE_RESULTS.md) · [Timings and gates](tables/DEFINITIONS.md) · [Definition audit](AUDIT.md) · [Numerical evidence](data/definitions/membership.json) · [Reference generator](discrete_reference.py)

## How much changes on real grids?

The estimates below aggregate **reference** zonal sums, with no speed tests involved. Center has no ties at a pixel center in these two datasets. Touch includes any closed-set intersection. Hybrid switches to planar fractions if there is at most one valid center, modeling the two-pass QGIS behavior on these inputs. Normalized difference is the sum of absolute zonal changes divided by the sum of absolute fractional answers. This avoids hiding local differences through cancellation. Empty means no valid contributing pixels.

| Dataset | Rule | Sum across zones | Normalized difference | Empty zones |
|---|---|---:|---:|---:|
| 2,048 H3 cells, population | Fractional | 312,958.46 | — | 0 |
| | Center | 312,981.75 | 0.160% | 0 |
| | Touch | 346,213.17 | 10.626% | 0 |
| | Hybrid | 312,983.20 | 0.159% | 0 |
| 4,096 rectangles, night lights | Fractional | 585,711.20 | — | 1,666 |
| | Center | 586,174.89 | 1.906% | 1,671 |
| | Touch | 627,073.75 | 7.062% | 1,666 |
| | Hybrid | 586,176.36 | 1.906% | 1,666 |

In the H3 grid, 49,090 assignments under the touch rule require more than one zone label at a pixel. A single integer label per pixel cannot encode those assignments. That representation does work for centers here. The largest population change for one H3 zone is 34.37 people under center inclusion and 4,541.73 under touched inclusion. Neither difference is an error relative to the method's own definition.

## Sampling a fractional overlap

A denser pixel mask can approximate an area without clipping every boundary cell. The [sampling experiment](data/rc/public/methods/measured/sampling) used the original grid, same features, full-resolution values and a four-CPU budget. These exploratory answers stay outside the exact ranking even when they happen to meet the numerical tolerance. The table gives median ms and maximum scaled sum error on each workload. The denominator for the error is the larger of 1 and the absolute reference sum.

| Approximation | 3 km time / error | 30 km time / error | 12 road polygons time / error |
|---|---:|---:|---:|
| 4 × 4 subpixel centers | 18.04 / 1.97 × 10⁻⁴ | 71.29 / 2.42 × 10⁻⁷ | 97.28 / 1.10 × 10⁻³ |
| 10 × 10 subpixel centers | 19.22 / 1.26 × 10⁻⁵ | 189.57 / 1.72 × 10⁻⁷ | 163.18 / 5.15 × 10⁻⁴ |
| regionmask 10 × 10 | 44.05 / 1.26 × 10⁻⁵ | 1,860.91 / 1.72 × 10⁻⁷ | 1,296.24 / 5.17 × 10⁻⁴ |
| rio-tiler, touched 10 × 10 | 19.28 / 2.45 × 10⁻³ | 183.90 / 3.12 × 10⁻⁵ | 167.27 / 3.63 × 10⁻² |
| terra 1.9-67 weights | 45.50 / 3.67 × 10⁻⁵ | 1,585.28 / 1.50 × 10⁻⁷ | 714.46 / 5.15 × 10⁻⁴ |

Four of 15 sampled settings met the 10⁻⁵ diagnostic tolerance, all on the larger circle. No sampled setting did so on the 3 km circle or road batch. The [rio-tiler path](sampling.py) uses a touched-cell rule on its finer resolution, which can add support on convoluted boundaries. Approximation did not even save time against the fastest exact control here. For context the quickest exact medians in the same blocks were 14.80, 32.76 and 54.07 ms. All original and sampled answers are retained with their own method labels in [the definitions tables](tables/DEFINITIONS.md).

## Center-only engines and label maps

[The local center block](data/measured/center) covered 15 settings. All passed the center-specific reference. On four CPUs Terrio gave the lowest median for the 4,096 rectangles (138.5 ms) and SedonaDB for 2,048 H3 cells (156.9 ms). Their counterparts were 220.9 ms for SedonaDB on rectangles and 173.0 for Terrio on H3. This is a local CPU comparison. Neither result describes distributed throughput.

| Selected center method | Rectangles, ms | H3, ms | Additional preparation |
|---|---:|---:|---|
| GDAL raster traversal | 234.8 | 371.7 | None |
| NumPy rasterize and reduce | 315.1 | 391.3 | None |
| GeoTrellis | 1,206.9 | 1,501.3 | None |
| Rasterio per zone | 4,384.0 | 2,020.2 | None |
| rasterstats | 16,089.6 | 44,646.6 | None |
| DuckDB grouping | 227.2 | 287.3 | Label grid |
| NumPy grouping | 257.8 | 290.5 | Label grid |
| xarray-spatial | 469.5 | 490.2 | Label grid |
| flox | 708.4 | 526.7 | Label grid |
| Dask with flox | 553.0 | 652.6 | Label grid |
| GRASS GIS | 1,248.8 | 1,361.3 | Label grid |
| WhiteboxTools | 1,473.6 | 1,533.8 | Label grid |

These are measured implementations from [the methods list](METHODS.md). Command-line programs and in-process libraries include different interface costs. Neither retained label map could beat the fastest direct median here even if supplied free. For the rectangles, the 152 ms label build put NumPy grouping ahead of rasterizing every time after an estimated three calls. That projection spans no finite crossing at the lower end of the paired saving interval. The study does not measure reuse of a label map already in RAM.

## Touched cells and a desktop hybrid

In the [six-method local touched-cell block](data/measured/touch) all answers passed that definition. On rectangles, SedonaDB and GDAL raster traversal had the lowest two medians at 402 and 412 ms. On H3 the lowest were SedonaDB at 229 and GDAL feature at 251. GeoTrellis took 2.49 and 1.53 seconds, Rasterio 4.52 and 2.91 seconds and rasterstats 24.26 and 55.02 seconds respectively. All use four available CPUs. No paid label map was used. Repeating the request with a single center-based zone ID raster here would change the question.

[QGIS 3.40.6 and 4.4.1](data/measured/hybrid) both matched the hybrid reference for every result. The largest scaled difference was below 2.5 × 10⁻¹¹. Their medians were 350 and 486 ms on the rectangles and 322 and 375 ms on H3. The installations also differ in packaging and native dependencies. This is a timing comparison of those two installations and does not identify a change attributable to a QGIS release.

## Julia and DuckDB Raster on other hosts

* [Rasters.jl](data/actions/52003425224.json) passed both center and touched requests on a four-CPU public runner. For centers, SedonaDB took 60.59 ms on rectangles against Julia's 61.69. Julia divided by SedonaDB had a paired ratio of 1.049 [0.842, 1.851], inconclusive. For H3 the medians were 34.94 and 53.80 and the ratio was 1.546 [1.349, 3.220]. The corresponding touched ratios were 1.042 [0.946, 1.888] and 1.512 [1.309, 3.142]. These are pointwise intervals after warm-up, excluding the cost of starting Julia.
* [DuckDB Raster](data/actions/52001941664.json) took 893 and 895 ms for touched sums on rectangles and H3. SedonaDB took 83 and 47 in that same job. A [prior attempt](data/actions/51999710132.json) failed to load the spatial extension and remains visible. This tests that release's touched-pixel implementation. The [DuckDB Spatial experiment](SPECIALISTS.md) instead computes planar fractional coverage from geometry.

## Local Spark and the Beast raster join

[The four-CPU center comparison](data/measured/spark-center) uses a running JVM and local Spark. SedonaDB read the original H3 and rectangle inputs in 90 and 139 ms respectively. Apache Sedona on local Spark took 5,610 and 3,495 ms. A Spark deployment spanning workers could behave differently. These requests include the full operation through the result, with neither distributed scaling nor job startup measured.

The Beast Raptor operation failed on both original files. The first request raised an array index exception and the second failed to parse a timestamp. To separate input compatibility from calculation, we paid for a [lossless tiled copy with nonessential metadata omitted](data/build/build-flat). The three-build medians were 214 ms for the H3 input and 119 ms for the rectangle input. With that file Raptor passed in 273 and 413 ms, and SedonaDB in 89 and 135 ms. The Raptor recipe had no observed median break-even against direct SedonaDB even before charging conversion. Repacking changes layout and metadata together, so this is not proof of the specific cause of the array error.

[Under the touched-cell rule](data/measured/spark-touch), all six configurations passed. SedonaDB needed 87 and 153 ms, Rasterio 2,065 and 4,116 ms and local Spark 6,471 and 3,270 ms. Both input pairs used the original files. The absolute times for SedonaDB also differ from the earlier six-method experiment. Use it as the paired control inside each block.
