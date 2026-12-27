# Where competitors lead

[Report](COMPETITIVE_RESULTS.md) · [Every comparison with an external method](data/export/tradeoffs.csv) · [Configuration details](data/export/cells.csv) · [Every preprocessing scenario](data/export/all_in.csv)

## Supported material losses

**16 supported losses** against registered settings. Each row met the simultaneous criterion after accounting for both stages and all 306 slots. The ratio is the median of paired rival / Skarve times. Lower favors the rival. The full adjusted interval must be below 1/1.05. Times are medians in ms. The SKV time excludes compilation, so a supported loss there is particularly consequential.

| ID | CPUs | Skarve | ms | Faster rival | ms | Paired ratio | Simultaneous interval |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 34.05 | exact-feature | 21.38 | 0.6367 | [0.435, 0.717] |
| three | 4 | Direct | 34.05 | gdal-feature | 19.96 | 0.5939 | [0.451, 0.683] |
| three | 1 | Direct | 32.46 | exact-feature | 21.15 | 0.6345 | [0.511, 0.769] |
| three | 1 | Direct | 32.46 | gdal-feature | 20.97 | 0.6354 | [0.560, 0.780] |
| three | 1 | Direct | 32.46 | terrio | 16.16 | 0.4941 | [0.393, 0.596] |
| three | 1 | Direct | 32.46 | cogzilla | 22.61 | 0.6828 | [0.594, 0.761] |
| thirty | 4 | Direct | 117.92 | exact-feature | 53.47 | 0.4472 | [0.323, 0.722] |
| thirty | 4 | Direct | 117.92 | exact-raster | 58.45 | 0.4616 | [0.367, 0.802] |
| thirty | 4 | Direct | 117.92 | gdal-feature | 55.37 | 0.4467 | [0.362, 0.628] |
| thirty | 4 | Direct | 117.92 | terrio | 75.28 | 0.5428 | [0.364, 0.884] |
| thirty | 1 | Direct | 122.39 | exact-feature | 89.74 | 0.7275 | [0.460, 0.861] |
| drive | 4 | Direct | 165.20 | exact-raster | 80.51 | 0.5774 | [0.289, 0.910] |
| drive | 4 | Direct | 165.20 | gdal-feature | 103.09 | 0.6388 | [0.477, 0.849] |
| drive | 1 | Direct | 124.75 | exact-feature | 97.46 | 0.7578 | [0.466, 0.947] |
| admin | 1 | Direct | 71.43 | gdal-raster | 50.19 | 0.7034 | [0.540, 0.793] |
| admin | 1 | SKV | 72.34 | gdal-raster | 50.19 | 0.6838 | [0.503, 0.808] |

## How to find every other advantage

The [trade-off ledger](data/export/tradeoffs.csv) covers 17,187 external comparisons from 9,405 configuration records, including excluded slots, repeated stages and distinct clocks on the same calls. Counts across those rows have no win-rate interpretation. Keep series, case, CPUs, clock and both engine IDs together.

| Filter in tradeoffs.csv | What the matching rows mean |
| --- | --- |
| supported_loss | Only the registered losses above. |
| speed_signal | At least one lower marginal median, lower paired median ratio than 1, or supported loss. |
| role = additional stage | First stage replaced by a trigger, or repeat used as a control only. |
| upper_below_margin | Upper pointwise limit below 1/1.05, with no adjustment for multiple searches. |
| rival_only_valid | Skarve was unavailable or failed for an otherwise comparable peer. |
| smaller_counters | Available counters lower for the rival. No resource significance test. |
| rival_cheaper_from | First call count when the rival costs less including builds. |
| any_signal | At least one query, resource, availability or total-cost advantage. |

Blank price windows mean no cheaper count when priced is true, or missing prices otherwise. A start with no end stays cheaper. Cost scenarios assume reusable inputs and ignore storage rent, network fees and invalidation. A stored-weights solution needs the same zones and grid. RSS and read counters are omitted from the smaller-counter flags for separate servers and child executables. Compare the individual processes in the detailed records. Alternative definitions never count as a faster exact calculation.

[Process and query clocks](tables/CLOCKS.md) also lists the paired comparisons on fresh Python and R file or network workers under both clocks. It flags cases where the direction changes and preserves the second clock even when it disadvantages Skarve.

## Every workload with a lower observed time

These are leads for investigation. The **lowest rival time** is the smallest eligible rival median among the rows listed for that target. The last column also retains every rival with a paired median ratio below one, even if the two individual medians point the other way. A † marks an upper pointwise bound below 1/1.05. The word “loss” marks a supported loss. A rival followed by (P) requires preprocessing. “Paired only” means that the paired ratio favors the rival but its individual time median is not lower. This section includes repeats that carry no decision weight. Different clocks, outputs, budgets or hosts stay in separate groups.

### Registered file calls · [closed-63efb72](data/rc/measured/closed-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 34.05 | 19.28 | terrio†, gdal-feature (loss), exact-feature (loss), cogzilla† |
| three | 1 | Direct | 32.46 | 16.16 | terrio (loss), gdal-feature (loss), exact-feature (loss), cogzilla (loss) |
| thirty | 4 | Direct | 117.92 | 53.47 | exact-feature (loss), gdal-feature (loss), exact-raster (loss), terrio (loss), cogzilla†, gdal-raster |
| thirty | 1 | Direct | 122.39 | 69.46 | terrio†, gdal-feature†, exact-feature (loss), exact-raster |
| drive | 4 | Direct | 165.20 | 80.51 | exact-raster (loss), terrio†, gdal-feature (loss), exact-feature†, cogzilla, gdal-raster |
| drive | 1 | Direct | 124.75 | 90.92 | gdal-feature†, exact-feature (loss), terrio†, exact-raster |
| admin | 4 | SKV | 52.10 | 50.64 | gdal-feature |
| admin | 1 | Direct | 71.43 | 50.19 | gdal-raster (loss), gdal-feature† |
| admin | 1 | SKV | 72.34 | 50.19 | gdal-raster (loss), gdal-feature† |
| retail | 1 | Direct | 173.92 | 163.50 | terrio, gdal-feature |
| hex | 4 | Direct | 232.32 | 145.94 | terrio† |

### Fresh confirmation · [confirm-63efb72](data/rc/measured/confirm-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 31.40 | 18.95 | terrio†, gdal-feature†, exact-feature†, cogzilla† |
| thirty | 4 | Direct | 112.07 | 47.76 | gdal-feature†, exact-feature†, exact-raster†, terrio†, cogzilla, gdal-raster |
| retail | 4 | Direct | 108.95 | 101.58 | terrio |

### Package defaults · [defaults](data/rc/public/defaults/measured/defaults)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 26.49 | 4.00 | cogzilla†, terrio†, exact-feature†, gdal-feature† |
| thirty | 4 | Direct | 84.15 | 31.98 | cogzilla†, terrio†, gdal-feature†, exact-feature†, exactextractr† |
| retail | 4 | Direct | 82.74 | 54.17 | terrio† |

### Prepared zones · [prepared](data/rc/public/defaults/measured/prepared)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 25.77 | 12.51 | terrio†, gdal-feature†, exact-feature†, cogzilla†, terra-latest-grid†, exact-raster† |
| thirty | 4 | Direct | 83.05 | 28.47 | gdal-feature†, exact-feature†, terrio†, exact-raster†, exactextractr†, cogzilla†, gdal-raster† |
| retail | 4 | Direct | 84.44 | 58.12 | terrio† |

### Resident raster · [resident](data/rc/public/methods/measured/resident)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 2.15 | 0.54 | terrio†, cogzilla†, exact-feature†, gdal-feature† |
| three | 4 | SKV | 2.69 | 0.54 | terrio†, cogzilla†, exact-feature†, gdal-feature† |
| retail | 4 | Direct | 54.95 | 21.23 | terrio† |
| retail | 4 | SKV | 33.21 | 21.23 | terrio† |

### Sessions of 25 queries · [interactive](data/rc/public/methods/measured/interactive)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| visit | 4 | Direct | 110.14 | 30.52 | terrio†, cogzilla†, exact-feature†, gdal-feature† |
| return | 4 | Direct | 34.56 | 28.94 | terrio†, gdal-feature†, cogzilla†, exact-feature† |

### Fresh processes with pandas preloaded · [cold](data/rc/public/defaults/measured/cold)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 432.19 | 56.37 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| three | 4 | SKV | 406.71 | 56.37 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| thirty | 4 | Direct | 489.87 | 78.39 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| thirty | 4 | SKV | 412.07 | 78.39 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| retail | 4 | Direct | 494.71 | 108.06 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |
| retail | 4 | SKV | 439.82 | 108.06 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |

### Two-CPU scaling · [scale-cpu](data/rc/public/defaults/measured/scale-cpu)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 2 | Direct | 25.47 | 13.33 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| thirty | 2 | Direct | 82.38 | 42.53 | terrio†, gdal-feature†, exact-feature†, exact-raster†, exactextractr†, cogzilla |
| retail | 2 | Direct | 99.23 | 89.71 | terrio† |
| admin | 2 | Direct | 43.04 | 33.36 | gdal-raster†, gdal-feature† |
| admin | 2 | SKV | 43.79 | 33.36 | gdal-raster†, gdal-feature† |

### Local HTTP · [http-0](data/rc/public/http/measured/http-0)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 92.79 | 16.24 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster |
| http | 4 | SKV | 94.44 | 16.24 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster |

### Tuned local HTTP · [http-tuned-0](data/rc/public/http/measured/http-tuned-0)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 92.87 | 16.26 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster† |
| http | 4 | SKV | 95.92 | 16.26 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster† |

### HTTP with 20 ms delay · [http-20](data/rc/public/http/measured/http-20)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 154.08 | 76.54 | terrio†, cogzilla† |
| http | 4 | SKV | 175.56 | 76.54 | terrio†, cogzilla† |

### Tuned HTTP with 20 ms delay · [http-tuned-20](data/rc/public/http/measured/http-tuned-20)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 152.80 | 75.97 | terrio†, exact-feature†, cogzilla†, gdal-feature†, exact-raster† |
| http | 4 | SKV | 174.75 | 75.97 | terrio†, exact-feature†, cogzilla†, gdal-feature†, exact-raster†, exactextractr |

### Current planar terra and R burns · [more-r](data/rc/public/defaults/measured/more-r)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 25.42 | 13.89 | terrio†, exact-feature†, gdal-feature†, cogzilla†, controlledburn†, exact-raster |
| thirty | 4 | Direct | 82.45 | 30.96 | gdal-feature†, exact-feature†, exact-raster†, terrio†, controlledburn†, exactextractr†, cogzilla†, gdal-raster† |
| drive | 4 | Direct | 87.99 | 42.14 | exact-raster†, terrio†, controlledburn†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster† |
| retail | 4 | Direct | 82.24 | 60.82 | terrio† |
| hex | 4 | Direct | 167.91 | 62.88 | terrio† |

### Environmental data and workload scale · [environment](data/rc/public/methods/measured/environment)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| weather | 4 | Direct | 3.66 | 3.23 | terrio† |
| weather | 4 | SKV | 3.80 | 3.23 | terrio† |
| scale16 | 4 | Direct | 105.00 | 30.59 | exact-raster†, terrio†, cogzilla†, gdal-raster†, gdal-feature†, exact-feature†, exactextractr† |
| scale64 | 4 | Direct | 107.66 | 41.46 | terrio†, exact-raster†, gdal-raster†, gdal-feature†, exact-feature†, exactextractr, cogzilla† |

### 512 MiB RSS limit · [rss](data/rc/public/methods/measured/rss)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 89.27 | 32.44 | gdal-feature†, gdal-feature-rows†, exact-feature†, terrio†, exact-raster†, cogzilla†, gdal-raster†, gdal-raster-rows† |
| thirty | 4 | skarve-preload | 89.71 | 32.44 | gdal-feature†, gdal-feature-rows†, exact-feature†, terrio†, exact-raster†, cogzilla†, gdal-raster†, gdal-raster-rows† |

### Native commands · [native-cli](data/rc/public/commands/measured/native-cli)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 66.35 | 57.06 | gdal-feature†, cpp-feature†, cpp-parallel-small† |
| drive | 4 | Direct | 67.47 | 58.98 | cpp-parallel-small†, cpp-raster, cpp-parallel |

### Rectangular summed-area table · [rectangles](data/rc/public/methods/measured/rectangles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| boxes | 1 | Direct | 71.14 | 42.40 | numpy-integral (P)†, gdal-feature† |
| boxes | 1 | SKV | 47.69 | 42.40 | numpy-integral (P)† |

### PostGIS Raster · [sql-63efb72](data/rc/public/sql/measured/sql-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 20.15 | 4.87 | postgis-128 (P)†, postgis-64 (P)†, terrio†, exact-feature†, gdal-feature† |
| thirty | 1 | Direct | 65.97 | 16.67 | postgis-64 (P)†, postgis-128 (P)†, terrio†, exact-feature†, gdal-feature†, exact-raster† |
| drive | 1 | Direct | 70.74 | 50.27 | gdal-feature†, exact-feature†, terrio†, exact-raster† |
| admin | 1 | Direct | 40.36 | 26.98 | gdal-feature†, gdal-raster†, exact-raster |
| admin | 1 | SKV | 42.11 | 26.98 | gdal-feature†, gdal-raster†, exact-raster |
| retail | 1 | Direct | 91.18 | 70.56 | terrio† |
| hex | 1 | Direct | 97.01 | 86.59 | terrio† |
| boxes | 1 | Direct | 53.00 | 44.01 | gdal-feature† |

### SAGA GIS radii · [saga-radius](data/rc/public/saga/measured/saga-radius)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 186.07 | 60.47 | terrio†, exact-feature, gdal-feature |
| three | 4 | SKV | 156.61 | 60.47 | terrio† |
| thirty | 4 | Direct | 247.12 | 80.01 | terrio†, gdal-feature†, exact-raster†, exact-feature†, gdal-raster |
| thirty | 4 | SKV | 158.82 | 80.01 | terrio† |

### SAGA GIS batches · [saga-batches](data/rc/public/saga/measured/saga-batches)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| admin | 4 | Direct | 184.21 | 96.67 | terrio† |
| admin | 4 | SKV | 183.45 | 96.67 | terrio† |
| drive | 4 | Direct | 251.27 | 101.12 | terrio†, exact-raster†, gdal-feature†, exact-feature†, gdal-raster |
| drive | 4 | SKV | 165.12 | 101.12 | terrio† |
| retail | 4 | Direct | 239.03 | 111.76 | terrio† |
| retail | 4 | SKV | 185.40 | 111.76 | terrio† |
| hex | 4 | Direct | 318.19 | 121.90 | terrio† |
| hex | 4 | SKV | 181.88 | 121.90 | terrio† |
| boxes | 4 | Direct | 199.56 | 132.82 | terrio† |
| boxes | 4 | SKV | 184.53 | 132.82 | terrio† |

### Local Sabre service · [service](data/rc/public/methods/measured/service)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| admin | 4 | Direct | 33.37 | 31.18 | gdal-feature†, gdal-raster |
| admin | 4 | SKV | 34.72 | 31.18 | gdal-feature†, gdal-raster† |

### Sparse coverage libraries · [sparse](data/rc/public/coverage/measured/sparse)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 20.41 | 10.00 | terrio†, exact-feature†, gdal-feature†, burnscars†, controlledburn-rs†, exactcover†, gridburn†, controlledburn† |
| three | 4 | Direct | 20.74 | 10.39 | terrio†, exact-feature†, gdal-feature†, exactcover†, controlledburn-rs†, burnscars†, gridburn†, controlledburn†, exact-raster |
| thirty | 1 | Direct | 65.16 | 33.13 | terrio†, controlledburn-rs†, burnscars†, exactcover†, exact-feature†, gdal-feature†, controlledburn†, gridburn†, exact-raster† |
| thirty | 4 | Direct | 67.61 | 23.70 | burnscars†, terrio†, controlledburn-rs†, gdal-feature†, exactcover†, exact-feature†, exact-raster†, controlledburn†, gridburn†, gdal-raster† |
| drive | 1 | Direct | 70.57 | 47.17 | exactcover†, controlledburn-rs†, burnscars†, gdal-feature†, exact-feature†, terrio†, controlledburn†, exact-raster†, gridburn |
| drive | 4 | Direct | 72.67 | 27.28 | exactcover†, burnscars†, controlledburn-rs†, exact-raster†, terrio†, controlledburn†, gdal-feature†, gridburn†, exact-feature†, gdal-raster† |
| retail | 1 | Direct | 92.41 | 71.75 | terrio†, exactcover, controlledburn-rs, burnscars |
| retail | 4 | Direct | 58.48 | 41.40 | terrio†, exactcover†, burnscars†, controlledburn-rs† |
| admin | 1 | Direct | 41.05 | 19.61 | controlledburn-rs†, burnscars†, exactcover†, gdal-feature†, gdal-raster†, controlledburn†, exact-raster |
| admin | 1 | SKV | 42.78 | 19.61 | controlledburn-rs†, burnscars†, exactcover†, gdal-feature†, gdal-raster†, controlledburn†, exact-raster, gridburn |
| admin | 4 | Direct | 24.00 | 16.38 | exactcover†, controlledburn-rs†, burnscars† |
| admin | 4 | SKV | 23.85 | 16.38 | exactcover†, controlledburn-rs†, burnscars† |
| hex | 1 | Direct | 97.52 | 86.99 | terrio†, exactcover |
| hex | 4 | Direct | 110.96 | 44.98 | terrio†, exactcover†, burnscars†, controlledburn-rs† |
| boxes | 1 | Direct | 53.13 | 44.19 | gdal-feature† |

### Reusable geometry weights · [operators](data/rc/public/operators/measured/operators)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 21.16 | 10.74 | geohalo-ram (P)†, extractrs-ram (P)†, terrio†, geohalo-npz (P)†, burn-parquet-index (P)†, exact-feature†, gdal-feature†, burnscars†, exactcover†, controlledburn-rs†, extractrs†, burn-parquet†, geohalo†, pixtract, exact-raster |
| thirty | 4 | Direct | 67.34 | 19.02 | geohalo-ram (P)†, extractrs-ram (P)†, burnscars†, controlledburn-rs†, terrio†, gdal-feature†, geohalo-npz (P)†, exact-feature†, exactcover†, exact-raster†, pixtract†, extractrs†, burn-parquet-index (P)†, burn-parquet†, gdal-raster†, geohalo |
| drive | 4 | Direct | 71.44 | 20.13 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exactcover†, burnscars†, controlledburn-rs†, exact-raster†, extractrs†, terrio†, burn-parquet-index (P)†, geohalo†, pixtract†, gdal-feature†, exact-feature†, gdal-raster†, burn-parquet† |
| retail | 4 | Direct | 60.99 | 40.23 | terrio†, geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exactcover†, burnscars†, controlledburn-rs |
| admin | 4 | Direct | 23.10 | 1.96 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, burn-parquet-index (P)†, burnscars†, controlledburn-rs†, exactcover† |
| admin | 4 | SKV | 22.78 | 1.96 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, burn-parquet-index (P)†, burnscars†, controlledburn-rs†, exactcover† |
| hex | 4 | Direct | 106.33 | 47.24 | terrio†, geohalo-ram (P)†, extractrs-ram (P)†, exactcover†, geohalo-npz (P)†, burnscars†, controlledburn-rs†, burn-parquet-index (P)† |

### GeoTrellis fractional visitor · [geotrellis](data/rc/public/geotrellis/measured/geotrellis)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 26.81 | 13.89 | terrio†, exact-feature†, gdal-feature† |
| thirty | 4 | Direct | 86.47 | 32.27 | gdal-feature†, terrio†, exact-feature†, exact-raster†, gdal-raster† |
| drive | 4 | Direct | 91.72 | 43.94 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster† |
| retail | 4 | Direct | 77.28 | 54.94 | terrio† |
| hex | 4 | Direct | 145.17 | 58.25 | terrio† |

### Single-polygon and summary APIs · [carve](data/rc/public/geometry/measured/carve)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 21.11 | 9.31 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 1 | skarve-carve | 19.83 | 9.31 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 1 | skarve-rsi | 20.35 | 9.31 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 4 | Direct | 21.45 | 9.42 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster† |
| three | 4 | skarve-carve | 20.02 | 9.42 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster |
| three | 4 | skarve-rsi | 20.40 | 9.42 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster† |
| thirty | 1 | Direct | 67.35 | 33.47 | terrio†, exact-feature†, gdal-feature†, exact-raster†, cogzilla† |
| thirty | 1 | skarve-carve | 64.52 | 33.47 | terrio†, exact-feature†, gdal-feature†, exact-raster†, cogzilla† |
| thirty | 1 | skarve-rsi | 64.48 | 33.47 | terrio†, exact-feature†, gdal-feature†, exact-raster†, cogzilla† |
| thirty | 4 | Direct | 69.10 | 24.42 | gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla†, gdal-raster† |
| thirty | 4 | skarve-carve | 29.87 | 24.42 | gdal-feature†, exact-feature†, terrio, exact-raster† |
| thirty | 4 | skarve-rsi | 63.96 | 24.42 | gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla†, gdal-raster† |
| drive | 1 | Direct | 71.66 | 46.10 | gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla |
| drive | 1 | skarve-carve | 77.62 | 46.10 | gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla† |
| drive | 1 | skarve-rsi | 87.94 | 46.10 | gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla† |
| drive | 4 | Direct | 73.74 | 31.86 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla |
| drive | 4 | skarve-carve | 75.35 | 31.86 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla† |
| drive | 4 | skarve-rsi | 88.54 | 31.86 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla† |
| retail | 1 | Direct | 92.86 | 70.85 | terrio† |
| retail | 1 | skarve-carve | 173.82 | 70.85 | terrio†, gdal-feature†, exact-raster†, exact-feature†, gdal-raster† |
| retail | 1 | skarve-carve-skv | 206.31 | 70.85 | terrio†, gdal-feature†, exact-raster†, exact-feature†, gdal-raster†, cogzilla† |
| retail | 1 | skarve-rsi | 237.69 | 70.85 | terrio†, gdal-feature†, exact-raster†, exact-feature†, gdal-raster†, cogzilla† |
| retail | 4 | Direct | 59.53 | 39.63 | terrio† |
| retail | 4 | skarve-carve | 174.87 | 39.63 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |
| retail | 4 | skarve-carve-skv | 204.26 | 39.63 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature†, cogzilla† |
| retail | 4 | skarve-rsi | 238.04 | 39.63 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature†, cogzilla† |

### Persistent summary APIs · [carve-interactive](data/rc/public/geometry/measured/carve-interactive)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| visit | 1 | Direct | 84.08 | 39.34 | terrio†, cogzilla†, exact-feature†, gdal-feature† |
| visit | 1 | skarve-rsi | 90.22 | 39.34 | terrio†, cogzilla†, exact-feature†, gdal-feature†, exact-raster |
| visit | 4 | Direct | 84.41 | 22.60 | terrio†, cogzilla†, exact-feature†, gdal-feature† |
| visit | 4 | skarve-rsi | 91.15 | 22.60 | terrio†, cogzilla†, exact-feature†, gdal-feature† |
| return | 1 | Direct | 26.54 | 22.30 | gdal-feature†, exact-feature†, cogzilla† |
| return | 1 | skarve-rsi | 33.16 | 22.30 | gdal-feature†, exact-feature†, cogzilla† |
| return | 4 | Direct | 26.34 | 21.94 | gdal-feature†, terrio†, exact-feature†, cogzilla† |
| return | 4 | skarve-rsi | 33.07 | 21.94 | gdal-feature†, terrio†, exact-feature†, cogzilla† |

### Grid and boundary algorithms · [planar](data/rc/public/geometry/measured/planar)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 20.34 | 3.23 | prefix-map (P)†, terrio†, geos-grid†, exact-feature†, gdal-feature†, burnscars†, controlledburn-rs†, exactcover†, prefix-direct† |
| three | 4 | Direct | 20.80 | 3.27 | prefix-map (P)†, terrio†, geos-grid†, exact-feature†, gdal-feature†, burnscars†, exactcover†, controlledburn-rs†, prefix-direct†, exact-raster |
| thirty | 1 | Direct | 65.04 | 3.63 | prefix-map (P)†, terrio†, controlledburn-rs†, exactcover†, burnscars†, geos-grid†, prefix-direct†, gdal-feature†, exact-feature†, exact-raster† |
| thirty | 1 | SKV | 4.56 | 3.63 | prefix-map (P)† |
| thirty | 4 | Direct | 67.40 | 3.64 | prefix-map (P)†, burnscars†, terrio†, controlledburn-rs†, exactcover†, geos-grid†, prefix-direct†, gdal-feature†, exact-feature†, exact-raster†, gdal-raster† |
| thirty | 4 | SKV | 4.77 | 3.64 | prefix-map (P)† |
| drive | 1 | Direct | 69.26 | 7.39 | prefix-map (P)†, exactcover†, controlledburn-rs†, burnscars†, prefix-direct†, gdal-feature†, geos-grid†, exact-feature†, terrio†, exact-raster† |
| drive | 1 | SKV | 11.07 | 7.39 | prefix-map (P)† |
| drive | 4 | Direct | 71.42 | 7.79 | prefix-map (P)†, exactcover†, geos-grid†, burnscars†, controlledburn-rs†, prefix-direct†, exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster† |
| drive | 4 | SKV | 10.97 | 7.79 | prefix-map (P)† |
| retail | 1 | Direct | 89.31 | 19.18 | prefix-map (P)†, terrio†, controlledburn-rs†, exactcover, burnscars |
| retail | 1 | SKV | 32.67 | 19.18 | prefix-map (P)† |
| retail | 4 | Direct | 57.07 | 19.61 | prefix-map (P)†, terrio†, exactcover†, burnscars†, controlledburn-rs†, geos-grid† |
| retail | 4 | SKV | 24.85 | 19.61 | prefix-map (P)† |
| admin | 1 | Direct | 39.16 | 18.47 | controlledburn-rs†, burnscars†, exactcover†, geos-grid†, prefix-map (P)†, gdal-feature†, gdal-raster†, prefix-direct† |
| admin | 1 | SKV | 40.91 | 18.47 | controlledburn-rs†, burnscars†, exactcover†, geos-grid†, prefix-map (P)†, gdal-feature†, gdal-raster†, prefix-direct†, exact-raster |
| admin | 4 | Direct | 25.85 | 12.58 | geos-grid†, burnscars†, exactcover†, controlledburn-rs† |
| admin | 4 | SKV | 22.82 | 12.58 | geos-grid†, burnscars†, exactcover†, controlledburn-rs† |
| hex | 1 | Direct | 95.69 | 37.64 | prefix-map (P)†, terrio†, exactcover |
| hex | 1 | SKV | 44.09 | 37.64 | prefix-map (P)† |
| hex | 4 | Direct | 109.75 | 38.01 | prefix-map (P)†, terrio†, exactcover†, burnscars†, controlledburn-rs†, geos-grid†, prefix-direct |
| boxes | 1 | Direct | 52.34 | 43.78 | gdal-feature†, prefix-map (P)† |

### Estimated coverage · [sampling](data/rc/public/methods/measured/sampling)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 27.57 | 14.80 | terrio†, exact-feature†, gdal-feature† |
| thirty | 4 | Direct | 89.44 | 32.76 | gdal-feature†, exact-feature†, terrio† |
| drive | 4 | Direct | 95.09 | 54.07 | terrio†, gdal-feature†, exact-feature† |

### Version sensitivity · [dev](data/rc/public/dev/measured/dev)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 29.21 | 12.25 | terrio†, exact-feature†, exact-feature-dev†, exact-feature-local†, gdal-feature†, exact-raster-local†, exact-raster†, exact-raster-dev†, exactextractr, exactextractr-dev |
| thirty | 4 | Direct | 96.02 | 27.63 | gdal-feature†, terrio†, exact-feature†, exact-feature-dev†, exact-feature-local†, exact-raster†, exact-raster-local†, exact-raster-dev†, exactextractr†, exactextractr-dev†, gdal-raster† |
| drive | 4 | Direct | 101.94 | 38.77 | exact-raster-dev†, exact-raster†, exact-raster-local†, terrio†, exact-feature†, gdal-feature†, exact-feature-dev†, exact-feature-local†, exactextractr-dev†, exactextractr†, gdal-raster† |
| retail | 4 | Direct | 84.29 | 46.04 | terrio† |
| hex | 4 | Direct | 156.85 | 53.71 | terrio† |

### Retiled TIFF and Eider · [cog-63efb72](data/rc/public/cog/measured/cog-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 22.62 | 2.48 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, exact-raster |
| thirty | 4 | Direct | 73.10 | 9.21 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, gdal-feature†, exact-feature†, exact-raster†, terrio†, gdal-raster-cog (P)†, gdal-raster† |
| drive | 4 | Direct | 74.45 | 22.81 | exact-feature-cog (P)†, gdal-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, exact-raster†, terrio†, gdal-raster-cog (P)†, gdal-feature†, exact-feature†, gdal-raster† |
| retail | 4 | Direct | 63.06 | 31.21 | terrio-cog (P)†, terrio† |
| hex | 4 | Direct | 121.27 | 40.62 | terrio-cog (P)†, terrio† |

### Fresh processes and import controls · [imports-cold](data/rc/public/defaults/measured/imports-cold)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 165.94 | 57.56 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature |
| three | 4 | SKV | 139.49 | 57.56 | terrio† |
| three | 4 | skarve-preload | 435.73 | 57.56 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows†, gdal-raster† |
| three | 4 | skarve-preload-skv | 409.09 | 57.56 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows†, gdal-raster† |
| thirty | 4 | Direct | 219.49 | 79.32 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows, gdal-raster (paired only) |
| thirty | 4 | SKV | 144.32 | 79.32 | terrio† |
| thirty | 4 | skarve-preload | 491.05 | 79.32 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows†, gdal-raster† |
| thirty | 4 | skarve-preload-skv | 417.13 | 79.32 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows†, gdal-raster† |
| retail | 4 | Direct | 224.69 | 108.24 | terrio† |
| retail | 4 | SKV | 171.66 | 108.24 | terrio† |
| retail | 4 | skarve-preload | 499.00 | 108.24 | terrio†, exact-raster†, gdal-feature-rows†, gdal-feature†, gdal-raster†, gdal-raster-rows†, exact-feature† |
| retail | 4 | skarve-preload-skv | 442.32 | 108.24 | terrio†, exact-raster†, gdal-feature-rows†, gdal-feature†, gdal-raster†, gdal-raster-rows†, exact-feature† |

### Records and import controls · [imports-warm](data/rc/public/defaults/measured/imports-warm)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 25.28 | 13.18 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, cogzilla† |
| three | 1 | skarve-preload | 25.31 | 13.18 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, cogzilla† |
| three | 4 | Direct | 25.59 | 13.71 | terrio†, gdal-feature-rows†, gdal-feature†, exact-feature†, cogzilla†, exact-raster |
| three | 4 | skarve-preload | 25.46 | 13.71 | terrio†, gdal-feature-rows†, gdal-feature†, exact-feature†, cogzilla†, exact-raster |
| thirty | 1 | Direct | 80.89 | 44.41 | terrio†, gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, cogzilla |
| thirty | 1 | skarve-preload | 81.07 | 44.41 | terrio†, gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, cogzilla† |
| thirty | 4 | Direct | 82.82 | 30.67 | gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, terrio†, cogzilla†, gdal-raster†, gdal-raster-rows† |
| thirty | 4 | skarve-preload | 83.02 | 30.67 | gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, terrio†, cogzilla†, gdal-raster†, gdal-raster-rows† |
| drive | 1 | Direct | 86.41 | 59.41 | gdal-feature†, gdal-feature-rows†, exact-feature†, terrio†, exact-raster† |
| drive | 1 | skarve-preload | 86.65 | 59.41 | gdal-feature†, gdal-feature-rows†, exact-feature†, terrio†, exact-raster† |
| drive | 4 | Direct | 87.93 | 41.80 | exact-raster†, terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, gdal-raster†, gdal-raster-rows† |
| drive | 4 | skarve-preload | 88.27 | 41.80 | exact-raster†, terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, gdal-raster†, gdal-raster-rows† |
| admin | 1 | Direct | 51.65 | 33.58 | gdal-raster†, gdal-feature†, gdal-feature-rows†, gdal-raster-rows† |
| admin | 1 | SKV | 54.80 | 33.58 | gdal-raster†, gdal-feature†, gdal-feature-rows†, gdal-raster-rows†, exact-raster |
| admin | 1 | skarve-preload | 51.86 | 33.58 | gdal-raster†, gdal-feature†, gdal-feature-rows†, gdal-raster-rows† |
| admin | 1 | skarve-preload-skv | 55.26 | 33.58 | gdal-raster†, gdal-feature†, gdal-feature-rows†, gdal-raster-rows†, exact-raster |
| boxes | 1 | Direct | 71.04 | 56.52 | gdal-feature† |
| boxes | 1 | skarve-preload | 70.87 | 56.52 | gdal-feature† |
| retail | 1 | Direct | 113.21 | 90.89 | terrio† |
| retail | 1 | skarve-preload | 113.54 | 90.89 | terrio† |
| retail | 4 | Direct | 83.31 | 65.23 | terrio† |
| retail | 4 | skarve-preload | 88.25 | 65.23 | terrio† |
| hex | 1 | Direct | 122.45 | 109.72 | terrio† |
| hex | 1 | skarve-preload | 122.84 | 109.72 | terrio† |
| hex | 4 | Direct | 171.77 | 62.25 | terrio† |
| hex | 4 | skarve-preload | 166.95 | 62.25 | terrio† |

### Zarr v2 · local · [zarr-v2](data/rc/measured/zarr-v2)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 4.25 | 4.92 | terrio (paired only) |
| three | 4 | skarve-xarray | 30.12 | 4.92 | terrio†, gdal-feature†, exact-feature†, exact-raster |
| three | 4 | skarve-dask | 44.09 | 4.92 | terrio†, gdal-feature†, exact-feature†, exact-raster†, xarray-feature†, dask-feature |
| thirty | 4 | skarve-xarray | 56.55 | 12.80 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| thirty | 4 | skarve-dask | 147.41 | 12.80 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, gdal-raster†, dask-feature |
| drive | 4 | skarve-xarray | 58.51 | 35.12 | exact-feature†, terrio†, gdal-feature†, exact-raster† |
| drive | 4 | skarve-dask | 141.91 | 35.12 | exact-feature†, terrio†, gdal-feature†, exact-raster†, gdal-raster† |

### Zarr v3 · local · [zarr-v3](data/rc/measured/zarr-v3)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 4.70 | 4.50 | terrio |
| three | 4 | skarve-xarray | 20.68 | 4.50 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 40.81 | 4.50 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, dask-feature† |
| thirty | 4 | skarve-xarray | 70.80 | 16.71 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| thirty | 4 | skarve-dask | 153.12 | 16.71 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, gdal-raster, dask-feature |
| drive | 4 | skarve-xarray | 70.26 | 37.32 | terrio†, exact-feature†, exact-raster†, gdal-feature† |
| drive | 4 | skarve-dask | 144.40 | 37.32 | terrio†, exact-feature†, exact-raster†, gdal-feature†, gdal-raster† |

### Sharded Zarr v3 · local · [zarr-shard](data/rc/measured/zarr-shard)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | skarve-xarray | 18.71 | 5.61 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 20.89 | 5.61 | terrio†, exact-feature†, gdal-feature† |
| thirty | 4 | skarve-xarray | 44.40 | 18.51 | exact-feature†, terrio†, gdal-feature†, exact-raster† |
| thirty | 4 | skarve-dask | 61.86 | 18.51 | exact-feature†, terrio†, gdal-feature†, exact-raster†, gdal-raster |
| drive | 4 | skarve-xarray | 49.70 | 34.14 | gdal-feature†, terrio†, exact-feature†, exact-raster |
| drive | 4 | skarve-dask | 58.74 | 34.14 | gdal-feature†, terrio†, exact-feature†, exact-raster† |
| retail | 4 | skarve-xarray | 163.86 | 49.52 | terrio†, exact-raster†, gdal-feature†, gdal-raster |
| retail | 4 | skarve-dask | 207.91 | 49.52 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |

### Zarr v2 · tuned HTTP · [zarr-http-v2](data/rc/measured/zarr-http-v2)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 171.49 | 74.44 | terrio† |
| three | 4 | skarve-xarray | 377.90 | 74.44 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 437.68 | 74.44 | terrio†, exact-feature†, gdal-feature†, xarray-feature, dask-feature |
| thirty | 4 | skarve-xarray | 602.03 | 491.56 | exact-feature†, xarray-feature |
| thirty | 4 | skarve-dask | 890.89 | 491.56 | exact-feature†, xarray-feature†, gdal-feature†, dask-feature† |

### Zarr v3 · tuned HTTP · [zarr-http-v3](data/rc/measured/zarr-http-v3)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 207.25 | 77.90 | terrio† |
| three | 4 | skarve-xarray | 433.53 | 77.90 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 541.88 | 77.90 | terrio†, exact-feature†, gdal-feature†, dask-feature, xarray-feature |
| thirty | 4 | skarve-xarray | 669.17 | 471.94 | exact-feature†, xarray-feature, gdal-feature |
| thirty | 4 | skarve-dask | 909.93 | 471.94 | exact-feature†, xarray-feature†, gdal-feature†, dask-feature† |

### Sharded Zarr v3 · tuned HTTP · [zarr-http-shard](data/rc/measured/zarr-http-shard)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 201.52 | 95.25 | terrio† |
| three | 4 | skarve-xarray | 357.50 | 95.25 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 376.35 | 95.25 | terrio†, exact-feature†, gdal-feature† |
| thirty | 4 | Direct | 202.84 | 152.62 | terrio† |
| thirty | 4 | skarve-xarray | 505.06 | 152.62 | terrio†, gdal-feature†, exact-feature†, xarray-feature |
| thirty | 4 | skarve-dask | 508.25 | 152.62 | terrio†, gdal-feature†, exact-feature†, xarray-feature |

### Sharded Zarr v3 · default HTTP · [zarr-default-shard](data/rc/measured/zarr-default-shard)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 196.58 | 95.20 | terrio† |
| three | 4 | skarve-xarray | 336.02 | 95.20 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 356.23 | 95.20 | terrio†, exact-feature†, gdal-feature† |
| thirty | 4 | Direct | 207.52 | 148.36 | terrio† |
| thirty | 4 | skarve-xarray | 486.54 | 148.36 | terrio† |
| thirty | 4 | skarve-dask | 506.31 | 148.36 | terrio†, xarray-feature |

### Build plus measured file sessions · [sessions](data/rc/measured/sessions)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 2,282.14 | 545.24 | prefix-map (P)†, terrio†, gdal-feature†, gdal-feature-rows†, cogzilla†, exact-feature†, prefix-direct†, geos-grid† |
| three | 1 | SKV | 702.48 | 545.24 | prefix-map (P)† |
| three | 4 | Direct | 2,611.21 | 539.29 | prefix-map (P)†, terrio†, geos-grid†, prefix-direct†, exact-feature†, gdal-feature†, gdal-feature-rows†, cogzilla†, exact-raster |
| three | 4 | SKV | 658.21 | 539.29 | prefix-map (P)† |
| thirty | 1 | Direct | 2,075.92 | 409.77 | prefix-map (P)†, terrio†, geos-grid†, gdal-feature†, exact-feature†, gdal-feature-rows†, prefix-direct†, cogzilla, exact-raster† |
| thirty | 1 | SKV | 675.63 | 409.77 | prefix-map (P)† |
| thirty | 4 | Direct | 2,597.37 | 344.34 | prefix-map (P)†, gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, terrio†, prefix-direct†, geos-grid†, cogzilla† |
| thirty | 4 | SKV | 614.60 | 344.34 | prefix-map (P)† |
| drive | 1 | Direct | 1,869.97 | 399.93 | prefix-map (P)†, exact-feature†, prefix-direct†, gdal-feature-rows†, gdal-feature†, geos-grid†, terrio†, exact-raster |
| drive | 1 | SKV | 849.33 | 399.93 | prefix-map (P)† |
| drive | 4 | Direct | 2,141.31 | 302.71 | prefix-map (P)†, geos-grid†, prefix-direct†, exact-raster†, gdal-feature†, terrio†, exact-feature†, gdal-feature-rows†, gdal-raster†, cogzilla |
| drive | 4 | SKV | 651.62 | 302.71 | prefix-map (P)† |
| retail | 1 | Direct | 1,732.23 | 458.04 | prefix-map (P)†, terrio† |
| retail | 1 | SKV | 1,127.22 | 458.04 | prefix-map (P)† |
| retail | 4 | Direct | 1,187.55 | 382.51 | prefix-map (P)†, geos-grid†, terrio† |
| retail | 4 | SKV | 834.82 | 382.51 | prefix-map (P)† |
| visit | 1 | Direct | 2,533.98 | 600.18 | prefix-map (P)†, terrio†, cogzilla†, geos-grid†, gdal-feature†, gdal-feature-rows†, prefix-direct†, exact-feature† |
| visit | 1 | SKV | 714.79 | 600.18 | prefix-map (P)† |
| visit | 4 | Direct | 2,665.17 | 451.03 | prefix-map (P)†, exact-feature†, cogzilla†, gdal-feature-rows†, terrio†, gdal-feature†, prefix-direct†, geos-grid†, exact-raster† |
| visit | 4 | SKV | 604.85 | 451.03 | prefix-map (P)† |

### Native commands with polygon output · [features-cli](data/rc/public/commands/measured/features-cli)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 1 | Direct | 63.94 | 57.34 | terrio-cli† |
| thirty | 4 | Direct | 63.89 | 47.31 | terrio-cli†, gdal-feature†, cpp-feature†, cpp-parallel-small† |

### Later replication on a fresh public runner · [temporal](data/rc/public/temporal/measured/temporal)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 22.43 | 9.77 | terrio†, gdal-feature†, exact-feature†, cogzilla†, exact-raster† |
| three | 1 | Direct | 22.60 | 9.29 | terrio†, gdal-feature†, exact-feature†, cogzilla† |
| thirty | 4 | Direct | 76.56 | 23.89 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr†, cogzilla†, gdal-raster† |
| thirty | 1 | Direct | 76.07 | 33.84 | terrio†, exact-feature†, gdal-feature†, exact-raster†, exactextractr†, cogzilla† |
| drive | 4 | Direct | 80.78 | 33.31 | exact-raster†, terrio†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster† |
| drive | 1 | Direct | 81.01 | 48.22 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr |
| admin | 1 | Direct | 45.06 | 31.27 | gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 47.04 | 31.27 | gdal-feature†, gdal-raster†, exact-raster |
| boxes | 1 | Direct | 75.29 | 64.82 | gdal-feature† |
| retail | 4 | Direct | 83.89 | 49.57 | terrio† |
| retail | 1 | Direct | 132.37 | 90.12 | terrio†, exact-raster†, gdal-feature |
| hex | 4 | Direct | 160.12 | 55.63 | terrio† |
| hex | 1 | Direct | 141.81 | 114.04 | terrio† |

### Moments, class composition and weighted statistics · [higher](data/rc/public/metrics/measured/higher)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| moments_three | 1 | Direct | 28.98 | 11.29 | terrio†, gdal-feature†, exact-feature†, exactextractr |
| moments_three | 4 | Direct | 28.97 | 12.16 | terrio†, exact-feature†, gdal-feature†, exact-raster†, exactextractr |
| moments_thirty | 1 | Direct | 94.84 | 37.72 | terrio†, gdal-feature†, exact-feature†, exactextractr†, exact-raster†, gdal-raster |
| moments_thirty | 4 | Direct | 96.59 | 27.74 | gdal-feature†, terrio†, exact-feature†, exact-raster†, exactextractr†, gdal-raster† |
| moments_retail | 1 | Direct | 131.20 | 85.04 | terrio†, gdal-feature†, exact-raster† |
| moments_retail | 4 | Direct | 82.48 | 45.93 | terrio† |
| moments_drive | 1 | Direct | 100.17 | 53.32 | gdal-feature†, exact-feature†, terrio†, exact-raster†, exactextractr†, gdal-raster |
| moments_drive | 4 | Direct | 101.58 | 38.65 | exact-raster†, gdal-feature†, terrio†, exact-feature†, exactextractr†, gdal-raster† |
| moments_admin | 1 | Direct | 52.69 | 35.41 | gdal-raster†, gdal-feature† |
| moments_admin | 1 | SKV | 55.16 | 35.41 | gdal-raster†, gdal-feature† |
| weighted_boxes | 1 | Direct | 121.63 | 102.98 | gdal-feature† |

### Four co-registered rasters together · [bundle](data/rc/public/changing/measured/bundle)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| grid_boxes | 1 | Direct | 245.63 | 207.91 | terrio-reducer†, terrio† |
| grid_boxes | 4 | Direct | 135.21 | 103.52 | terrio†, terrio-reducer |

### New rasters arriving on the same grid · [arrivals](data/rc/public/changing/measured/arrivals)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| grid_admin | 1 | Direct | 376.09 | 320.63 | terrio-reducer† |
| grid_admin | 4 | Direct | 212.00 | 152.74 | terrio-reducer† |
| grid_boxes | 1 | Direct | 287.47 | 212.91 | terrio-reducer†, gdal-feature† |
| grid_boxes | 4 | Direct | 156.90 | 132.10 | terrio-reducer† |

### Package defaults on additional geographic grids · [default-geo](data/rc/public/defaults/measured/default-geo)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| drive | 4 | Direct | 89.18 | 52.30 | terrio†, cogzilla†, gdal-feature†, exact-feature† |
| coast | 4 | Direct | 4.53 | 4.45 | terrio |
| coast | 4 | SKV | 4.63 | 4.45 | terrio |
| hex | 4 | Direct | 167.67 | 62.27 | terrio† |

### Converting the original TIFF · [tiles](data/rc/public/tiles/measured/tiles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 19.82 | 2.52 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-feature†, gdal-feature†, exact-raster-cog (P)†, cogzilla†, exact-raster† |
| three | 1 | Direct | 19.78 | 2.00 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 1 | SKV | 2.28 | 2.00 | terrio-cog (P)† |
| three | 1 | skarve-cog | 2.20 | 2.00 | terrio-cog (P)† |
| thirty | 4 | Direct | 67.35 | 8.93 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, gdal-feature†, exact-feature†, exact-raster†, terrio†, cogzilla-cog (P)†, cogzilla†, gdal-raster-cog (P)†, gdal-raster† |
| thirty | 1 | Direct | 66.87 | 9.60 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-cog (P)†, cogzilla† |
| drive | 4 | Direct | 71.64 | 20.60 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, exact-raster†, terrio†, gdal-feature†, gdal-raster-cog (P)†, cogzilla-cog (P)†, exact-feature†, gdal-raster†, cogzilla |
| drive | 1 | Direct | 69.61 | 21.35 | exact-feature-cog (P)†, gdal-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, gdal-feature†, exact-raster†, exact-feature†, cogzilla-cog (P)†, terrio†, gdal-raster-cog (P)† |
| retail | 4 | Direct | 56.48 | 26.67 | terrio-cog (P)†, terrio† |
| retail | 4 | skarve-cog | 28.16 | 26.67 | terrio-cog (P) |
| retail | 1 | Direct | 91.08 | 59.77 | terrio†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-raster-cog (P)†, exact-feature-cog (P)†, gdal-feature |
| hex | 4 | Direct | 103.07 | 35.94 | terrio-cog (P)†, terrio† |
| hex | 1 | Direct | 94.84 | 73.61 | terrio†, terrio-cog (P)† |
| admin | 1 | Direct | 41.78 | 27.88 | gdal-raster†, gdal-feature†, gdal-raster-cog (P)†, gdal-feature-cog (P)†, exact-raster, exact-raster-cog (P) |
| admin | 1 | SKV | 43.92 | 27.88 | gdal-raster†, gdal-feature†, gdal-raster-cog (P)†, gdal-feature-cog (P)†, exact-raster†, exact-raster-cog (P)†, exact-feature-cog (P), exact-feature |
| admin | 1 | skarve-cog | 41.05 | 27.88 | gdal-raster†, gdal-feature†, gdal-raster-cog (P)†, gdal-feature-cog (P)†, exact-raster, exact-raster-cog (P) |
| boxes | 1 | Direct | 53.52 | 34.04 | gdal-feature-cog (P)†, gdal-feature† |
| boxes | 1 | SKV | 37.54 | 34.04 | gdal-feature-cog (P)† |
| boxes | 1 | skarve-cog | 41.84 | 34.04 | gdal-feature-cog (P)† |

### Starting from an existing COG · [owned](data/rc/public/tiles/measured/owned)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 2.16 | 1.98 | terrio |
| three | 1 | SKV | 2.26 | 1.98 | terrio† |
| admin | 1 | Direct | 41.20 | 28.08 | gdal-raster†, gdal-feature†, exact-raster |
| admin | 1 | SKV | 43.63 | 28.08 | gdal-raster†, gdal-feature†, exact-raster† |
| boxes | 1 | Direct | 40.89 | 33.90 | gdal-feature† |
| boxes | 1 | SKV | 37.38 | 33.90 | gdal-feature† |

### Four lower weighted percentiles · [percentiles](data/rc/public/metrics/measured/percentiles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| ranks_three | 1 | Direct | 28.97 | 12.35 | geos-cdf†, gdal-feature-pixels†, exact-feature-pixels†, gdal-feature-shares†, exact-feature-shares†, terra-latest-grid-cdf†, exactextractr-cdf† |
| ranks_three | 4 | Direct | 29.13 | 12.63 | geos-cdf†, exact-feature-pixels†, gdal-feature-pixels†, gdal-feature-shares†, exact-feature-shares†, exact-raster-shares, exact-raster-pixels†, terra-latest-grid-cdf, exactextractr-cdf† |
| ranks_thirty | 1 | Direct | 95.67 | 55.43 | geos-cdf†, exact-feature-pixels†, gdal-feature-pixels†, exact-raster-pixels†, exactextractr-cdf, exact-feature-shares†, gdal-feature-shares†, exact-raster-shares† |
| ranks_thirty | 4 | Direct | 97.50 | 38.34 | geos-cdf†, exact-feature-pixels†, exact-raster-pixels†, gdal-feature-pixels†, exact-feature-shares†, exact-raster-shares†, exactextractr-cdf, gdal-feature-shares†, gdal-raster-pixels† |
| ranks_drive | 1 | Direct | 102.26 | 60.01 | geos-cdf†, exact-feature-shares†, exact-feature-pixels†, exact-raster-pixels†, gdal-feature-pixels†, gdal-feature-shares†, exact-raster-shares†, exactextractr-cdf |
| ranks_drive | 4 | Direct | 103.52 | 30.51 | geos-cdf†, exact-raster-pixels†, exact-raster-shares†, gdal-feature-pixels†, exact-feature-pixels†, exact-feature-shares†, gdal-feature-shares†, gdal-raster-pixels†, exactextractr-cdf†, gdal-raster-shares† |
| ranks_retail | 4 | Direct | 88.25 | 69.08 | geos-cdf† |
| ranks_hex | 4 | Direct | 175.09 | 151.87 | geos-cdf† |
| ranks_admin | 1 | Direct | 55.49 | 35.35 | geos-cdf† |
| ranks_admin | 1 | SKV | 57.57 | 35.35 | geos-cdf† |
| ranks_admin | 4 | Direct | 34.90 | 18.07 | geos-cdf† |
| ranks_admin | 4 | SKV | 30.62 | 18.07 | geos-cdf† |

### In-memory population sums · [decoded](data/rc/public/decoded/measured/decoded)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | skarve-array | 1.73 | 0.08 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 1 | skarve-array-frame | 2.05 | 0.08 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 1 | skarve-array-xr | 2.62 | 0.08 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 4 | skarve-array | 1.81 | 0.08 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-raster-array†, exact-feature-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 4 | skarve-array-frame | 2.04 | 0.08 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-raster-array†, exact-feature-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 4 | skarve-array-xr | 2.70 | 0.08 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-raster-array†, exact-feature-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| thirty | 1 | skarve-array | 2.79 | 0.87 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 1 | skarve-array-frame | 3.24 | 0.87 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 1 | skarve-array-xr | 3.74 | 0.87 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 4 | skarve-array | 3.07 | 0.87 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 4 | skarve-array-frame | 3.35 | 0.87 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 4 | skarve-array-xr | 3.89 | 0.87 | burnscars†, controlledburn-rs†, exactcover† |
| drive | 1 | skarve-array | 7.01 | 2.28 | exactcover†, controlledburn-rs†, burnscars† |
| drive | 1 | skarve-array-frame | 7.68 | 2.28 | exactcover†, controlledburn-rs†, burnscars† |
| drive | 1 | skarve-array-xr | 7.88 | 2.28 | exactcover†, controlledburn-rs†, burnscars† |
| drive | 4 | skarve-array | 7.11 | 1.17 | exactcover†, burnscars†, controlledburn-rs† |
| drive | 4 | skarve-array-frame | 7.79 | 1.17 | exactcover†, burnscars†, controlledburn-rs† |
| drive | 4 | skarve-array-xr | 7.92 | 1.17 | exactcover†, burnscars†, controlledburn-rs† |
| retail | 1 | skarve-array | 13.94 | 7.89 | controlledburn-rs†, exactcover†, burnscars† |
| retail | 1 | skarve-array-frame | 15.58 | 7.89 | controlledburn-rs†, exactcover†, burnscars† |
| retail | 1 | skarve-array-xr | 14.87 | 7.89 | controlledburn-rs†, exactcover†, burnscars† |
| retail | 4 | skarve-array | 10.87 | 3.05 | exactcover†, burnscars†, controlledburn-rs† |
| retail | 4 | skarve-array-frame | 12.45 | 3.05 | exactcover†, burnscars†, controlledburn-rs† |
| retail | 4 | skarve-array-xr | 11.61 | 3.05 | exactcover†, burnscars†, controlledburn-rs† |
| hex | 1 | skarve-array | 20.84 | 14.81 | exactcover† |
| hex | 1 | skarve-array-frame | 22.52 | 14.81 | exactcover† |
| hex | 1 | skarve-array-xr | 21.77 | 14.81 | exactcover† |
| hex | 4 | skarve-array | 12.30 | 6.12 | exactcover† |
| hex | 4 | skarve-array-frame | 14.04 | 6.12 | exactcover†, controlledburn-rs, burnscars |
| hex | 4 | skarve-array-xr | 13.36 | 6.12 | exactcover† |
| admin | 1 | skarve-array | 38.11 | 6.13 | controlledburn-rs†, burnscars†, exactcover†, gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows†, terra-latest-grid†, exact-raster, exact-raster-array |
| admin | 1 | skarve-array-frame | 42.43 | 6.13 | controlledburn-rs†, burnscars†, exactcover†, gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows†, terra-latest-grid†, exact-raster†, exact-raster-array†, exact-feature-array†, exact-feature |
| admin | 1 | skarve-array-xr | 39.01 | 6.13 | controlledburn-rs†, burnscars†, exactcover†, gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows†, terra-latest-grid†, exact-raster†, exact-raster-array, exact-feature-array |
| admin | 4 | skarve-array | 21.77 | 3.06 | burnscars†, controlledburn-rs†, exactcover† |
| admin | 4 | skarve-array-frame | 29.90 | 3.06 | burnscars†, controlledburn-rs†, exactcover†, gdal-feature†, gdal-raster†, gdal-feature-rows |
| admin | 4 | skarve-array-xr | 22.98 | 3.06 | burnscars†, controlledburn-rs†, exactcover† |
| boxes | 1 | skarve-array | 30.18 | 12.87 | exactcover†, gdal-feature† |
| boxes | 1 | skarve-array-frame | 32.92 | 12.87 | exactcover†, gdal-feature† |
| boxes | 1 | skarve-array-xr | 30.91 | 12.87 | exactcover†, gdal-feature† |
| boxes | 4 | skarve-array | 17.33 | 5.67 | exactcover† |
| boxes | 4 | skarve-array-frame | 20.16 | 5.67 | exactcover† |
| boxes | 4 | skarve-array-xr | 18.12 | 5.67 | exactcover† |

### In-memory five-statistic requests · [decoded-five](data/rc/public/decoded/measured/decoded-five)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| coast | 1 | skarve-array | 2.59 | 2.56 | gdal-feature |
| coast | 1 | skarve-array-frame | 3.03 | 2.56 | gdal-feature†, gdal-raster†, terrio, exact-raster-array, gdal-feature-rows, exact-feature-array, gdal-raster-rows, exact-raster |
| coast | 1 | skarve-array-xr | 3.57 | 2.56 | gdal-feature†, gdal-raster†, terrio†, exact-raster-array†, gdal-feature-rows†, exact-feature-array†, gdal-raster-rows†, exact-raster†, exact-feature† |
| coast | 4 | skarve-array | 2.95 | 2.31 | terrio†, gdal-feature, gdal-raster, exact-raster-array, gdal-feature-rows, exact-feature-array |
| coast | 4 | skarve-array-frame | 3.38 | 2.31 | terrio†, gdal-feature†, gdal-raster†, exact-raster-array†, gdal-feature-rows†, exact-feature-array†, gdal-raster-rows†, exact-raster, exact-feature† |
| coast | 4 | skarve-array-xr | 3.77 | 2.31 | terrio†, gdal-feature†, gdal-raster†, exact-raster-array†, gdal-feature-rows†, exact-feature-array†, gdal-raster-rows†, exact-raster†, exact-feature† |

### R raster and stars on decoded catchments · [decoded-r](data/rc/public/decoded/measured/decoded-r)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | skarve-array | 2.18 | 0.49 | terrio†, exact-feature†, gdal-feature† |

### Build and query a COG, prefix or SKV from TIFF · [repeat-tiles](data/rc/public/formats/measured/repeat-tiles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 682.00 | 143.96 | prefix-map (P)†, terrio-cog (P)†, cogzilla-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio†, gdal-feature-rows†, prefix-direct†, exact-feature†, gdal-feature†, geos-grid†, cogzilla†, exact-raster-cog (P)†, exact-raster† |
| three | 4 | SKV | 286.67 | 143.96 | prefix-map (P)†, terrio-cog (P)†, cogzilla-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio |
| thirty | 4 | Direct | 9,536.55 | 392.49 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, gdal-feature†, gdal-feature-rows†, exact-feature†, exact-raster†, prefix-direct†, terrio†, geos-grid†, cogzilla†, gdal-raster-cog (P)†, gdal-raster† |
| thirty | 4 | SKV | 798.72 | 392.49 | prefix-map (P)† |
| thirty | 4 | skarve-cog | 589.75 | 392.49 | prefix-map (P)† |
| drive | 4 | Direct | 1,265.51 | 147.56 | prefix-map (P)†, gdal-feature-cog (P)†, geos-grid†, exact-feature-cog (P)†, prefix-direct†, terrio-cog (P)†, exact-raster†, exact-raster-cog (P)†, gdal-feature†, gdal-feature-rows†, terrio†, exact-feature†, cogzilla-cog (P)†, gdal-raster†, gdal-raster-cog (P)† |
| drive | 4 | SKV | 411.92 | 147.56 | prefix-map (P)† |
| drive | 4 | skarve-cog | 248.38 | 147.56 | prefix-map (P)† |
| retail | 4 | Direct | 752.67 | 200.72 | prefix-map (P)†, terrio-cog (P)†, terrio†, geos-grid†, prefix-direct |
| retail | 4 | SKV | 542.89 | 200.72 | prefix-map (P)†, terrio-cog (P)†, terrio† |
| retail | 4 | skarve-cog | 381.86 | 200.72 | prefix-map (P)† |
| visit | 4 | Direct | 1,193.60 | 187.41 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-feature†, gdal-feature-rows†, prefix-direct†, gdal-feature†, cogzilla†, geos-grid†, exact-raster-cog (P)†, exact-raster† |
| visit | 4 | SKV | 312.42 | 187.41 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)† |

### Build and query a prefix or SKV from existing COG · [repeat-owned](data/rc/public/formats/measured/repeat-owned)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | SKV | 222.80 | 70.72 | terrio†, exact-feature†, gdal-feature-rows†, gdal-feature†, geos-grid†, prefix-direct†, cogzilla†, prefix-map (P)† |
| thirty | 4 | Direct | 706.62 | 383.29 | prefix-map (P)† |
| thirty | 4 | SKV | 717.00 | 383.29 | prefix-map (P)† |
| drive | 4 | Direct | 204.18 | 145.66 | prefix-map (P)† |
| drive | 4 | SKV | 362.63 | 145.66 | prefix-map (P)†, geos-grid†, prefix-direct†, exact-feature, gdal-feature, gdal-feature-rows |
| retail | 4 | Direct | 349.99 | 202.07 | prefix-map (P)† |
| retail | 4 | SKV | 486.59 | 202.07 | prefix-map (P)†, terrio† |
| visit | 4 | SKV | 264.49 | 114.04 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, geos-grid†, prefix-direct†, cogzilla†, prefix-map (P)† |

### CPU scaling with 1 to 256 stores · [nested-63efb72](data/rc/public/tiles/measured/nested-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| stores_1 | 1 | Direct | 22.04 | 1.99 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-feature†, gdal-feature† |
| stores_1 | 1 | SKV | 2.24 | 1.99 | terrio-cog (P) |
| stores_1 | 1 | skarve-cog | 2.18 | 1.99 | terrio-cog (P) |
| stores_1 | 2 | Direct | 21.57 | 2.68 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-feature†, gdal-feature†, exact-raster-cog (P) |
| stores_1 | 4 | Direct | 21.62 | 2.68 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, exact-raster† |
| stores_2 | 1 | Direct | 35.97 | 2.79 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-feature†, gdal-feature†, exact-raster-cog (P)†, exact-raster |
| stores_2 | 1 | SKV | 2.84 | 2.79 | terrio-cog (P) |
| stores_2 | 1 | skarve-cog | 2.95 | 2.79 | terrio-cog (P) |
| stores_2 | 2 | Direct | 35.29 | 3.45 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, exact-raster† |
| stores_2 | 4 | Direct | 34.79 | 3.68 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, cogzilla†, exact-raster†, gdal-feature†, exact-feature†, gdal-raster-cog (P) |
| stores_4 | 1 | Direct | 36.12 | 3.27 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-feature†, gdal-feature†, exact-raster-cog (P)†, exact-raster |
| stores_4 | 2 | Direct | 35.88 | 4.00 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, exact-raster† |
| stores_4 | 4 | Direct | 35.26 | 4.02 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, cogzilla†, exact-feature†, gdal-feature†, gdal-raster-cog (P) |
| stores_8 | 1 | Direct | 56.08 | 6.43 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, terrio†, exact-raster-cog (P)†, cogzilla†, exact-feature†, gdal-feature†, exact-raster† |
| stores_8 | 2 | Direct | 56.62 | 6.78 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, exact-raster†, cogzilla†, exact-feature†, gdal-feature†, gdal-raster-cog (P) |
| stores_8 | 4 | Direct | 57.12 | 6.10 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, cogzilla†, gdal-raster-cog (P)†, exact-feature†, gdal-feature†, gdal-raster† |
| stores_16 | 1 | Direct | 80.24 | 10.59 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, terrio†, exact-raster-cog (P)†, exact-raster†, cogzilla†, exact-feature†, gdal-feature†, gdal-raster-cog (P)†, gdal-raster |
| stores_16 | 2 | Direct | 81.20 | 11.50 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, gdal-feature†, exact-feature†, cogzilla†, gdal-raster-cog (P)†, gdal-raster† |
| stores_16 | 4 | Direct | 81.79 | 10.89 | gdal-feature-cog (P)†, terrio-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, cogzilla-cog (P)†, exact-raster†, terrio†, gdal-raster-cog (P)†, gdal-raster†, gdal-feature†, exact-feature†, cogzilla† |
| stores_32 | 1 | Direct | 79.98 | 16.48 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, exact-raster†, exact-feature†, gdal-feature†, cogzilla†, gdal-raster-cog (P)†, gdal-raster |
| stores_32 | 2 | Direct | 81.66 | 17.27 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster†, gdal-feature†, exact-feature†, cogzilla†, gdal-raster-cog (P)†, gdal-raster† |
| stores_32 | 4 | Direct | 81.45 | 12.93 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, cogzilla-cog (P)†, gdal-raster-cog (P)†, gdal-raster†, gdal-feature†, exact-feature†, cogzilla† |
| stores_32 | 4 | skarve-cog | 13.38 | 12.93 | terrio-cog (P) |
| stores_64 | 1 | Direct | 82.09 | 25.52 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio†, terrio-cog (P)†, exact-raster-cog (P)†, exact-raster†, cogzilla-cog (P)†, gdal-feature†, exact-feature†, gdal-raster-cog (P)†, cogzilla† |
| stores_64 | 2 | Direct | 83.59 | 27.08 | terrio-cog (P)†, gdal-feature-cog (P)†, terrio†, exact-feature-cog (P)†, exact-raster-cog (P)†, exact-raster†, cogzilla-cog (P)†, gdal-feature†, exact-feature†, gdal-raster-cog (P)†, cogzilla†, gdal-raster† |
| stores_64 | 4 | Direct | 83.58 | 16.32 | terrio-cog (P)†, terrio†, exact-raster-cog (P)†, gdal-feature-cog (P)†, exact-raster†, exact-feature-cog (P)†, gdal-raster-cog (P)†, cogzilla-cog (P)†, gdal-raster†, gdal-feature†, exact-feature†, cogzilla† |
| stores_64 | 4 | SKV | 16.59 | 16.32 | terrio-cog (P) |
| stores_64 | 4 | skarve-cog | 19.71 | 16.32 | terrio-cog (P)† |
| stores_128 | 1 | Direct | 84.87 | 41.26 | gdal-feature-cog (P)†, terrio†, terrio-cog (P)†, exact-raster-cog (P)†, exact-feature-cog (P)†, exact-raster†, gdal-feature†, exact-feature†, gdal-raster-cog (P) |
| stores_128 | 2 | Direct | 56.17 | 33.89 | terrio-cog (P)†, terrio†, gdal-feature-cog (P)†, exact-raster-cog (P)†, exact-raster, exact-feature-cog (P) |
| stores_128 | 4 | Direct | 48.78 | 19.54 | terrio-cog (P)†, terrio†, exact-raster-cog (P)†, exact-raster, gdal-feature-cog (P) |
| stores_128 | 4 | SKV | 20.54 | 19.54 | terrio-cog (P) |
| stores_128 | 4 | skarve-cog | 23.35 | 19.54 | terrio-cog (P)† |
| stores_256 | 1 | Direct | 90.38 | 61.10 | terrio†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-raster-cog (P)†, exact-feature-cog (P)†, exact-raster, gdal-feature |
| stores_256 | 2 | Direct | 61.46 | 46.52 | terrio-cog (P)†, terrio† |
| stores_256 | 4 | Direct | 55.82 | 26.78 | terrio-cog (P)†, terrio† |
| stores_256 | 4 | skarve-cog | 28.62 | 26.78 | terrio-cog (P) |

### New native GeoJSON commands with verified input pages · cold file cache · [page-cold-63efb72](data/rc/public/commands/measured/page-cold-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 80.49 | 59.79 | terrio-cli†, gdal-feature†, cpp-feature†, cpp-parallel-small |

### New native GeoJSON commands with verified input pages · warm file cache · [page-warm-63efb72](data/rc/public/commands/measured/page-warm-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 66.34 | 47.66 | terrio-cli†, gdal-feature†, cpp-feature†, cpp-parallel-small† |
| drive | 4 | Direct | 74.34 | 74.12 | cpp-parallel-small |

### Exactextract with other Python readers · [pip-readers-63efb72](data/rc/public/defaults/measured/pip-readers-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 25.45 | 15.08 | exact-feature†, rio-fiona-feature†, rio-pyogrio-feature†, rio-arrow-feature†, exact-raster |
| thirty | 4 | Direct | 82.64 | 31.51 | exact-feature†, exact-raster†, rio-fiona-feature†, rio-pyogrio-feature†, rio-arrow-feature†, rio-fiona-raster†, rio-pyogrio-raster†, rio-arrow-raster† |
| drive | 4 | Direct | 87.57 | 42.32 | exact-raster†, exact-feature†, rio-fiona-feature |

### Four-way GDAL and exactextract Python reader pools · [batch-readers-63efb72](data/rc/measured/batch-readers-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| drive | 4 | Direct | 119.16 | 58.45 | exact-raster†, terrio†, gdal-feature†, gdal-feature-processes†, exact-feature-processes†, exact-feature†, exact-feature-threads†, gdal-feature-threads†, gdal-raster |
| admin | 4 | Direct | 35.46 | 25.40 | gdal-feature-processes, gdal-raster-processes†, gdal-raster-threads, gdal-feature-threads |
| admin | 4 | SKV | 35.09 | 25.40 | gdal-feature-processes†, gdal-raster-processes†, gdal-raster-threads, gdal-feature-threads (paired only) |
| retail | 4 | Direct | 117.19 | 88.96 | terrio† |
| hex | 4 | Direct | 217.46 | 122.33 | terrio† |

### Time through each of 25 individual responses · [response-63efb72](data/rc/public/geometry/measured/response-63efb72)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| visit | 1 | Direct | 84.08 | 5.89 | prefix-map (P)†, terrio†, terrio-lazy†, cogzilla†, gdal-feature-rows†, exact-feature† |
| visit | 1 | SKV | 20.66 | 5.89 | prefix-map (P)† |
| visit | 1 | skarve-memory | 294.75 | 5.89 | prefix-map (P)†, terrio†, terrio-lazy†, cogzilla†, gdal-feature-rows†, exact-feature†, exact-raster†, prefix-ram† |
| visit | 4 | Direct | 83.58 | 5.82 | prefix-map (P)†, terrio†, terrio-lazy†, cogzilla†, exact-feature†, gdal-feature-rows†, prefix-ram† |
| visit | 4 | SKV | 20.57 | 5.82 | prefix-map (P)† |
| visit | 4 | skarve-memory | 145.22 | 5.82 | prefix-map (P)†, terrio†, terrio-lazy†, cogzilla†, exact-feature†, gdal-feature-rows†, prefix-ram† |
| return | 1 | Direct | 26.75 | 5.71 | prefix-map (P)†, terrio-lazy†, gdal-feature-rows†, exact-feature†, cogzilla† |
| return | 1 | SKV | 15.93 | 5.71 | prefix-map (P)†, terrio-lazy† |
| return | 1 | skarve-memory | 295.31 | 5.71 | prefix-map (P)†, terrio-lazy†, gdal-feature-rows†, exact-feature†, cogzilla†, terrio†, exact-raster†, prefix-ram† |
| return | 4 | Direct | 26.56 | 5.68 | prefix-map (P)†, terrio-lazy†, gdal-feature-rows†, terrio†, exact-feature†, cogzilla† |
| return | 4 | SKV | 15.97 | 5.68 | prefix-map (P)†, terrio-lazy† |
| return | 4 | skarve-memory | 144.06 | 5.68 | prefix-map (P)†, terrio-lazy†, gdal-feature-rows†, terrio†, exact-feature†, cogzilla†, prefix-ram† |

### Full public replication · [gha-52049175449-160935885399](https://github.com/FlorentCf/skarve/actions/runs/52049175449/job/160935885399)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 21.91 | 9.38 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster† |
| three | 1 | Direct | 21.99 | 8.84 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| thirty | 4 | Direct | 74.71 | 22.93 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr†, cogzilla†, gdal-raster† |
| thirty | 1 | Direct | 72.67 | 33.78 | terrio†, exact-feature†, gdal-feature†, exactextractr†, exact-raster†, cogzilla† |
| drive | 4 | Direct | 78.24 | 32.09 | exact-raster†, terrio†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster† |
| drive | 1 | Direct | 76.99 | 47.33 | gdal-feature†, exact-feature†, terrio†, exact-raster†, exactextractr |
| admin | 1 | Direct | 44.74 | 30.74 | gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 46.50 | 30.74 | gdal-feature†, gdal-raster†, exact-raster |
| boxes | 1 | Direct | 57.41 | 49.16 | gdal-feature† |
| retail | 4 | Direct | 62.99 | 36.08 | terrio† |
| retail | 1 | Direct | 99.49 | 67.47 | terrio†, exact-raster†, gdal-feature† |
| hex | 4 | Direct | 120.37 | 43.97 | terrio† |
| hex | 1 | Direct | 107.05 | 88.09 | terrio† |

### Full public replication · [gha-52049175449-160935885652](https://github.com/FlorentCf/skarve/actions/runs/52049175449/job/160935885652)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 21.74 | 10.00 | terrio†, exact-feature†, gdal-feature†, cogzilla†, exact-raster† |
| three | 1 | Direct | 21.77 | 8.76 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| thirty | 4 | Direct | 73.98 | 22.76 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr†, cogzilla†, gdal-raster† |
| thirty | 1 | Direct | 72.28 | 32.98 | terrio†, exact-feature†, gdal-feature†, exactextractr†, exact-raster†, cogzilla† |
| drive | 4 | Direct | 77.96 | 31.63 | exact-raster†, terrio†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster†, cogzilla |
| drive | 1 | Direct | 76.81 | 46.53 | gdal-feature†, exact-feature†, terrio†, exact-raster†, exactextractr |
| admin | 1 | Direct | 44.24 | 30.41 | gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 46.09 | 30.41 | gdal-feature†, gdal-raster†, exact-raster |
| boxes | 1 | Direct | 57.99 | 48.59 | gdal-feature† |
| retail | 4 | Direct | 65.71 | 35.86 | terrio† |
| retail | 1 | Direct | 99.35 | 67.64 | terrio†, exact-raster†, gdal-feature |
| hex | 4 | Direct | 120.48 | 43.86 | terrio† |
| hex | 1 | Direct | 106.62 | 86.96 | terrio† |

### Lossless COG conversion on other hosts · [gha-52079575036-161032878672](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878672)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 20.86 | 2.16 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, cogzilla†, exact-raster |
| three | 4 | SKV | 2.25 | 2.16 | terrio-cog (P) |
| three | 1 | Direct | 20.73 | 1.70 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 1 | SKV | 2.04 | 1.70 | terrio-cog (P)† |
| three | 1 | skarve-cog | 1.90 | 1.70 | terrio-cog (P) |
| thirty | 4 | Direct | 67.91 | 7.94 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, gdal-feature†, exact-feature†, exact-raster†, cogzilla-cog (P)†, terrio†, gdal-raster-cog (P)†, cogzilla†, gdal-raster† |
| thirty | 1 | Direct | 65.86 | 8.68 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, gdal-raster-cog (P)†, cogzilla†, exact-raster† |
| drive | 4 | Direct | 72.24 | 22.02 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, exact-raster†, terrio†, cogzilla-cog (P)†, gdal-raster-cog (P)†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla |
| drive | 1 | Direct | 71.10 | 21.97 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, cogzilla-cog (P)†, gdal-feature†, exact-feature†, terrio†, gdal-raster-cog (P)†, exact-raster, cogzilla |
| retail | 4 | Direct | 58.86 | 29.07 | terrio-cog (P)†, terrio† |
| retail | 1 | Direct | 91.62 | 64.09 | terrio-cog (P)†, gdal-feature-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature-cog (P) |
| hex | 4 | Direct | 110.82 | 38.24 | terrio-cog (P)†, terrio† |
| hex | 1 | Direct | 98.18 | 80.63 | terrio-cog (P)†, terrio† |
| admin | 1 | Direct | 41.10 | 27.53 | gdal-feature-cog (P)†, gdal-feature†, gdal-raster†, gdal-raster-cog (P)†, exact-raster |
| admin | 1 | SKV | 42.83 | 27.53 | gdal-feature-cog (P)†, gdal-feature†, gdal-raster†, gdal-raster-cog (P)†, exact-raster, exact-raster-cog (P) |
| admin | 1 | skarve-cog | 40.51 | 27.53 | gdal-feature-cog (P)†, gdal-feature†, gdal-raster†, gdal-raster-cog (P)† |
| boxes | 1 | Direct | 52.83 | 33.31 | gdal-feature-cog (P)†, gdal-feature† |
| boxes | 1 | SKV | 36.26 | 33.31 | gdal-feature-cog (P)† |
| boxes | 1 | skarve-cog | 39.86 | 33.31 | gdal-feature-cog (P)† |

### Lossless COG conversion on other hosts · [gha-52079575036-161032878860](https://github.com/FlorentCf/skarve/actions/runs/52079575036/job/161032878860)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 20.62 | 2.04 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature†, gdal-feature†, cogzilla†, exact-raster |
| three | 1 | Direct | 20.35 | 1.64 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 1 | SKV | 1.85 | 1.64 | terrio-cog (P)† |
| three | 1 | skarve-cog | 1.76 | 1.64 | terrio-cog (P) |
| thirty | 4 | Direct | 66.51 | 7.90 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, gdal-feature†, exact-feature†, terrio†, cogzilla-cog (P)†, exact-raster†, gdal-raster-cog (P)†, cogzilla†, gdal-raster† |
| thirty | 1 | Direct | 64.42 | 8.50 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-raster-cog (P)†, gdal-feature†, exact-feature†, gdal-raster-cog (P)†, cogzilla†, exact-raster† |
| drive | 4 | Direct | 71.35 | 21.47 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, exact-raster†, cogzilla-cog (P)†, terrio†, gdal-raster-cog (P)†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla |
| drive | 1 | Direct | 69.65 | 21.70 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, cogzilla-cog (P)†, gdal-feature†, exact-feature†, terrio†, gdal-raster-cog (P)†, exact-raster† |
| retail | 4 | Direct | 58.41 | 28.51 | terrio-cog (P)†, terrio† |
| retail | 1 | Direct | 89.59 | 63.07 | terrio-cog (P)†, gdal-feature-cog (P)†, terrio†, exact-raster-cog (P)†, exact-feature-cog (P) |
| hex | 4 | Direct | 109.65 | 37.09 | terrio-cog (P)†, terrio† |
| hex | 1 | Direct | 95.44 | 78.63 | terrio-cog (P)†, terrio† |
| admin | 1 | Direct | 40.10 | 26.75 | gdal-feature†, gdal-feature-cog (P)†, gdal-raster†, gdal-raster-cog (P)†, exact-raster, exact-raster-cog (P) |
| admin | 1 | SKV | 41.81 | 26.75 | gdal-feature†, gdal-feature-cog (P)†, gdal-raster†, gdal-raster-cog (P)†, exact-raster, exact-raster-cog (P) |
| admin | 1 | skarve-cog | 39.42 | 26.75 | gdal-feature†, gdal-feature-cog (P)†, gdal-raster†, gdal-raster-cog (P)† |
| boxes | 1 | Direct | 51.98 | 33.37 | gdal-feature-cog (P)†, gdal-feature† |
| boxes | 1 | SKV | 35.74 | 33.37 | gdal-feature-cog (P)† |
| boxes | 1 | skarve-cog | 38.57 | 33.37 | gdal-feature-cog (P)† |

### Additional sum algorithms · [gha-52071282322-161006476748](https://github.com/FlorentCf/skarve/actions/runs/52071282322/job/161006476748)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 16.57 | 3.53 | prefix-map (P)†, terrio†, geos-grid†, exact-feature†, gdal-feature†, burnscars†, prefix-direct†, exactcover†, controlledburn-rs†, exact-raster |
| three | 1 | Direct | 16.88 | 3.51 | prefix-map (P)†, terrio†, geos-grid†, exact-feature†, gdal-feature†, burnscars†, exactcover†, controlledburn-rs†, prefix-direct† |
| thirty | 4 | Direct | 55.59 | 3.56 | prefix-map (P)†, burnscars†, controlledburn-rs†, gdal-feature†, geos-grid†, exact-feature†, terrio†, exact-raster†, exactcover†, prefix-direct†, gdal-raster† |
| thirty | 4 | SKV | 4.30 | 3.56 | prefix-map (P)† |
| thirty | 1 | Direct | 55.06 | 3.73 | prefix-map (P)†, terrio†, exact-feature†, gdal-feature†, geos-grid†, exactcover†, burnscars†, controlledburn-rs†, prefix-direct†, exact-raster† |
| thirty | 1 | SKV | 4.42 | 3.73 | prefix-map (P)† |
| drive | 4 | Direct | 59.41 | 7.28 | prefix-map (P)†, geos-grid†, exactcover†, burnscars†, controlledburn-rs†, prefix-direct†, exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster† |
| drive | 4 | SKV | 9.87 | 7.28 | prefix-map (P)† |
| drive | 1 | Direct | 58.38 | 7.24 | prefix-map (P)†, exactcover†, gdal-feature†, controlledburn-rs†, burnscars†, prefix-direct†, exact-feature†, terrio†, geos-grid†, exact-raster† |
| drive | 1 | SKV | 10.25 | 7.24 | prefix-map (P)† |
| retail | 4 | Direct | 48.15 | 18.06 | prefix-map (P)†, terrio†, exactcover†, geos-grid†, controlledburn-rs†, burnscars† |
| retail | 4 | SKV | 20.97 | 18.06 | prefix-map (P)† |
| retail | 1 | Direct | 73.59 | 17.94 | prefix-map (P)†, terrio†, geos-grid†, exactcover†, controlledburn-rs†, burnscars†, exact-raster, gdal-feature |
| retail | 1 | SKV | 27.77 | 17.94 | prefix-map (P)† |
| admin | 4 | Direct | 18.59 | 10.80 | geos-grid†, exactcover†, controlledburn-rs†, burnscars† |
| admin | 4 | SKV | 18.59 | 10.80 | geos-grid†, exactcover†, controlledburn-rs†, burnscars† |
| admin | 1 | Direct | 34.42 | 15.63 | burnscars†, controlledburn-rs†, exactcover†, geos-grid†, prefix-map (P)†, gdal-feature†, gdal-raster†, prefix-direct†, exact-raster |
| admin | 1 | SKV | 35.96 | 15.63 | burnscars†, controlledburn-rs†, exactcover†, geos-grid†, prefix-map (P)†, gdal-feature†, gdal-raster†, prefix-direct†, exact-raster, exact-feature |
| hex | 4 | Direct | 88.11 | 32.24 | terrio†, prefix-map (P)†, exactcover†, burnscars†, controlledburn-rs†, geos-grid |
| hex | 1 | Direct | 78.74 | 35.78 | prefix-map (P)†, terrio†, exactcover |
| hex | 1 | SKV | 38.28 | 35.78 | prefix-map (P) |
| boxes | 1 | Direct | 43.89 | 37.64 | gdal-feature†, prefix-map (P) |

### Additional sum algorithms · [gha-52071282322-161006477066](https://github.com/FlorentCf/skarve/actions/runs/52071282322/job/161006477066)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 29.07 | 3.92 | prefix-map (P)†, terrio†, geos-grid†, gdal-feature†, exact-feature†, burnscars†, exactcover†, controlledburn-rs†, prefix-direct†, exact-raster† |
| three | 1 | Direct | 28.95 | 3.90 | prefix-map (P)†, terrio†, geos-grid†, exact-feature†, gdal-feature†, burnscars†, exactcover†, controlledburn-rs†, prefix-direct† |
| thirty | 4 | Direct | 96.16 | 4.15 | prefix-map (P)†, burnscars†, controlledburn-rs†, gdal-feature†, terrio†, exactcover†, exact-feature†, prefix-direct†, exact-raster†, geos-grid†, gdal-raster† |
| thirty | 4 | SKV | 6.07 | 4.15 | prefix-map (P)† |
| thirty | 1 | Direct | 94.07 | 4.20 | prefix-map (P)†, terrio†, exactcover†, burnscars†, controlledburn-rs†, geos-grid†, gdal-feature†, exact-feature†, prefix-direct†, exact-raster†, gdal-raster |
| thirty | 1 | SKV | 5.94 | 4.20 | prefix-map (P)† |
| drive | 4 | Direct | 101.56 | 9.33 | prefix-map (P)†, exactcover†, burnscars†, geos-grid†, controlledburn-rs†, prefix-direct†, exact-raster†, gdal-feature†, terrio†, exact-feature†, gdal-raster† |
| drive | 4 | SKV | 14.22 | 9.33 | prefix-map (P)† |
| drive | 1 | Direct | 99.88 | 9.38 | prefix-map (P)†, exactcover†, controlledburn-rs†, burnscars†, gdal-feature†, prefix-direct†, exact-feature†, exact-raster†, geos-grid†, terrio†, gdal-raster |
| drive | 1 | SKV | 14.55 | 9.38 | prefix-map (P)† |
| retail | 4 | Direct | 82.15 | 24.38 | prefix-map (P)†, terrio†, exactcover†, controlledburn-rs†, burnscars†, geos-grid†, prefix-direct† |
| retail | 4 | SKV | 32.46 | 24.38 | prefix-map (P)† |
| retail | 1 | Direct | 128.77 | 24.76 | prefix-map (P)†, terrio†, exactcover†, controlledburn-rs†, burnscars†, geos-grid†, prefix-direct†, gdal-feature†, exact-raster |
| retail | 1 | SKV | 44.35 | 24.76 | prefix-map (P)† |
| admin | 4 | Direct | 29.47 | 17.29 | geos-grid†, exactcover†, controlledburn-rs†, burnscars† |
| admin | 4 | SKV | 29.06 | 17.29 | geos-grid†, exactcover†, controlledburn-rs†, burnscars† |
| admin | 1 | Direct | 51.78 | 22.41 | burnscars†, controlledburn-rs†, exactcover†, prefix-map (P)†, geos-grid†, prefix-direct†, gdal-raster†, gdal-feature† |
| admin | 1 | SKV | 54.31 | 22.41 | burnscars†, controlledburn-rs†, exactcover†, prefix-map (P)†, geos-grid†, prefix-direct†, gdal-raster†, gdal-feature† |
| hex | 4 | Direct | 153.53 | 50.04 | prefix-map (P)†, terrio†, exactcover†, burnscars†, controlledburn-rs†, prefix-direct†, geos-grid† |
| hex | 1 | Direct | 137.77 | 49.62 | prefix-map (P)†, terrio†, exactcover†, controlledburn-rs†, burnscars†, prefix-direct |
| hex | 1 | SKV | 61.11 | 49.62 | prefix-map (P)† |
| boxes | 1 | Direct | 73.64 | 58.55 | prefix-map (P)†, gdal-feature† |

### Native command replicas · [gha-52083187143-161044508229](https://github.com/FlorentCf/skarve/actions/runs/52083187143/job/161044508229)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 68.33 | 55.24 | gdal-feature†, cpp-feature†, cpp-parallel-small†, cpp-raster, cpp-parallel |
| drive | 4 | Direct | 73.57 | 64.44 | cpp-parallel-small†, cpp-raster, cpp-parallel |

### Native command replicas · [gha-52083187143-161044508512](https://github.com/FlorentCf/skarve/actions/runs/52083187143/job/161044508512)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 89.59 | 65.40 | gdal-feature†, cpp-feature†, cpp-parallel-small†, cpp-raster†, cpp-parallel† |
| thirty | 1 | Direct | 89.09 | 80.78 | gdal-feature†, cpp-feature, cpp-parallel-small |
| drive | 4 | Direct | 95.54 | 75.71 | cpp-parallel-small†, cpp-raster†, cpp-parallel†, gdal-feature†, cpp-feature |
| drive | 1 | Direct | 94.87 | 85.46 | gdal-feature†, cpp-feature†, cpp-parallel-small |

### Native GeoJSON replications · [gha-52081747833-161039950897](https://github.com/FlorentCf/skarve/actions/runs/52081747833/job/161039950897)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 56.38 | 41.61 | terrio-cli†, gdal-feature†, cpp-feature, cpp-parallel-small (paired only) |
| thirty | 1 | Direct | 56.30 | 51.35 | terrio-cli† |

### Native GeoJSON replications · [gha-52081747833-161039951436](https://github.com/FlorentCf/skarve/actions/runs/52081747833/job/161039951436)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 68.18 | 45.64 | terrio-cli†, gdal-feature†, cpp-feature†, cpp-parallel-small†, cpp-parallel, cpp-raster |
| thirty | 1 | Direct | 67.36 | 56.58 | terrio-cli† |
| drive | 4 | Direct | 77.45 | 74.50 | cpp-parallel-small |

### Brussels population replications · [gha-52065660922-160988561621](https://github.com/FlorentCf/skarve/actions/runs/52065660922/job/160988561621)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_1_three | 4 | Direct | 3.84 | 2.75 | terrio† |
| brussels_1_three | 4 | SKV | 3.82 | 2.75 | terrio† |
| brussels_1_three | 1 | Direct | 3.74 | 3.64 | terrio |
| brussels_1_three | 1 | SKV | 3.70 | 3.64 | terrio |
| brussels_20_three | 4 | SKV | 21.94 | 20.49 | terrio |
| brussels_20_three | 1 | SKV | 44.11 | 40.39 | gdal-feature† |
| brussels_1_thirty | 4 | Direct | 8.09 | 7.81 | terrio |
| brussels_20_stores | 4 | SKV | 59.92 | 47.98 | terrio† |

### Brussels population replications · [gha-52065660922-160988561865](https://github.com/FlorentCf/skarve/actions/runs/52065660922/job/160988561865)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_1_three | 4 | Direct | 3.75 | 2.63 | terrio† |
| brussels_1_three | 4 | SKV | 3.84 | 2.63 | terrio† |
| brussels_20_three | 4 | SKV | 24.31 | 22.79 | terrio |
| brussels_20_three | 1 | SKV | 48.44 | 48.60 | gdal-feature (paired only) |
| brussels_20_stores | 4 | SKV | 73.08 | 62.45 | terrio† |

### Matched Belgian SKV layouts · [gha-52069524111-161000896351](https://github.com/FlorentCf/skarve/actions/runs/52069524111/job/161000896351)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_20_three | 4 | SKV | 23.45 | 20.49 | terrio |
| brussels_20_three | 4 | skarve-skv-128r20 | 36.89 | 20.49 | terrio†, exact-feature†, gdal-feature† |
| brussels_20_thirty | 4 | skarve-skv-128r20 | 65.88 | 63.97 | terrio |
| brussels_20_stores | 4 | SKV | 65.11 | 51.63 | terrio† |
| brussels_20_stores | 4 | skarve-skv-256d | 54.91 | 51.63 | terrio |
| brussels_20_stores | 4 | skarve-skv-128r20 | 95.22 | 51.63 | terrio† |
| brussels_20_three | 1 | SKV | 42.73 | 42.33 | gdal-feature |
| brussels_20_thirty | 1 | skarve-skv-128r20 | 170.97 | 169.98 | terrio |
| brussels_20_stores | 1 | skarve-skv-128r20 | 191.27 | 132.13 | terrio†, gdal-feature† |

### Matched Belgian SKV layouts · [gha-52069524111-161000896700](https://github.com/FlorentCf/skarve/actions/runs/52069524111/job/161000896700)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_20_three | 4 | SKV | 24.18 | 22.74 | terrio |
| brussels_20_three | 4 | skarve-skv-128r20 | 42.24 | 22.74 | terrio†, exact-feature†, gdal-feature† |
| brussels_20_thirty | 4 | skarve-skv-128r20 | 82.09 | 75.14 | terrio |
| brussels_20_stores | 4 | SKV | 74.15 | 61.56 | terrio† |
| brussels_20_stores | 4 | skarve-skv-256d | 63.60 | 61.56 | terrio |
| brussels_20_stores | 4 | skarve-skv-128r20 | 114.03 | 61.56 | terrio† |
| brussels_20_three | 1 | SKV | 47.98 | 47.18 | gdal-feature |
| brussels_20_three | 1 | skarve-skv-128r20 | 47.59 | 47.18 | gdal-feature |
| brussels_20_thirty | 1 | skarve-skv-128r20 | 202.00 | 183.83 | terrio† |
| brussels_20_stores | 1 | skarve-skv-128r20 | 221.81 | 141.29 | terrio†, gdal-feature† |

### WorldCover and elevation with extra readers · [gha-52059733106-160969771999](https://github.com/FlorentCf/skarve/actions/runs/52059733106/job/160969771999)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| dem_tiny | 4 | Direct | 9.96 | 7.79 | terrio† |
| dem_tiny | 4 | SKV | 9.34 | 7.79 | terrio† |

### WorldCover and elevation with extra readers · [gha-52059733106-160969772260](https://github.com/FlorentCf/skarve/actions/runs/52059733106/job/160969772260)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| dem_tiny | 4 | Direct | 8.93 | 6.62 | terrio† |
| dem_tiny | 4 | SKV | 8.34 | 6.62 | terrio† |

### Three additional national WorldPop grids · [gha-52066906803-160992530599](https://github.com/FlorentCf/skarve/actions/runs/52066906803/job/160992530599)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 96.96 | 3.62 | prefix-map (P)†, exact-feature†, prefix-direct†, gdal-feature†, cogzilla†, terrio†, exact-raster†, gdal-raster† |
| cri_three | 4 | SKV | 4.41 | 3.62 | prefix-map (P)† |
| cri_three | 1 | Direct | 96.42 | 3.69 | prefix-map (P)†, terrio†, cogzilla†, gdal-feature†, exact-feature†, prefix-direct† |
| cri_three | 1 | SKV | 4.25 | 3.69 | prefix-map (P)† |
| cri_thirty | 4 | Direct | 97.91 | 3.83 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla†, exact-raster†, gdal-raster† |
| cri_thirty | 4 | SKV | 9.12 | 3.83 | prefix-map (P)† |
| cri_thirty | 1 | Direct | 96.97 | 3.84 | prefix-map (P)†, terrio†, prefix-direct†, exact-feature†, gdal-feature†, cogzilla† |
| cri_thirty | 1 | SKV | 8.89 | 3.84 | prefix-map (P)† |
| cri_stores | 4 | Direct | 57.55 | 20.65 | prefix-map (P)†, prefix-direct† |
| cri_stores | 1 | Direct | 108.65 | 20.54 | prefix-map (P)†, prefix-direct†, terrio†, gdal-feature |
| lka_three | 4 | Direct | 74.56 | 3.55 | prefix-map (P)†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla†, terrio†, exact-raster† |
| lka_three | 1 | Direct | 72.78 | 3.71 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature†, exact-feature†, cogzilla† |
| lka_thirty | 4 | Direct | 76.02 | 3.81 | prefix-map (P)†, prefix-direct†, exact-feature†, gdal-feature†, terrio†, exact-raster†, cogzilla† |
| lka_thirty | 4 | SKV | 9.01 | 3.81 | prefix-map (P)† |
| lka_thirty | 1 | Direct | 73.34 | 3.82 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature†, exact-feature† |
| lka_thirty | 1 | SKV | 8.74 | 3.82 | prefix-map (P)† |
| lka_stores | 4 | Direct | 58.61 | 19.96 | prefix-map (P)†, prefix-direct†, terrio† |
| lka_stores | 1 | Direct | 82.80 | 19.62 | prefix-map (P)†, prefix-direct†, terrio† |
| mwi_three | 4 | Direct | 34.40 | 3.51 | prefix-map (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_three | 1 | Direct | 33.80 | 3.59 | prefix-map (P)†, terrio†, gdal-feature†, exact-feature†, prefix-direct†, cogzilla† |
| mwi_thirty | 4 | Direct | 75.61 | 3.80 | prefix-map (P)†, prefix-direct†, exact-feature†, gdal-feature†, terrio†, cogzilla† |
| mwi_thirty | 4 | SKV | 8.25 | 3.80 | prefix-map (P)† |
| mwi_thirty | 1 | Direct | 73.79 | 3.83 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature†, exact-feature† |
| mwi_thirty | 1 | SKV | 8.08 | 3.83 | prefix-map (P)† |
| mwi_stores | 4 | Direct | 89.40 | 20.00 | prefix-map (P)†, prefix-direct†, terrio†, gdal-feature |
| mwi_stores | 1 | Direct | 84.43 | 20.21 | prefix-map (P)†, prefix-direct†, terrio† |

### Three additional national WorldPop grids · [gha-52066906803-160992530838](https://github.com/FlorentCf/skarve/actions/runs/52066906803/job/160992530838)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 104.71 | 4.02 | prefix-map (P)†, gdal-feature†, exact-feature†, cogzilla†, prefix-direct†, terrio†, exact-raster†, gdal-raster† |
| cri_three | 4 | SKV | 4.78 | 4.02 | prefix-map (P)† |
| cri_three | 1 | Direct | 103.95 | 4.26 | prefix-map (P)†, terrio†, cogzilla†, exact-feature†, prefix-direct†, gdal-feature† |
| cri_three | 1 | SKV | 4.61 | 4.26 | prefix-map (P) |
| cri_thirty | 4 | Direct | 104.45 | 4.23 | prefix-map (P)†, prefix-direct†, exact-feature†, gdal-feature†, terrio†, cogzilla†, exact-raster†, gdal-raster† |
| cri_thirty | 4 | SKV | 9.56 | 4.23 | prefix-map (P)† |
| cri_thirty | 1 | Direct | 102.95 | 4.38 | prefix-map (P)†, terrio†, prefix-direct†, exact-feature†, gdal-feature†, cogzilla |
| cri_thirty | 1 | SKV | 9.24 | 4.38 | prefix-map (P)† |
| cri_stores | 4 | Direct | 60.99 | 23.67 | prefix-map (P)†, prefix-direct† |
| cri_stores | 1 | Direct | 115.90 | 23.61 | prefix-map (P)†, prefix-direct†, terrio†, gdal-feature |
| lka_three | 4 | Direct | 80.43 | 3.98 | prefix-map (P)†, exact-feature†, prefix-direct†, gdal-feature†, cogzilla†, terrio†, exact-raster† |
| lka_three | 1 | Direct | 77.54 | 4.22 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature†, exact-feature†, cogzilla† |
| lka_thirty | 4 | Direct | 80.45 | 4.12 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla† |
| lka_thirty | 4 | SKV | 9.40 | 4.12 | prefix-map (P)† |
| lka_thirty | 1 | Direct | 78.72 | 4.39 | prefix-map (P)†, terrio†, prefix-direct†, exact-feature†, gdal-feature† |
| lka_thirty | 1 | SKV | 9.32 | 4.39 | prefix-map (P)† |
| lka_stores | 4 | Direct | 92.83 | 23.22 | prefix-map (P)†, prefix-direct†, terrio† |
| lka_stores | 1 | Direct | 88.64 | 22.95 | prefix-map (P)†, prefix-direct†, terrio† |
| mwi_three | 4 | Direct | 39.34 | 4.23 | prefix-map (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_three | 1 | Direct | 35.92 | 4.08 | prefix-map (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_thirty | 4 | Direct | 79.49 | 4.13 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla† |
| mwi_thirty | 4 | SKV | 8.54 | 4.13 | prefix-map (P)† |
| mwi_thirty | 1 | Direct | 76.19 | 4.34 | prefix-map (P)†, terrio†, prefix-direct†, exact-feature†, gdal-feature† |
| mwi_thirty | 1 | SKV | 8.32 | 4.34 | prefix-map (P)† |
| mwi_stores | 4 | Direct | 90.70 | 22.92 | prefix-map (P)†, prefix-direct†, terrio†, gdal-feature |
| mwi_stores | 1 | Direct | 86.62 | 23.22 | prefix-map (P)†, prefix-direct†, terrio† |

### WorldPop strips and paid tile conversion · [gha-52077568265-161026393707](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393707)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 102.43 | 3.70 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, cogzilla†, prefix-direct†, exact-feature†, gdal-feature†, terrio†, exact-raster-cog (P)†, exact-raster†, gdal-raster-cog (P)†, gdal-raster† |
| cri_three | 4 | SKV | 4.75 | 3.70 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P), gdal-feature-cog (P) |
| cri_three | 4 | skarve-cog | 4.61 | 3.70 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P) |
| cri_thirty | 4 | Direct | 103.29 | 4.18 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-raster-cog (P)†, exact-raster†, gdal-raster†, gdal-raster-cog (P)† |
| cri_thirty | 4 | SKV | 9.64 | 4.18 | prefix-map (P)† |
| cri_thirty | 4 | skarve-cog | 9.88 | 4.18 | prefix-map (P)† |
| cri_stores | 4 | Direct | 59.98 | 19.42 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct† |
| lka_three | 4 | Direct | 79.55 | 3.36 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, gdal-feature†, exact-feature†, prefix-direct†, cogzilla†, exact-raster-cog (P)†, terrio†, exact-raster† |
| lka_thirty | 4 | Direct | 79.51 | 4.06 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, prefix-direct-cog (P)†, exact-feature-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, exact-raster-cog (P)†, cogzilla-cog (P)†, exact-raster†, cogzilla† |
| lka_thirty | 4 | SKV | 9.35 | 4.06 | prefix-map (P)† |
| lka_thirty | 4 | skarve-cog | 9.59 | 4.06 | prefix-map (P)† |
| lka_stores | 4 | Direct | 62.21 | 19.65 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio† |
| mwi_three | 4 | Direct | 36.60 | 2.69 | terrio-cog (P)†, prefix-map (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_thirty | 4 | Direct | 80.45 | 4.18 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla-cog (P)†, cogzilla†, exact-raster-cog (P) |
| mwi_thirty | 4 | SKV | 8.82 | 4.18 | prefix-map (P)† |
| mwi_thirty | 4 | skarve-cog | 9.12 | 4.18 | prefix-map (P)† |
| mwi_stores | 4 | Direct | 97.18 | 20.69 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio†, gdal-feature-cog (P)†, exact-feature-cog (P)†, gdal-feature |

### WorldPop strips and paid tile conversion · [gha-52077568265-161026393997](https://github.com/FlorentCf/skarve/actions/runs/52077568265/job/161026393997)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 94.62 | 3.41 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, cogzilla†, gdal-feature†, prefix-direct†, exact-feature†, terrio†, exact-raster-cog (P)†, exact-raster†, gdal-raster-cog (P)†, gdal-raster† |
| cri_three | 4 | SKV | 4.30 | 3.41 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P) |
| cri_three | 4 | skarve-cog | 4.30 | 3.41 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P) |
| cri_thirty | 4 | Direct | 95.29 | 3.67 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, exact-feature†, gdal-feature†, cogzilla-cog (P)†, terrio†, cogzilla†, exact-raster-cog (P)†, exact-raster†, gdal-raster-cog (P)†, gdal-raster† |
| cri_thirty | 4 | SKV | 9.01 | 3.67 | prefix-map (P)† |
| cri_thirty | 4 | skarve-cog | 9.17 | 3.67 | prefix-map (P)† |
| cri_stores | 4 | Direct | 55.87 | 18.13 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct† |
| lka_three | 4 | Direct | 73.95 | 3.10 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla†, exact-raster-cog (P)†, terrio†, exact-raster† |
| lka_three | 4 | SKV | 3.12 | 3.10 | terrio-cog (P) |
| lka_three | 4 | skarve-cog | 3.05 | 3.10 | terrio-cog (P) (paired only) |
| lka_thirty | 4 | Direct | 74.63 | 3.88 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, prefix-direct-cog (P)†, exact-feature-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, exact-raster-cog (P)†, cogzilla-cog (P)†, exact-raster†, cogzilla† |
| lka_thirty | 4 | SKV | 8.90 | 3.88 | prefix-map (P)† |
| lka_thirty | 4 | skarve-cog | 9.10 | 3.88 | prefix-map (P)† |
| lka_stores | 4 | Direct | 88.00 | 18.33 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio†, gdal-feature-cog (P), exact-feature-cog (P), exact-raster-cog (P) |
| mwi_three | 4 | Direct | 34.40 | 2.35 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_three | 4 | SKV | 2.35 | 2.35 | terrio-cog (P) |
| mwi_three | 4 | skarve-cog | 2.38 | 2.35 | terrio-cog (P) |
| mwi_thirty | 4 | Direct | 74.71 | 3.67 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, gdal-feature†, exact-feature†, prefix-direct†, terrio†, cogzilla-cog (P)†, cogzilla†, exact-raster-cog (P)† |
| mwi_thirty | 4 | SKV | 8.31 | 3.67 | prefix-map (P)† |
| mwi_thirty | 4 | skarve-cog | 8.42 | 3.67 | prefix-map (P)† |
| mwi_stores | 4 | Direct | 88.84 | 18.83 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio†, gdal-feature-cog (P)†, exact-feature-cog (P)†, gdal-feature |

### Fixed zones and grids on other hosts · [gha-52058633079-160966226162](https://github.com/FlorentCf/skarve/actions/runs/52058633079/job/160966226162)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| admin | 4 | Direct | 25.02 | 2.15 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 4 | SKV | 25.09 | 2.15 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 1 | Direct | 44.16 | 2.17 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-feature†, gdal-raster†, exact-raster |
| admin | 1 | SKV | 46.34 | 2.17 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-feature†, gdal-raster†, exact-raster |
| drive | 4 | Direct | 76.85 | 21.11 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exact-raster†, extractrs†, terrio†, geohalo†, gdal-feature†, exact-feature†, gdal-raster† |
| drive | 1 | Direct | 70.59 | 41.31 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, gdal-feature†, exact-feature†, terrio†, extractrs†, exact-raster†, geohalo† |
| retail | 4 | Direct | 60.01 | 40.48 | terrio†, geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| retail | 1 | Direct | 93.54 | 75.74 | terrio†, extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)† |
| hex | 4 | Direct | 115.80 | 50.89 | terrio†, geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| hex | 1 | Direct | 102.87 | 79.95 | geohalo-ram (P)†, extractrs-ram (P)†, terrio, geohalo-npz (P) |
| three | 4 | Direct | 22.14 | 11.18 | geohalo-ram (P)†, extractrs-ram (P)†, terrio†, geohalo-npz (P)†, exact-feature†, gdal-feature†, extractrs†, geohalo†, exact-raster |
| three | 1 | Direct | 21.90 | 11.05 | terrio†, extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)†, exact-feature†, gdal-feature†, extractrs†, geohalo† |
| thirty | 4 | Direct | 72.43 | 20.76 | geohalo-ram (P)†, extractrs-ram (P)†, terrio†, gdal-feature†, exact-feature†, geohalo-npz (P)†, exact-raster†, extractrs†, gdal-raster†, geohalo |
| thirty | 1 | Direct | 70.03 | 36.20 | geohalo-ram (P)†, terrio†, extractrs-ram (P)†, exact-feature†, geohalo-npz (P)†, gdal-feature†, extractrs†, exact-raster† |
| boxes | 1 | Direct | 55.52 | 45.88 | gdal-feature† |

### Fixed zones and grids on other hosts · [gha-52058633079-160966226492](https://github.com/FlorentCf/skarve/actions/runs/52058633079/job/160966226492)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| admin | 4 | Direct | 23.95 | 1.66 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 4 | SKV | 23.81 | 1.66 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 1 | Direct | 43.79 | 1.75 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-raster†, gdal-feature† |
| admin | 1 | SKV | 45.80 | 1.75 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-raster†, gdal-feature†, exact-raster |
| drive | 4 | Direct | 77.41 | 15.36 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exact-raster†, extractrs†, terrio†, geohalo†, gdal-feature†, exact-feature†, gdal-raster† |
| drive | 1 | Direct | 76.75 | 35.87 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exact-feature†, gdal-feature†, exact-raster†, extractrs†, geohalo†, terrio† |
| retail | 4 | Direct | 66.30 | 30.69 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, terrio† |
| retail | 1 | Direct | 99.12 | 57.31 | extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)†, terrio†, exact-raster†, gdal-feature†, extractrs |
| hex | 4 | Direct | 119.23 | 40.51 | geohalo-ram (P)†, terrio†, extractrs-ram (P)†, geohalo-npz (P)† |
| hex | 1 | Direct | 105.96 | 55.55 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, terrio† |
| three | 4 | Direct | 21.70 | 8.75 | extractrs-ram (P)†, geohalo-ram (P)†, terrio†, geohalo-npz (P)†, exact-feature†, gdal-feature†, extractrs†, geohalo†, exact-raster† |
| three | 1 | Direct | 21.67 | 8.70 | terrio†, extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)†, exact-feature†, gdal-feature†, extractrs†, geohalo† |
| thirty | 4 | Direct | 72.95 | 15.65 | geohalo-ram (P)†, extractrs-ram (P)†, gdal-feature†, terrio†, exact-feature†, geohalo-npz (P)†, exact-raster†, extractrs†, gdal-raster†, geohalo† |
| thirty | 1 | Direct | 71.74 | 26.96 | geohalo-ram (P)†, terrio†, extractrs-ram (P)†, extractrs†, geohalo-npz (P)†, gdal-feature†, exact-feature†, exact-raster†, geohalo |
| boxes | 4 | Direct | 30.23 | 27.01 | geohalo-ram (P) |
| boxes | 1 | Direct | 57.95 | 41.07 | geohalo-ram (P)†, gdal-feature† |
| boxes | 1 | SKV | 41.33 | 41.07 | geohalo-ram (P) |

### Rust coverage versions and R binding · [gha-52073626015-161013871782](https://github.com/FlorentCf/skarve/actions/runs/52073626015/job/161013871782)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 20.92 | 10.27 | terrio†, gdal-feature†, exact-feature†, exactcover†, controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exact-raster |
| three | 1 | Direct | 20.58 | 9.79 | terrio†, gdal-feature†, exact-feature†, exactcover†, controlledburn-033†, controlledburn-rs†, burnscars†, cbr† |
| thirty | 4 | Direct | 66.90 | 23.76 | controlledburn-rs†, controlledburn-033†, burnscars†, exactcover†, gdal-feature†, exact-feature†, exact-raster†, terrio†, cbr†, exactextractr†, gdal-raster† |
| thirty | 1 | Direct | 64.99 | 32.78 | terrio†, controlledburn-rs†, burnscars†, controlledburn-033†, exactcover†, exact-feature†, gdal-feature†, cbr†, exactextractr†, exact-raster† |
| retail | 4 | Direct | 58.00 | 40.79 | terrio†, exactcover†, controlledburn-rs†, burnscars†, controlledburn-033† |
| retail | 1 | Direct | 90.02 | 70.32 | terrio†, exactcover, controlledburn-rs, controlledburn-033, burnscars |
| hex | 4 | Direct | 111.53 | 45.33 | terrio†, exactcover†, burnscars†, controlledburn-033†, controlledburn-rs† |
| hex | 1 | Direct | 97.20 | 86.38 | terrio†, exactcover |
| drive | 4 | Direct | 71.35 | 26.87 | exactcover†, burnscars†, controlledburn-rs†, controlledburn-033†, exact-raster†, cbr†, terrio†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster† |
| drive | 1 | Direct | 69.95 | 46.54 | exactcover†, controlledburn-rs†, controlledburn-033†, burnscars†, exact-feature†, gdal-feature†, terrio†, exact-raster†, cbr† |
| boxes | 1 | Direct | 52.52 | 44.01 | gdal-feature† |
| admin | 4 | Direct | 23.24 | 15.55 | controlledburn-033†, burnscars†, exactcover†, controlledburn-rs†, cbr† |
| admin | 4 | SKV | 22.86 | 15.55 | controlledburn-033†, burnscars†, exactcover†, controlledburn-rs†, cbr† |
| admin | 1 | Direct | 40.59 | 18.23 | controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exactcover†, gdal-feature†, gdal-raster†, exact-raster |
| admin | 1 | SKV | 42.02 | 18.23 | controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exactcover†, gdal-feature†, gdal-raster†, exact-raster |

### Rust coverage versions and R binding · [gha-52073626015-161013871994](https://github.com/FlorentCf/skarve/actions/runs/52073626015/job/161013871994)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 29.24 | 11.40 | terrio†, exact-feature†, gdal-feature†, burnscars†, controlledburn-rs†, exactcover†, controlledburn-033†, cbr†, exact-raster†, exactextractr |
| three | 1 | Direct | 29.44 | 10.64 | terrio†, exact-feature†, gdal-feature†, exactcover†, controlledburn-033†, controlledburn-rs†, burnscars†, cbr†, exactextractr |
| thirty | 4 | Direct | 96.13 | 26.03 | controlledburn-033†, burnscars†, controlledburn-rs†, gdal-feature†, terrio†, exactcover†, exact-feature†, exact-raster†, cbr†, exactextractr†, gdal-raster† |
| thirty | 1 | Direct | 94.98 | 38.63 | terrio†, exactcover†, burnscars†, controlledburn-033†, controlledburn-rs†, gdal-feature†, exact-feature†, cbr†, exact-raster†, exactextractr†, gdal-raster |
| retail | 4 | Direct | 83.26 | 47.68 | exactcover†, controlledburn-033†, burnscars†, controlledburn-rs†, terrio† |
| retail | 1 | Direct | 129.65 | 83.25 | terrio†, exactcover†, controlledburn-rs†, controlledburn-033†, burnscars†, gdal-feature†, exact-raster† |
| hex | 4 | Direct | 160.06 | 53.90 | terrio†, exactcover†, burnscars†, controlledburn-033†, controlledburn-rs† |
| hex | 1 | Direct | 138.55 | 102.97 | exactcover†, terrio†, controlledburn-rs†, controlledburn-033†, burnscars† |
| drive | 4 | Direct | 102.26 | 28.37 | exactcover†, burnscars†, controlledburn-rs†, controlledburn-033†, exact-raster†, cbr†, terrio†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster† |
| drive | 1 | Direct | 100.34 | 50.99 | exactcover†, controlledburn-rs†, controlledburn-033†, burnscars†, gdal-feature†, exact-raster†, exact-feature†, cbr†, terrio†, exactextractr†, gdal-raster |
| boxes | 1 | Direct | 73.85 | 60.51 | gdal-feature† |
| admin | 4 | Direct | 33.66 | 17.95 | burnscars†, exactcover†, controlledburn-rs†, controlledburn-033†, cbr† |
| admin | 4 | SKV | 33.00 | 17.95 | burnscars†, exactcover†, controlledburn-rs†, controlledburn-033†, cbr† |
| admin | 1 | Direct | 52.32 | 23.13 | controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exactcover†, gdal-raster†, gdal-feature† |
| admin | 1 | SKV | 54.39 | 23.13 | controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exactcover†, gdal-raster†, gdal-feature† |

### Live S3 with extra readers · [gha-52063399169-160981399808](https://github.com/FlorentCf/skarve/actions/runs/52063399169/job/160981399808)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| live_dem | 1 | skarve-https-default | 1,457.83 | 1,429.52 | terrio |
| live_dem | 1 | skarve-https-tuned | 1,564.20 | 1,429.52 | terrio |

### Live S3 with extra readers · [gha-52063399169-160981400055](https://github.com/FlorentCf/skarve/actions/runs/52063399169/job/160981400055)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| live_cover | 1 | skarve-https-tuned | 1,176.20 | 1,191.99 | terrio (paired only) |
| live_dem | 1 | skarve-https-default | 1,307.13 | 1,135.89 | terrio |
| live_dem | 1 | skarve-https-tuned | 1,261.29 | 1,135.89 | terrio† |

### Established suite · [be-52048207364-0-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catG2_live_s3_worldcover | 1 | skarve-native-http-default | 3,488.50 | 1,573.23 | exactextract-feature†, gdal-zonal-frac-feature† |

### Established suite · [be-52048207364-2-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catH_sum_only_vs_terra_wp20 | 1 | skarve-skv-rowgroup | 2,612.38 | 1,913.34 | exactextract-raster† |

### Established suite · [be-52048207364-1-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catH_adv_single_band_rowgroup | 1 | skarve-skv-rowgroup | 34.99 | 22.01 | gdal-zonal-frac-feature†, exactextract-feature† |

### Established suite · [be-52048207364-3-compute](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catG2_live_s3_dem | 1 | skarve-native-http-default | 2,198.37 | 1,779.06 | exactextract-feature†, gdal-zonal-frac-feature† |
| catG_http35ms_wp20_medium | 1 | skarve-native-http-default | 1,851.05 | 889.10 | gdal-zonal-frac-feature†, exactextract-feature† |
| catG_http0ms_wp20_medium | 1 | skarve-native-http-default | 159.05 | 115.59 | gdal-zonal-frac-feature†, exactextract-feature† |

### Established suite · [be-52048207364-0-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catG2_live_s3_worldcover | 1 | skarve-native-http-default | 3,544.19 | 1,700.58 | gdal-zonal-frac-feature†, exactextract-feature† |

### Established suite · [be-52048207364-2-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catH_sum_only_vs_terra_wp20 | 1 | skarve-skv-rowgroup | 2,677.20 | 2,063.86 | exactextract-raster† |

### Established suite · [be-52048207364-3-process](https://github.com/FlorentCf/skarve/actions/runs/52048207364)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| catG2_live_s3_dem | 1 | skarve-native-http-default | 2,264.98 | 1,937.33 | gdal-zonal-frac-feature†, exactextract-feature† |
| catG_http35ms_wp20_medium | 1 | skarve-native-http-default | 1,918.43 | 1,021.32 | gdal-zonal-frac-feature†, exactextract-feature† |
