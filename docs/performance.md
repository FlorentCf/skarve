# How fast Skarve is

## Many zones in one call

The mean, the smallest and the largest pixel of every zone, on a raster of 10,000 × 10,000 pixels (Float32, DEFLATE, 239 MB). Seconds on 4 cores:

| | 10,000 zones of about 10 pixels | 10,000 zones of about 1,300 | 500 zones of about 130,000 | 1,000,000 zones of about 10 |
|---|---:|---:|---:|---:|
| **From a GeoDataFrame to a DataFrame** | | | | |
| `skarve.zonal_stats` | **0.25** | **0.31** | **0.30** | **2.3** |
| `skarve.zonal_stats`, 1 thread | 0.83 | 1.05 | 0.88 | 5.7 |
| `exactextract.exact_extract` | 2.83 | 4.47 | 4.14 | 108 |
| **From a GeoPackage to a CSV file** | | | | |
| `skarve zonal-stats` | **0.25** | **0.30** | **0.29** | **2.2** |
| `skarve zonal-stats`, 1 thread | 0.84 | 1.03 | 0.87 | 5.8 |
| `gdal raster zonal-stats` | 0.74 | 2.12 | 2.59 | 15.8 |

All of them count a pixel at the edge of a zone with the part that lies inside, and the results of any two agree to 9 digits. In the first three columns, `skarve.zonal_stats` needs up to 75 MiB of memory for the call, and exactextract 458 MiB or more. For a million zones, it is 343 MiB and 1,995 MiB.

These are exactextract 0.3.0 and GDAL 3.12.4 with `--pixels fractional`. Both can go from zone to zone or from block to block, and the table shows the faster way. (For a million zones, only the second was tried, which is faster for small zones.) GDAL may use all cores, and does so to decompress. exactextract has no such option in Python. All numbers are the fastest of 4 runs, except for a million zones with exactextract and GDAL, which ran once. The raster was in the memory of the system.

### Medians and standard deviations

The same 500 zones of about 130,000 pixels, with other statistics. Again, these are seconds on 4 cores:

| | `mean`, `min`, `max` | `stdev` | `median` |
|---|---:|---:|---:|
| **From a GeoDataFrame to a DataFrame** | | | |
| `skarve.zonal_stats` | **0.30** | **0.32** | **0.42** |
| `skarve.zonal_stats`, 1 thread | 0.88 | 1.07 | 1.43 |
| `exactextract.exact_extract` | 4.14 | 4.32 | 25.2 |
| **From a GeoPackage to a CSV file** | | | |
| `skarve zonal-stats` | **0.29** | **0.32** | **0.46** |
| `skarve zonal-stats`, 1 thread | 0.87 | 1.05 | 1.47 |
| `gdal raster zonal-stats` | 2.59 | 2.70 | – |

A median needs all pixels of a zone and not only their sum. `skarve.zonal_stats` takes 130 MiB of memory for these, and exactextract 479 MiB. If it goes from block to block, it takes 4,280 MiB and 30 s. Its medians agree with those of Skarve to 5 digits, because it interpolates between two pixels, and Skarve returns the value of one. GDAL has no medians here. All numbers are the fastest of 3 runs, or of 4 in the first column.

### Try it

Other computers, rasters and zones give other ratios. [`benchmarks/many-zones/compare.py`](../benchmarks/many-zones/compare.py) makes the same raster and zones. The tables above keep the original measurements. New runs shuffle the programs in each round with a fixed seed and report median times. Use `--sets million` to include the million-zone case on its own.

```sh
pip install skarve-engine geopandas rasterio exactextract
python benchmarks/many-zones/compare.py work --rounds 7 2> timings.jsonl
python benchmarks/many-zones/compare.py work --sets large --statistics median
```

Each measurement records the round, program and first result used for comparison. Compare programs within the same round on the same machine. The script checks the number of zones, missing values and agreement to an absolute or relative tolerance of `1e-5`. It keeps interpolated and inverted-CDF medians in separate tables. Agreement with the first result checks consistency. The [full benchmark suite](../benchmarks/sota/README.md) also checks answers against an independent reference.

## What makes a query fast

- **Ask for all zones in one call.** Zones that touch the same block can share the work of reading and decompressing it. In a loop, each zone can pay that cost again.
- **Use files in blocks.** Most tools write them if you ask for tiles, such as `gdal_translate -of COG`, with 256 or 512 pixels on each side. A file in strips, each as wide as the raster, has to be decompressed from edge to edge for one small zone.
- **Ask for all statistics at once.** The mean and extremes share a pass. Exact [quantiles](NUMERICS.md#quantiles) can need further passes over some blocks. For the zones of the second table, `mean`, `min`, `max`, `std`, `median` and `p90` together take 0.50 s, and the mean alone 0.26 s.
- **Keep a raster open for many queries.** `Skarve().infuse(raster)` keeps what it knows about the file, and its latest blocks. See [Several queries on one raster](zonal-stats.md#several-queries-on-one-raster).
- **Let it use all cores.** This is the default. `threads=` in a call or `SKARVE_THREADS` sets another number, and the results are the same.
- **For repeated queries on large zones**, compile the raster into an [SKV file](skv.md). For sums and means, `carve` can use summaries of blocks entirely inside the zone. For a median, it skips interior blocks when their minimum, maximum and count are enough to settle their contribution. This saves more reads on smooth terrain than on random noise.
- **For files on a server**, see [Rasters on a server](sources-and-caching.md#rasters-on-a-server).

## Earlier reports

Every report is about one version, one computer and its own set of tasks. Speeds of different reports can't be compared or multiplied.

- [Many programs on public rasters](../benchmarks/sota/results/REPORT.md), one zone or one batch at a time, with its [protocol](../benchmarks/sota/PROTOCOL.md) and [how to repeat it](../benchmarks/sota/README.md).
- [Native Skarve with SKV](../benchmarks/native-skv/REPORT.md), with all losses and the costs of preparation.
- [Skarve 0.1 with the optional exactextract backend](../benchmarks/beta2/report/REPORT.md), and [the first report](../benchmarks/report/REPORT.md). In the first of them, 12 tasks with a historical version as control failed their numerical checks, and have no valid speeds.
