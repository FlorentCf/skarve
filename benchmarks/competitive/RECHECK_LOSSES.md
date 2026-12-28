# Where competitors lead · `3071aa4`

[Report](RECHECK.md) · [Every comparison with an external method](data/recheck/export/tradeoffs.csv) · [Configuration details](data/recheck/export/cells.csv) · [Every preprocessing scenario](data/recheck/export/all_in.csv)

## Supported material losses

**26 supported losses** against registered settings. Each row met the simultaneous criterion after accounting for both stages and all 306 slots. The ratio is the median of paired rival / Skarve times. Lower favors the rival. The full adjusted interval must be below 1/1.05. Times are medians in ms. The SKV time excludes compilation, so a supported loss there is particularly consequential.

| ID | CPUs | Skarve | ms | Faster rival | ms | Paired ratio | Simultaneous interval |
| --- | --- | --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 10.74 | terrio | 9.12 | 0.8525 | [0.802, 0.928] |
| thirty | 4 | Direct | 44.88 | exact-feature | 23.75 | 0.5308 | [0.507, 0.562] |
| thirty | 4 | Direct | 44.88 | exact-raster | 24.82 | 0.5538 | [0.539, 0.712] |
| thirty | 4 | Direct | 44.88 | gdal-feature | 23.27 | 0.5164 | [0.502, 0.613] |
| thirty | 4 | Direct | 44.88 | terrio | 26.10 | 0.5736 | [0.540, 0.696] |
| thirty | 1 | Direct | 42.47 | terrio | 33.51 | 0.7893 | [0.751, 0.845] |
| drive | 4 | Direct | 63.54 | exact-feature | 49.20 | 0.7743 | [0.761, 0.817] |
| drive | 4 | Direct | 63.54 | exact-raster | 32.36 | 0.5103 | [0.498, 0.574] |
| drive | 4 | Direct | 63.54 | gdal-feature | 45.77 | 0.7198 | [0.683, 0.807] |
| drive | 4 | Direct | 63.54 | gdal-raster | 56.01 | 0.8793 | [0.866, 0.927] |
| drive | 4 | Direct | 63.54 | terrio | 41.85 | 0.6587 | [0.628, 0.726] |
| drive | 1 | Direct | 62.13 | exact-feature | 43.63 | 0.7024 | [0.690, 0.722] |
| drive | 1 | Direct | 62.13 | gdal-feature | 46.78 | 0.7519 | [0.741, 0.786] |
| drive | 1 | Direct | 62.13 | terrio | 56.23 | 0.9002 | [0.878, 0.927] |
| admin | 1 | Direct | 46.70 | gdal-feature | 30.38 | 0.6506 | [0.616, 0.693] |
| admin | 1 | Direct | 46.70 | gdal-raster | 30.42 | 0.6538 | [0.621, 0.689] |
| admin | 1 | SKV | 47.18 | gdal-feature | 30.38 | 0.6455 | [0.624, 0.667] |
| admin | 1 | SKV | 47.18 | gdal-raster | 30.42 | 0.6501 | [0.623, 0.675] |
| boxes | 1 | Direct | 113.84 | gdal-feature | 49.68 | 0.4350 | [0.413, 0.466] |
| boxes | 1 | Direct | 113.84 | gdal-raster | 99.64 | 0.8743 | [0.842, 0.896] |
| boxes | 1 | SKV | 101.87 | gdal-feature | 49.68 | 0.4870 | [0.446, 0.505] |
| retail | 1 | Direct | 92.75 | terrio | 67.83 | 0.7309 | [0.694, 0.792] |
| hex | 4 | Direct | 68.74 | terrio | 43.06 | 0.6334 | [0.591, 0.767] |
| hex | 1 | Direct | 139.61 | terrio | 86.30 | 0.6182 | [0.595, 0.671] |
| hex | 1 | SKV | 101.48 | terrio | 86.30 | 0.8463 | [0.789, 0.916] |
| three | 4 | Direct | 10.57 | terrio | 9.36 | 0.8869 | [0.870, 0.943] |

## How to find every other advantage

The [trade-off ledger](data/recheck/export/tradeoffs.csv) covers 12,759 external comparisons from 6,815 configuration records, including excluded slots, repeated stages and distinct clocks on the same calls. Counts across those rows have no win-rate interpretation. Keep series, case, CPUs, clock and both engine IDs together.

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

[Process and query clocks](tables/RECHECK_CLOCKS.md) also lists the paired comparisons on fresh Python and R file or network workers under both clocks. It flags cases where the direction changes and preserves the second clock even when it disadvantages Skarve.

## Every workload with a lower observed time

These are leads for investigation. The **lowest rival time** is the smallest eligible rival median among the rows listed for that target. The last column also retains every rival with a paired median ratio below one, even if the two individual medians point the other way. A † marks an upper pointwise bound below 1/1.05. The word “loss” marks a supported loss. A rival followed by (P) requires preprocessing. “Paired only” means that the paired ratio favors the rival but its individual time median is not lower. This section includes repeats that carry no decision weight. Different clocks, outputs, budgets or hosts stay in separate groups.

### Registered file calls · [closed-3071aa4](data/recheck/public/family/measured/closed-3071aa4)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 10.74 | 10.20 | terrio |
| three | 1 | Direct | 10.74 | 9.12 | terrio (loss) |
| thirty | 4 | Direct | 44.88 | 23.27 | gdal-feature (loss), exact-feature (loss), exact-raster (loss), terrio (loss), exactextractr, cogzilla |
| thirty | 1 | Direct | 42.47 | 33.51 | terrio (loss), exact-feature, gdal-feature |
| drive | 4 | Direct | 63.54 | 32.36 | exact-raster (loss), terrio (loss), gdal-feature (loss), exact-feature (loss), exactextractr†, gdal-raster (loss) |
| drive | 1 | Direct | 62.13 | 43.63 | exact-feature (loss), gdal-feature (loss), exact-raster, terrio (loss) |
| admin | 1 | Direct | 46.70 | 30.38 | gdal-feature (loss), gdal-raster (loss), exact-raster |
| admin | 1 | SKV | 47.18 | 30.38 | gdal-feature (loss), gdal-raster (loss), exact-raster |
| boxes | 1 | Direct | 113.84 | 49.68 | gdal-feature (loss), gdal-raster (loss), terrio |
| boxes | 1 | SKV | 101.87 | 49.68 | gdal-feature (loss), gdal-raster |
| retail | 4 | Direct | 49.07 | 36.24 | terrio† |
| retail | 1 | Direct | 92.75 | 67.83 | terrio (loss) |
| hex | 4 | Direct | 68.74 | 43.06 | terrio (loss) |
| hex | 1 | Direct | 139.61 | 86.30 | terrio (loss) |
| hex | 1 | SKV | 101.48 | 86.30 | terrio (loss) |

### Fresh confirmation · [confirm-3071aa4](data/recheck/public/family/measured/confirm-3071aa4)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 10.57 | 9.36 | terrio (loss) |
| thirty | 4 | Direct | 44.07 | 23.02 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr†, cogzilla |
| retail | 4 | Direct | 49.56 | 40.08 | terrio† |

### Later replication on a fresh public runner · [temporal](data/recheck/public/temporal/measured/temporal)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 12.80 | 12.22 | terrio |
| three | 1 | Direct | 12.71 | 11.68 | terrio† |
| thirty | 4 | Direct | 51.77 | 27.97 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr |
| thirty | 1 | Direct | 49.79 | 39.61 | terrio†, exact-feature, gdal-feature |
| drive | 4 | Direct | 75.22 | 39.55 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster†, exactextractr |
| drive | 1 | Direct | 73.69 | 51.14 | gdal-feature†, exact-raster, exact-feature†, terrio† |
| admin | 1 | Direct | 55.15 | 35.59 | gdal-raster†, gdal-feature† |
| admin | 1 | SKV | 55.26 | 35.59 | gdal-raster†, gdal-feature† |
| coast | 4 | SKV | 4.85 | 4.78 | terrio |
| boxes | 1 | Direct | 150.40 | 58.19 | gdal-feature†, gdal-raster†, terrio† |
| boxes | 1 | SKV | 137.16 | 58.19 | gdal-feature†, gdal-raster†, terrio |
| retail | 4 | Direct | 59.26 | 46.55 | terrio† |
| retail | 1 | Direct | 111.76 | 85.08 | terrio† |
| hex | 4 | Direct | 84.54 | 54.12 | terrio† |
| hex | 1 | Direct | 172.42 | 103.69 | terrio† |
| hex | 1 | SKV | 129.36 | 103.69 | terrio† |

### Local HTTP · [http-0](data/recheck/public/http/measured/http-0)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 12.35 | 11.71 | terrio |
| http | 4 | SKV | 13.90 | 11.71 | terrio† |

### Tuned local HTTP · [http-tuned-0](data/recheck/public/http/measured/http-tuned-0)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 12.40 | 11.52 | terrio |
| http | 4 | SKV | 13.95 | 11.52 | terrio† |

### HTTP with 20 ms delay · [http-20](data/recheck/public/http/measured/http-20)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 73.63 | 72.43 | terrio |
| http | 4 | SKV | 95.21 | 72.43 | terrio†, cogzilla† |

### Tuned HTTP with 20 ms delay · [http-tuned-20](data/recheck/public/http/measured/http-tuned-20)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| http | 4 | Direct | 73.36 | 72.14 | terrio |
| http | 4 | SKV | 95.09 | 72.14 | terrio†, cogzilla†, exact-feature†, gdal-feature† |

### Zarr v2 · local · [zarr-v2](data/recheck/public/zarr/measured/zarr-v2)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 2.50 | 2.19 | terrio† |
| three | 4 | skarve-xarray | 10.07 | 2.19 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| three | 4 | skarve-dask | 19.44 | 2.19 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, dask-feature† |
| thirty | 4 | skarve-xarray | 27.25 | 6.85 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| thirty | 4 | skarve-dask | 72.14 | 6.85 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, gdal-raster†, dask-feature† |
| drive | 4 | skarve-xarray | 33.38 | 16.80 | exact-feature†, gdal-feature†, exact-raster†, terrio† |
| drive | 4 | skarve-dask | 69.88 | 16.80 | exact-feature†, gdal-feature†, exact-raster†, terrio†, gdal-raster† |

### Zarr v3 · local · [zarr-v3](data/recheck/public/zarr/measured/zarr-v3)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 2.64 | 2.40 | terrio |
| three | 4 | skarve-xarray | 10.31 | 2.40 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| three | 4 | skarve-dask | 19.85 | 2.40 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, dask-feature† |
| thirty | 4 | skarve-xarray | 28.79 | 6.93 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature |
| thirty | 4 | skarve-dask | 73.08 | 6.93 | terrio†, exact-feature†, gdal-feature†, exact-raster†, xarray-feature†, gdal-raster†, dask-feature† |
| drive | 4 | skarve-xarray | 34.60 | 17.51 | exact-feature†, gdal-feature†, terrio†, exact-raster† |
| drive | 4 | skarve-dask | 70.96 | 17.51 | exact-feature†, gdal-feature†, terrio†, exact-raster†, gdal-raster† |

### Sharded Zarr v3 · local · [zarr-shard](data/recheck/public/zarr/measured/zarr-shard)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | skarve-xarray | 9.97 | 2.46 | terrio†, gdal-feature†, exact-feature† |
| three | 4 | skarve-dask | 11.73 | 2.46 | terrio†, gdal-feature†, exact-feature†, exact-raster† |
| thirty | 4 | skarve-xarray | 21.60 | 7.18 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| thirty | 4 | skarve-dask | 29.02 | 7.18 | terrio†, exact-feature†, gdal-feature†, exact-raster† |
| drive | 4 | skarve-xarray | 28.28 | 16.55 | gdal-feature†, exact-feature†, terrio†, exact-raster† |
| drive | 4 | skarve-dask | 34.84 | 16.55 | gdal-feature†, exact-feature†, terrio†, exact-raster† |
| retail | 4 | Direct | 19.13 | 17.30 | terrio |
| retail | 4 | skarve-xarray | 68.12 | 17.30 | terrio†, gdal-feature†, exact-raster†, exact-feature†, gdal-raster† |
| retail | 4 | skarve-dask | 95.64 | 17.30 | terrio†, gdal-feature†, exact-raster†, exact-feature†, gdal-raster† |

### Zarr v2 · tuned HTTP · [zarr-http-v2](data/recheck/public/zarr/measured/zarr-http-v2)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 87.04 | 64.38 | terrio† |
| three | 4 | skarve-xarray | 258.80 | 64.38 | terrio†, exact-feature† |
| three | 4 | skarve-dask | 310.25 | 64.38 | terrio†, exact-feature†, gdal-feature†, xarray-feature†, dask-feature† |
| thirty | 4 | skarve-xarray | 436.08 | 359.54 | xarray-feature† |
| thirty | 4 | skarve-dask | 673.36 | 359.54 | xarray-feature†, exact-feature†, dask-feature†, gdal-feature† |

### Zarr v3 · tuned HTTP · [zarr-http-v3](data/recheck/public/zarr/measured/zarr-http-v3)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 87.33 | 64.62 | terrio† |
| three | 4 | skarve-xarray | 261.44 | 64.62 | terrio†, exact-feature†, gdal-feature† |
| three | 4 | skarve-dask | 312.36 | 64.62 | terrio†, exact-feature†, gdal-feature†, xarray-feature†, dask-feature† |
| thirty | 4 | skarve-xarray | 440.30 | 361.93 | xarray-feature†, exact-feature† |
| thirty | 4 | skarve-dask | 679.79 | 361.93 | xarray-feature†, exact-feature†, dask-feature†, gdal-feature† |

### Sharded Zarr v3 · tuned HTTP · [zarr-http-shard](data/recheck/public/zarr/measured/zarr-http-shard)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 108.72 | 85.56 | terrio† |
| three | 4 | skarve-xarray | 251.49 | 85.56 | terrio†, exact-feature, gdal-feature |
| three | 4 | skarve-dask | 253.46 | 85.56 | terrio†, exact-feature†, gdal-feature |
| thirty | 4 | skarve-xarray | 338.63 | 131.98 | terrio†, exact-feature†, gdal-feature†, xarray-feature, dask-feature |
| thirty | 4 | skarve-dask | 356.98 | 131.98 | terrio†, exact-feature†, gdal-feature†, xarray-feature†, dask-feature |

### Sharded Zarr v3 · default HTTP · [zarr-default-shard](data/recheck/public/zarr/measured/zarr-default-shard)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 107.76 | 85.16 | terrio† |
| three | 4 | skarve-xarray | 240.97 | 85.16 | terrio†, exact-feature, gdal-feature |
| three | 4 | skarve-dask | 244.37 | 85.16 | terrio†, exact-feature, gdal-feature |
| thirty | 4 | skarve-xarray | 340.79 | 131.75 | terrio†, xarray-feature, dask-feature |
| thirty | 4 | skarve-dask | 351.13 | 131.75 | terrio†, xarray-feature†, dask-feature |

### Converting the original TIFF · [tiles](data/recheck/public/tiles/measured/tiles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 12.96 | 2.93 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)† |
| three | 1 | Direct | 12.72 | 2.25 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)† |
| three | 1 | SKV | 2.38 | 2.25 | terrio-cog (P) |
| thirty | 4 | Direct | 50.17 | 11.37 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, gdal-feature†, exact-feature†, exact-raster†, cogzilla-cog (P)†, terrio† |
| thirty | 1 | Direct | 48.93 | 12.11 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P), terrio |
| drive | 4 | Direct | 72.54 | 28.08 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, exact-raster†, terrio†, cogzilla-cog (P)†, gdal-raster-cog (P)†, gdal-feature, exact-feature |
| drive | 1 | Direct | 71.10 | 28.83 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, cogzilla-cog (P)†, gdal-feature†, exact-feature |
| retail | 4 | Direct | 57.71 | 40.12 | terrio-cog (P)†, terrio |
| retail | 4 | skarve-cog | 41.55 | 40.12 | terrio-cog (P) |
| retail | 1 | Direct | 103.86 | 84.54 | terrio-cog (P)†, gdal-feature-cog (P)†, terrio† |
| hex | 4 | Direct | 81.33 | 49.83 | terrio-cog (P)†, terrio† |
| hex | 1 | Direct | 152.22 | 102.79 | terrio-cog (P)†, terrio† |
| hex | 1 | SKV | 108.18 | 102.79 | terrio-cog (P)† |
| hex | 1 | skarve-cog | 115.51 | 102.79 | terrio-cog (P)†, terrio |
| admin | 1 | Direct | 50.12 | 36.98 | gdal-feature†, gdal-raster†, gdal-feature-cog (P)†, gdal-raster-cog (P)† |
| admin | 1 | SKV | 52.17 | 36.98 | gdal-feature†, gdal-raster†, gdal-feature-cog (P)†, gdal-raster-cog (P)† |
| admin | 1 | skarve-cog | 48.25 | 36.98 | gdal-feature†, gdal-raster†, gdal-feature-cog (P)†, gdal-raster-cog (P)† |
| boxes | 1 | Direct | 120.67 | 43.70 | gdal-feature-cog (P)†, gdal-feature†, gdal-raster-cog (P)†, gdal-raster† |
| boxes | 1 | SKV | 105.81 | 43.70 | gdal-feature-cog (P)†, gdal-feature†, gdal-raster-cog (P)† |
| boxes | 1 | skarve-cog | 121.56 | 43.70 | gdal-feature-cog (P)†, gdal-feature†, gdal-raster-cog (P)†, gdal-raster† |

### Starting from an existing COG · [owned](data/recheck/public/tiles/measured/owned)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | SKV | 2.36 | 2.32 | terrio |
| retail | 4 | Direct | 41.73 | 40.71 | terrio |
| hex | 1 | Direct | 116.64 | 103.78 | terrio† |
| hex | 1 | SKV | 107.66 | 103.78 | terrio |
| admin | 1 | Direct | 50.11 | 37.35 | gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 51.57 | 37.35 | gdal-feature†, gdal-raster† |
| boxes | 1 | Direct | 121.91 | 43.82 | gdal-feature†, gdal-raster† |
| boxes | 1 | SKV | 106.40 | 43.82 | gdal-feature†, gdal-raster† |

### CPU scaling with 1 to 256 stores · [nested-3071aa4](data/recheck/public/tiles/measured/nested-3071aa4)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| stores_1 | 1 | Direct | 14.50 | 2.40 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio |
| stores_1 | 2 | Direct | 13.97 | 2.96 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)† |
| stores_1 | 4 | Direct | 14.70 | 3.18 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio |
| stores_2 | 1 | Direct | 27.75 | 3.59 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla |
| stores_2 | 2 | Direct | 26.90 | 4.12 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla† |
| stores_2 | 4 | Direct | 27.21 | 4.29 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, cogzilla |
| stores_4 | 1 | Direct | 28.44 | 4.35 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla |
| stores_4 | 2 | Direct | 27.66 | 4.67 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio†, cogzilla† |
| stores_4 | 4 | Direct | 27.88 | 4.76 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, cogzilla (paired only) |
| stores_8 | 1 | Direct | 38.86 | 8.03 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, terrio, exact-raster-cog (P) |
| stores_8 | 2 | Direct | 38.35 | 8.42 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio† |
| stores_8 | 4 | Direct | 38.52 | 8.43 | gdal-feature-cog (P)†, terrio-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster† |
| stores_16 | 1 | Direct | 66.43 | 13.71 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster |
| stores_16 | 2 | Direct | 67.63 | 14.35 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, cogzilla, exact-feature |
| stores_16 | 4 | Direct | 68.06 | 14.04 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, cogzilla-cog (P)†, exact-raster†, terrio†, gdal-raster-cog (P)†, gdal-raster, exact-feature, cogzilla, gdal-feature |
| stores_32 | 1 | Direct | 77.80 | 21.52 | gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, gdal-feature, gdal-raster-cog (P) (paired only) |
| stores_32 | 2 | Direct | 77.73 | 23.03 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, exact-feature†, gdal-feature†, gdal-raster-cog (P), cogzilla |
| stores_32 | 4 | Direct | 78.44 | 19.45 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, terrio†, cogzilla-cog (P)†, exact-raster†, gdal-raster-cog (P)†, gdal-raster†, exact-feature†, gdal-feature† |
| stores_64 | 1 | Direct | 81.94 | 34.24 | gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, terrio†, cogzilla-cog (P)†, exact-raster† |
| stores_64 | 2 | Direct | 83.17 | 37.10 | gdal-feature-cog (P)†, terrio-cog (P)†, exact-feature-cog (P)†, exact-raster-cog (P)†, terrio†, exact-raster†, cogzilla-cog (P)†, gdal-feature, gdal-raster-cog (P), exact-feature |
| stores_64 | 4 | Direct | 82.70 | 24.78 | terrio-cog (P)†, exact-raster-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio†, exact-raster†, gdal-raster-cog (P)†, cogzilla-cog (P)†, gdal-raster†, gdal-feature, exact-feature |
| stores_64 | 4 | SKV | 25.03 | 24.78 | terrio-cog (P) |
| stores_64 | 4 | skarve-cog | 27.87 | 24.78 | terrio-cog (P)† |
| stores_128 | 1 | Direct | 89.52 | 55.87 | gdal-feature-cog (P)†, terrio-cog (P)†, exact-raster-cog (P)†, exact-feature-cog (P)†, terrio† |
| stores_128 | 2 | Direct | 67.97 | 50.64 | terrio-cog (P)†, gdal-feature-cog (P)†, exact-raster-cog (P), terrio |
| stores_128 | 4 | Direct | 46.71 | 30.06 | terrio-cog (P)†, terrio |
| stores_128 | 4 | SKV | 30.81 | 30.06 | terrio-cog (P) |
| stores_128 | 4 | skarve-cog | 33.81 | 30.06 | terrio-cog (P)† |
| stores_256 | 1 | Direct | 104.96 | 85.50 | terrio-cog (P)†, gdal-feature-cog (P)†, terrio† |
| stores_256 | 2 | Direct | 78.99 | 69.75 | terrio-cog (P)† |
| stores_256 | 4 | Direct | 57.29 | 40.53 | terrio-cog (P)†, terrio |
| stores_256 | 4 | skarve-cog | 42.25 | 40.53 | terrio-cog (P) |

### Native commands · [native-cli](data/recheck/public/commands/measured/native-cli)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| boxes | 1 | Direct | 113.91 | 87.41 | gdal-feature†, cpp-feature† |
| boxes | 1 | SKV | 108.76 | 87.41 | gdal-feature†, cpp-feature† |

### Build plus measured file sessions · [sessions](data/recheck/public/sessions/measured/sessions)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 741.99 | 313.36 | prefix-map (P)† |
| three | 1 | SKV | 516.43 | 313.36 | prefix-map (P)† |
| three | 4 | Direct | 744.23 | 283.88 | prefix-map (P)† |
| three | 4 | SKV | 359.80 | 283.88 | prefix-map (P)† |
| thirty | 1 | Direct | 856.90 | 180.80 | prefix-map (P)†, terrio |
| thirty | 1 | SKV | 515.12 | 180.80 | prefix-map (P)† |
| thirty | 4 | Direct | 886.02 | 150.69 | prefix-map (P)†, gdal-feature-rows†, gdal-feature†, prefix-direct†, exact-feature†, terrio†, geos-grid†, exact-raster† |
| thirty | 4 | SKV | 350.13 | 150.69 | prefix-map (P)† |
| drive | 1 | Direct | 1,122.54 | 222.38 | prefix-map (P)†, gdal-feature†, prefix-direct†, gdal-feature-rows†, exact-feature, geos-grid |
| drive | 1 | SKV | 728.05 | 222.38 | prefix-map (P)† |
| drive | 4 | Direct | 1,146.18 | 197.18 | prefix-map (P)†, geos-grid†, prefix-direct†, exact-raster†, terrio†, gdal-feature†, gdal-feature-rows†, exact-feature |
| drive | 4 | SKV | 562.81 | 197.18 | prefix-map (P)†, geos-grid |
| retail | 1 | Direct | 1,234.68 | 290.67 | prefix-map (P)†, terrio† |
| retail | 1 | SKV | 1,106.43 | 290.67 | prefix-map (P)†, terrio |
| retail | 4 | Direct | 657.78 | 266.88 | prefix-map (P)†, terrio |
| retail | 4 | SKV | 694.07 | 266.88 | prefix-map (P)†, terrio† |
| visit | 1 | Direct | 1,064.35 | 346.82 | prefix-map (P)†, terrio |
| visit | 1 | SKV | 552.21 | 346.82 | prefix-map (P)† |
| visit | 4 | Direct | 1,080.17 | 323.63 | prefix-map (P)†, terrio |
| visit | 4 | SKV | 399.19 | 323.63 | prefix-map (P)† |

### Build and query a COG, prefix or SKV from TIFF · [repeat-tiles](data/recheck/public/formats/measured/repeat-tiles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 388.99 | 175.87 | prefix-map (P)†, terrio-cog (P)†, cogzilla-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, terrio† |
| three | 4 | SKV | 268.88 | 175.87 | prefix-map (P)†, terrio-cog (P)†, cogzilla-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)† |
| thirty | 4 | Direct | 6,551.66 | 478.83 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, cogzilla-cog (P)†, exact-raster-cog (P)†, gdal-feature†, gdal-feature-rows†, exact-feature†, prefix-direct†, exact-raster†, terrio†, geos-grid† |
| thirty | 4 | SKV | 1,069.18 | 478.83 | prefix-map (P)† |
| thirty | 4 | skarve-cog | 890.26 | 478.83 | prefix-map (P)† |
| drive | 4 | Direct | 1,209.81 | 175.76 | prefix-map (P)†, prefix-direct†, geos-grid†, gdal-feature-cog (P)†, exact-feature-cog (P)†, terrio-cog (P)†, exact-raster†, exact-raster-cog (P)†, terrio†, gdal-feature†, gdal-feature-rows†, exact-feature†, gdal-raster†, cogzilla-cog (P)†, gdal-raster-cog (P)† |
| drive | 4 | SKV | 572.45 | 175.76 | prefix-map (P)†, prefix-direct†, geos-grid†, gdal-feature-cog (P)†, exact-feature-cog (P) |
| drive | 4 | skarve-cog | 454.06 | 175.76 | prefix-map (P)† |
| retail | 4 | Direct | 688.64 | 248.35 | prefix-map (P)†, terrio-cog (P)†, terrio†, geos-grid |
| retail | 4 | SKV | 692.55 | 248.35 | prefix-map (P)†, terrio-cog (P)†, terrio†, geos-grid |
| retail | 4 | skarve-cog | 559.51 | 248.35 | prefix-map (P)†, terrio-cog (P) |
| visit | 4 | Direct | 744.42 | 233.62 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, terrio†, exact-feature†, gdal-feature†, gdal-feature-rows†, prefix-direct† |
| visit | 4 | SKV | 316.74 | 233.62 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P), gdal-feature-cog (P), cogzilla-cog (P) |

### Build and query a prefix or SKV from existing COG · [repeat-owned](data/recheck/public/formats/measured/repeat-owned)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | SKV | 226.74 | 87.37 | terrio†, exact-feature†, gdal-feature-rows†, gdal-feature†, geos-grid†, cogzilla†, prefix-direct†, prefix-map (P)† |
| thirty | 4 | Direct | 994.95 | 470.93 | prefix-map (P)† |
| thirty | 4 | SKV | 1,017.92 | 470.93 | prefix-map (P)† |
| drive | 4 | Direct | 387.67 | 166.67 | prefix-map (P)†, geos-grid†, prefix-direct† |
| drive | 4 | SKV | 542.14 | 166.67 | prefix-map (P)†, geos-grid†, prefix-direct†, gdal-feature-rows†, gdal-feature†, exact-feature†, terrio†, exact-raster |
| retail | 4 | Direct | 513.91 | 237.99 | prefix-map (P)†, terrio† |
| retail | 4 | SKV | 657.29 | 237.99 | prefix-map (P)†, terrio†, geos-grid† |
| visit | 4 | SKV | 275.03 | 144.65 | terrio†, exact-feature†, gdal-feature-rows†, gdal-feature†, prefix-direct†, geos-grid†, cogzilla†, prefix-map (P)† |

### Moments, class composition and weighted statistics · [higher](data/recheck/public/metrics/measured/higher)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| moments_thirty | 4 | Direct | 53.82 | 35.72 | gdal-feature†, exact-feature†, exact-raster†, terrio† |
| moments_retail | 1 | Direct | 111.82 | 107.76 | terrio |
| moments_drive | 1 | Direct | 74.01 | 69.48 | gdal-feature, exact-feature |
| moments_drive | 4 | Direct | 75.42 | 47.02 | exact-raster†, terrio†, gdal-feature†, exact-feature |
| moments_admin | 1 | Direct | 51.51 | 37.81 | gdal-feature†, gdal-raster† |
| moments_admin | 1 | SKV | 54.66 | 37.81 | gdal-feature†, gdal-raster† |
| weighted_boxes | 1 | Direct | 170.24 | 105.03 | gdal-feature†, gdal-raster† |
| weighted_boxes | 1 | SKV | 152.39 | 105.03 | gdal-feature†, gdal-raster |

### Four lower weighted percentiles · [percentiles](data/recheck/public/metrics/measured/percentiles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| ranks_thirty | 4 | Direct | 53.02 | 42.77 | geos-cdf†, exact-feature-pixels†, exact-raster-pixels† |
| ranks_drive | 1 | Direct | 74.10 | 73.74 | geos-cdf |
| ranks_drive | 4 | Direct | 74.62 | 36.00 | geos-cdf†, exact-raster-pixels†, exact-raster-shares†, exact-feature-pixels |
| ranks_admin | 1 | Direct | 53.27 | 37.20 | geos-cdf† |
| ranks_admin | 1 | SKV | 54.72 | 37.20 | geos-cdf† |
| ranks_admin | 4 | Direct | 30.84 | 19.09 | geos-cdf† |
| ranks_admin | 4 | SKV | 31.86 | 19.09 | geos-cdf† |
| ranks_boxes | 1 | Direct | 176.55 | 120.58 | geos-cdf† |
| ranks_boxes | 1 | SKV | 174.87 | 120.58 | geos-cdf† |

### Grid and boundary algorithms · [planar](data/recheck/public/geometry/measured/planar)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 7.67 | 3.23 | prefix-map (P)†, terrio† |
| three | 4 | Direct | 8.00 | 3.50 | prefix-map (P)†, terrio† |
| thirty | 1 | Direct | 30.84 | 3.75 | prefix-map (P)†, terrio† |
| thirty | 1 | SKV | 5.03 | 3.75 | prefix-map (P)† |
| thirty | 4 | Direct | 32.59 | 3.71 | prefix-map (P)†, gdal-feature†, exact-feature†, burnscars†, controlledburn-rs†, geos-grid†, terrio†, prefix-direct†, exactcover†, exact-raster† |
| thirty | 4 | SKV | 4.98 | 3.71 | prefix-map (P)† |
| drive | 1 | Direct | 45.19 | 7.47 | prefix-map (P)†, gdal-feature†, exactcover†, controlledburn-rs†, burnscars†, prefix-direct†, exact-feature†, terrio†, geos-grid |
| drive | 1 | SKV | 15.19 | 7.47 | prefix-map (P)† |
| drive | 4 | Direct | 49.22 | 7.71 | prefix-map (P)†, geos-grid†, exactcover†, burnscars†, controlledburn-rs†, prefix-direct†, exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster |
| drive | 4 | SKV | 15.73 | 7.71 | prefix-map (P)† |
| retail | 1 | Direct | 68.83 | 18.88 | prefix-map (P)†, terrio†, geos-grid, controlledburn-rs, burnscars, exactcover |
| retail | 1 | SKV | 41.85 | 18.88 | prefix-map (P)† |
| retail | 4 | Direct | 33.31 | 18.05 | prefix-map (P)†, terrio†, geos-grid, exactcover |
| retail | 4 | SKV | 24.84 | 18.05 | prefix-map (P)† |
| admin | 1 | Direct | 32.98 | 15.67 | burnscars†, controlledburn-rs†, exactcover†, geos-grid†, gdal-feature†, prefix-map (P)†, gdal-raster†, prefix-direct†, exact-raster (paired only) |
| admin | 1 | SKV | 34.54 | 15.67 | burnscars†, controlledburn-rs†, exactcover†, geos-grid†, gdal-feature†, prefix-map (P)†, gdal-raster†, prefix-direct†, exact-raster |
| admin | 4 | Direct | 18.58 | 11.32 | geos-grid†, burnscars†, exactcover†, controlledburn-rs† |
| admin | 4 | SKV | 20.44 | 11.32 | geos-grid†, burnscars†, exactcover†, controlledburn-rs† |
| hex | 1 | Direct | 102.70 | 36.90 | prefix-map (P)†, terrio†, exactcover†, controlledburn-rs†, burnscars† |
| hex | 1 | SKV | 72.63 | 36.90 | prefix-map (P)†, terrio† |
| hex | 4 | Direct | 52.73 | 35.21 | terrio†, prefix-map (P)†, exactcover |
| boxes | 1 | Direct | 84.01 | 38.73 | gdal-feature†, prefix-map (P)†, geos-grid†, exactcover†, gdal-raster |
| boxes | 1 | SKV | 74.44 | 38.73 | gdal-feature†, prefix-map (P)†, geos-grid, exactcover |

### Time through each of 25 individual responses · [response-3071aa4](data/recheck/public/geometry/measured/response-3071aa4)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| visit | 1 | Direct | 62.45 | 5.29 | prefix-map (P)†, terrio†, terrio-lazy†, cogzilla†, exact-feature†, gdal-feature-rows†, exact-raster |
| visit | 1 | SKV | 19.56 | 5.29 | prefix-map (P)† |
| visit | 1 | skarve-memory | 258.20 | 5.29 | prefix-map (P)†, terrio†, terrio-lazy†, cogzilla†, exact-feature†, gdal-feature-rows†, exact-raster†, prefix-ram† |
| visit | 4 | Direct | 64.79 | 5.18 | prefix-map (P)†, terrio†, terrio-lazy†, exact-feature†, cogzilla†, gdal-feature-rows†, prefix-ram† |
| visit | 4 | SKV | 19.17 | 5.18 | prefix-map (P)†, terrio† |
| visit | 4 | skarve-memory | 93.02 | 5.18 | prefix-map (P)†, terrio†, terrio-lazy†, exact-feature†, cogzilla†, gdal-feature-rows†, prefix-ram† |
| return | 1 | Direct | 14.35 | 5.14 | prefix-map (P)†, terrio-lazy† |
| return | 1 | SKV | 14.81 | 5.14 | prefix-map (P)†, terrio-lazy† |
| return | 1 | skarve-memory | 245.14 | 5.14 | prefix-map (P)†, terrio-lazy†, gdal-feature-rows†, exact-feature†, cogzilla†, terrio†, exact-raster†, prefix-ram† |
| return | 4 | Direct | 14.09 | 4.90 | prefix-map (P)†, terrio-lazy† |
| return | 4 | SKV | 14.57 | 4.90 | prefix-map (P)†, terrio-lazy† |
| return | 4 | skarve-memory | 86.44 | 4.90 | prefix-map (P)†, terrio-lazy†, gdal-feature-rows†, terrio†, exact-feature†, cogzilla†, prefix-ram† |

### Single-polygon and summary APIs · [carve](data/recheck/public/geometry/measured/carve)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 8.57 | 6.51 | terrio†, exact-feature, gdal-feature, cogzilla |
| three | 1 | skarve-carve | 7.49 | 6.51 | terrio† |
| three | 1 | skarve-rsi | 11.50 | 6.51 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 4 | Direct | 8.56 | 6.56 | terrio†, exact-feature†, gdal-feature, cogzilla |
| three | 4 | skarve-carve | 7.34 | 6.56 | terrio† |
| three | 4 | skarve-rsi | 11.44 | 6.56 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| thirty | 1 | Direct | 32.27 | 23.28 | terrio†, exact-feature† |
| thirty | 1 | skarve-carve | 28.37 | 23.28 | terrio†, exact-feature |
| thirty | 1 | skarve-rsi | 37.58 | 23.28 | terrio†, exact-feature†, exact-raster†, gdal-feature |
| thirty | 4 | Direct | 33.29 | 15.79 | gdal-feature†, exact-feature†, exact-raster†, terrio†, cogzilla |
| thirty | 4 | skarve-carve | 17.46 | 15.79 | gdal-feature†, exact-feature, exact-raster |
| thirty | 4 | skarve-rsi | 37.17 | 15.79 | gdal-feature†, exact-feature†, exact-raster†, terrio†, cogzilla† |
| drive | 1 | Direct | 46.92 | 33.09 | gdal-feature†, exact-feature†, terrio† |
| drive | 1 | skarve-carve | 52.95 | 33.09 | gdal-feature†, exact-feature†, terrio†, exact-raster† |
| drive | 1 | skarve-rsi | 76.93 | 33.09 | gdal-feature†, exact-feature†, terrio†, exact-raster†, cogzilla†, gdal-raster† |
| drive | 4 | Direct | 47.38 | 23.02 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster |
| drive | 4 | skarve-carve | 47.06 | 23.02 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster |
| drive | 4 | skarve-carve-skv | 26.14 | 23.02 | exact-raster† |
| drive | 4 | skarve-rsi | 76.57 | 23.02 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla† |
| retail | 1 | Direct | 70.19 | 47.91 | terrio†, gdal-feature (paired only) |
| retail | 1 | skarve-carve | 137.77 | 47.91 | terrio†, gdal-feature†, exact-feature†, exact-raster†, gdal-raster† |
| retail | 1 | skarve-carve-skv | 183.51 | 47.91 | terrio†, gdal-feature†, exact-feature†, exact-raster†, gdal-raster†, cogzilla† |
| retail | 1 | skarve-rsi | 236.75 | 47.91 | terrio†, gdal-feature†, exact-feature†, exact-raster†, gdal-raster†, cogzilla† |
| retail | 4 | Direct | 36.23 | 26.52 | terrio† |
| retail | 4 | SKV | 27.39 | 26.52 | terrio |
| retail | 4 | skarve-carve | 141.16 | 26.52 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |
| retail | 4 | skarve-carve-skv | 179.50 | 26.52 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature†, cogzilla† |
| retail | 4 | skarve-rsi | 235.45 | 26.52 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature†, cogzilla† |

### Persistent summary APIs · [carve-interactive](data/recheck/public/geometry/measured/carve-interactive)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| visit | 1 | Direct | 57.41 | 24.70 | terrio†, cogzilla†, exact-feature†, gdal-feature†, exact-raster |
| visit | 1 | skarve-rsi | 56.78 | 24.70 | terrio†, cogzilla†, exact-feature†, gdal-feature†, exact-raster |
| visit | 4 | Direct | 60.39 | 15.30 | terrio†, exact-feature†, cogzilla†, gdal-feature† |
| visit | 4 | SKV | 18.54 | 15.30 | terrio† |
| visit | 4 | skarve-rsi | 56.97 | 15.30 | terrio†, exact-feature†, cogzilla†, gdal-feature† |
| return | 1 | skarve-rsi | 29.10 | 16.32 | gdal-feature†, exact-feature†, cogzilla†, terrio† |
| return | 4 | skarve-rsi | 28.97 | 15.90 | terrio†, gdal-feature†, exact-feature†, cogzilla† |

### Package defaults · [defaults](data/recheck/public/defaults/measured/defaults)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 11.00 | 3.57 | cogzilla†, terrio |
| thirty | 4 | Direct | 38.94 | 25.47 | terrio†, cogzilla† |
| retail | 4 | Direct | 46.10 | 38.81 | terrio |

### Package defaults on additional geographic grids · [default-geo](data/recheck/public/defaults/measured/default-geo)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| drive | 4 | Direct | 56.35 | 40.54 | cogzilla†, terrio†, gdal-feature†, exact-feature |
| coast | 4 | Direct | 4.27 | 3.58 | terrio† |
| coast | 4 | SKV | 4.23 | 3.58 | terrio† |
| hex | 4 | Direct | 62.63 | 53.55 | terrio† |

### Prepared zones · [prepared](data/recheck/public/defaults/measured/prepared)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 10.68 | 9.46 | terrio† |
| thirty | 4 | Direct | 39.51 | 24.32 | gdal-feature†, exact-feature†, terrio†, exact-raster†, exactextractr |
| retail | 4 | Direct | 41.96 | 38.95 | terrio |

### Fresh processes with pandas preloaded · [cold](data/recheck/public/defaults/measured/cold)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 309.50 | 45.49 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| three | 4 | SKV | 299.59 | 45.49 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| thirty | 4 | Direct | 334.22 | 61.51 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| thirty | 4 | SKV | 304.13 | 61.51 | terrio†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster† |
| retail | 4 | Direct | 349.20 | 77.74 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |
| retail | 4 | SKV | 333.66 | 77.74 | terrio†, exact-raster†, gdal-feature†, gdal-raster†, exact-feature† |

### Two-CPU scaling · [scale-cpu](data/recheck/public/defaults/measured/scale-cpu)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 2 | Direct | 38.95 | 24.34 | terrio†, exact-feature†, exact-raster†, gdal-feature† |
| retail | 2 | Direct | 46.85 | 41.96 | terrio† |

### Records and import controls · [imports-warm](data/recheck/public/defaults/measured/imports-warm)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | skarve-preload | 10.03 | 10.03 | terrio |
| thirty | 1 | Direct | 36.87 | 34.12 | terrio |
| thirty | 1 | skarve-preload | 37.17 | 34.12 | terrio |
| thirty | 4 | Direct | 38.64 | 26.47 | gdal-feature-rows†, gdal-feature†, terrio†, exact-feature†, exact-raster† |
| thirty | 4 | skarve-preload | 38.24 | 26.47 | gdal-feature-rows†, gdal-feature†, terrio†, exact-feature†, exact-raster† |
| drive | 1 | Direct | 53.98 | 48.80 | gdal-feature†, gdal-feature-rows |
| drive | 1 | skarve-preload | 53.99 | 48.80 | gdal-feature†, gdal-feature-rows, exact-feature (paired only) |
| drive | 4 | Direct | 55.61 | 34.05 | exact-raster†, terrio†, gdal-feature, gdal-feature-rows, exact-feature |
| drive | 4 | skarve-preload | 55.50 | 34.05 | exact-raster†, terrio†, gdal-feature, gdal-feature-rows, exact-feature |
| admin | 1 | Direct | 37.00 | 27.33 | gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows† |
| admin | 1 | SKV | 39.63 | 27.33 | gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows† |
| admin | 1 | skarve-preload | 39.28 | 27.33 | gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows† |
| admin | 1 | skarve-preload-skv | 39.92 | 27.33 | gdal-feature†, gdal-raster†, gdal-feature-rows†, gdal-raster-rows† |
| boxes | 1 | Direct | 89.05 | 43.95 | gdal-feature†, gdal-raster |
| boxes | 1 | SKV | 79.64 | 43.95 | gdal-feature† |
| boxes | 1 | skarve-preload | 90.32 | 43.95 | gdal-feature†, gdal-raster |
| boxes | 1 | skarve-preload-skv | 79.84 | 43.95 | gdal-feature† |
| retail | 1 | Direct | 79.50 | 71.54 | terrio† |
| retail | 1 | skarve-preload | 79.24 | 71.54 | terrio† |
| retail | 4 | Direct | 45.49 | 41.91 | terrio |
| retail | 4 | skarve-preload | 45.47 | 41.91 | terrio |
| hex | 1 | Direct | 115.07 | 86.68 | terrio† |
| hex | 1 | skarve-preload | 115.65 | 86.68 | terrio† |
| hex | 4 | Direct | 62.58 | 45.80 | terrio† |
| hex | 4 | skarve-preload | 62.72 | 45.80 | terrio† |

### Fresh processes and import controls · [imports-cold](data/recheck/public/defaults/measured/imports-cold)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 47.23 | 45.91 | terrio |
| three | 4 | skarve-preload | 308.99 | 45.91 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows†, gdal-raster† |
| three | 4 | skarve-preload-skv | 300.84 | 45.91 | terrio†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster†, gdal-raster-rows†, gdal-raster† |
| thirty | 4 | Direct | 71.71 | 62.50 | terrio† |
| thirty | 4 | skarve-preload | 333.95 | 62.50 | terrio†, gdal-feature-rows†, exact-feature†, exact-raster†, gdal-feature†, gdal-raster-rows†, gdal-raster† |
| thirty | 4 | skarve-preload-skv | 303.55 | 62.50 | terrio†, gdal-feature-rows†, exact-feature†, exact-raster†, gdal-feature†, gdal-raster-rows†, gdal-raster† |
| retail | 4 | Direct | 85.92 | 77.42 | terrio† |
| retail | 4 | skarve-preload | 349.23 | 77.42 | terrio†, exact-raster†, gdal-feature-rows†, exact-feature†, gdal-feature†, gdal-raster†, gdal-raster-rows† |
| retail | 4 | skarve-preload-skv | 329.15 | 77.42 | terrio†, exact-raster†, gdal-feature-rows†, exact-feature†, gdal-feature†, gdal-raster†, gdal-raster-rows† |

### Exactextract with other Python readers · [pip-readers-3071aa4](data/recheck/public/defaults/measured/pip-readers-3071aa4)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 37.73 | 26.75 | exact-feature†, exact-raster†, rio-fiona-feature†, rio-pyogrio-feature†, rio-arrow-feature† |
| drive | 4 | Direct | 54.73 | 33.58 | exact-raster†, exact-feature |

### Current planar terra and R burns · [more-r](data/recheck/public/defaults/measured/more-r)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 38.43 | 26.60 | gdal-feature†, exact-feature†, exact-raster†, terrio†, controlledburn |
| drive | 4 | Direct | 55.15 | 34.07 | exact-raster†, terrio†, controlledburn†, gdal-feature, exact-feature |
| retail | 4 | Direct | 45.08 | 38.30 | terrio |
| hex | 4 | Direct | 63.81 | 46.00 | terrio† |

### Resident raster · [resident](data/recheck/public/methods/measured/resident)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 2.12 | 0.48 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| three | 4 | SKV | 2.59 | 0.48 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| thirty | 4 | SKV | 7.43 | 6.10 | terrio† |
| retail | 4 | Direct | 46.79 | 20.58 | terrio† |
| retail | 4 | SKV | 42.48 | 20.58 | terrio† |

### Sessions of 25 queries · [interactive](data/recheck/public/methods/measured/interactive)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| visit | 4 | Direct | 101.29 | 26.13 | terrio†, exact-feature†, gdal-feature†, cogzilla† |
| visit | 4 | SKV | 30.96 | 26.13 | terrio† |
| return | 4 | SKV | 25.00 | 24.95 | terrio |

### Local Sabre service · [service](data/recheck/public/methods/measured/service)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| drive | 4 | SKV | 24.12 | 17.85 | gdal-feature†, exact-feature† |
| admin | 4 | Direct | 33.20 | 30.59 | gdal-raster†, gdal-feature |
| admin | 4 | SKV | 34.06 | 30.59 | gdal-raster†, gdal-feature† |

### Environmental data and workload scale · [environment](data/recheck/public/methods/measured/environment)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| islands | 4 | SKV | 21.05 | 14.78 | gdal-feature†, gdal-raster†, exact-feature†, exact-raster† |
| weather | 4 | Direct | 4.32 | 3.22 | terrio† |
| weather | 4 | SKV | 4.58 | 3.22 | terrio† |
| scale16 | 4 | Direct | 66.88 | 26.46 | exact-raster†, terrio†, gdal-feature†, exact-feature†, gdal-raster†, cogzilla |
| scale64 | 4 | Direct | 83.91 | 33.99 | terrio†, exact-raster†, gdal-raster†, gdal-feature†, exact-feature† |

### 512 MiB RSS limit · [rss](data/recheck/public/methods/measured/rss)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 50.86 | 27.82 | gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, terrio† |
| thirty | 4 | skarve-preload | 50.83 | 27.82 | gdal-feature-rows†, gdal-feature†, exact-feature†, exact-raster†, terrio† |

### Estimated coverage · [sampling](data/recheck/public/methods/measured/sampling)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 12.60 | 11.31 | terrio |
| thirty | 4 | Direct | 50.52 | 27.70 | gdal-feature†, exact-feature†, terrio† |
| drive | 4 | Direct | 74.84 | 49.79 | terrio†, gdal-feature†, exact-feature† |

### Rectangular summed-area table · [rectangles](data/recheck/public/methods/measured/rectangles)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| boxes | 1 | Direct | 151.01 | 43.52 | numpy-integral (P)†, gdal-feature†, gdal-raster†, terrio† |
| boxes | 1 | SKV | 136.96 | 43.52 | numpy-integral (P)†, gdal-feature†, gdal-raster†, terrio |
| boxes | 4 | Direct | 53.75 | 43.04 | numpy-integral (P)† |
| boxes | 4 | SKV | 50.74 | 43.04 | numpy-integral (P)† |

### Four co-registered rasters together · [bundle](data/recheck/public/changing/measured/bundle)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| grid_boxes | 1 | Direct | 326.73 | 261.76 | terrio-reducer†, terrio |
| grid_boxes | 4 | Direct | 170.47 | 134.38 | terrio†, terrio-reducer |

### New rasters arriving on the same grid · [arrivals](data/recheck/public/changing/measured/arrivals)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| grid_admin | 1 | Direct | 547.66 | 411.17 | terrio-reducer† |
| grid_admin | 4 | Direct | 228.18 | 195.85 | terrio-reducer† |
| grid_boxes | 1 | Direct | 682.00 | 274.99 | terrio-reducer†, gdal-feature†, extractrs†, gdal-raster†, terrio† |
| grid_boxes | 4 | Direct | 237.56 | 161.96 | terrio-reducer† |

### Sparse coverage libraries · [sparse](data/recheck/public/coverage/measured/sparse)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 8.15 | 6.91 | terrio† |
| three | 4 | Direct | 8.12 | 6.94 | terrio† |
| thirty | 1 | Direct | 32.30 | 24.16 | terrio† |
| thirty | 4 | Direct | 33.54 | 17.60 | terrio†, gdal-feature†, burnscars†, controlledburn-rs†, exact-feature†, exact-raster†, exactcover†, controlledburn†, gridburn |
| drive | 1 | Direct | 48.13 | 37.55 | gdal-feature†, exactcover†, controlledburn-rs†, burnscars†, exact-feature†, terrio† |
| drive | 4 | Direct | 48.60 | 20.43 | exactcover†, burnscars†, controlledburn-rs†, exact-raster†, terrio†, gdal-feature†, controlledburn†, gridburn†, exact-feature†, gdal-raster |
| retail | 1 | Direct | 70.72 | 53.04 | terrio†, controlledburn-rs, exactcover, burnscars |
| retail | 4 | Direct | 37.61 | 29.48 | terrio†, exactcover, controlledburn-rs, burnscars |
| admin | 1 | Direct | 35.01 | 17.84 | burnscars†, controlledburn-rs†, exactcover†, gdal-feature†, gdal-raster†, controlledburn† |
| admin | 1 | SKV | 38.06 | 17.84 | burnscars†, controlledburn-rs†, exactcover†, gdal-feature†, gdal-raster†, controlledburn†, exact-raster |
| admin | 4 | Direct | 19.42 | 14.11 | burnscars†, exactcover†, controlledburn-rs† |
| admin | 4 | SKV | 19.56 | 14.11 | burnscars†, exactcover†, controlledburn-rs† |
| hex | 1 | Direct | 105.96 | 69.31 | terrio†, exactcover†, controlledburn-rs†, burnscars† |
| hex | 1 | SKV | 76.81 | 69.31 | terrio† |
| hex | 4 | Direct | 51.60 | 35.41 | terrio†, exactcover |
| boxes | 1 | Direct | 85.36 | 40.13 | gdal-feature†, exactcover†, gdal-raster |
| boxes | 1 | SKV | 77.08 | 40.13 | gdal-feature†, exactcover |

### In-memory population sums · [decoded](data/recheck/public/decoded/measured/decoded)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | skarve-array | 2.14 | 0.09 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 1 | skarve-array-frame | 2.39 | 0.09 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, gdal-feature-rows†, exact-feature†, gdal-feature† |
| three | 1 | skarve-array-xr | 3.40 | 0.09 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, gdal-feature-rows†, exact-feature†, gdal-feature†, exact-raster† |
| three | 4 | skarve-array | 2.13 | 0.09 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, exact-feature†, gdal-feature†, gdal-feature-rows† |
| three | 4 | skarve-array-frame | 2.48 | 0.09 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, exact-feature†, gdal-feature†, gdal-feature-rows† |
| three | 4 | skarve-array-xr | 3.52 | 0.09 | exactcover†, burnscars†, controlledburn-rs†, terrio†, exact-feature-array†, exact-raster-array†, exact-feature†, gdal-feature†, gdal-feature-rows†, exact-raster† |
| thirty | 1 | skarve-array | 4.05 | 0.97 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 1 | skarve-array-frame | 4.38 | 0.97 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 1 | skarve-array-xr | 5.27 | 0.97 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 4 | skarve-array | 4.29 | 0.98 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 4 | skarve-array-frame | 4.67 | 0.98 | burnscars†, controlledburn-rs†, exactcover† |
| thirty | 4 | skarve-array-xr | 5.59 | 0.98 | burnscars†, controlledburn-rs†, exactcover† |
| drive | 1 | skarve-array | 17.30 | 2.94 | exactcover†, controlledburn-rs†, burnscars† |
| drive | 1 | skarve-array-frame | 18.23 | 2.94 | exactcover†, controlledburn-rs†, burnscars†, gdal-feature, exact-raster-array, gdal-feature-rows |
| drive | 1 | skarve-array-xr | 18.62 | 2.94 | exactcover†, controlledburn-rs†, burnscars†, gdal-feature, exact-raster-array, gdal-feature-rows, exact-feature-array |
| drive | 4 | skarve-array | 17.61 | 1.62 | exactcover†, burnscars†, controlledburn-rs† |
| drive | 4 | skarve-array-frame | 18.62 | 1.62 | exactcover†, burnscars†, controlledburn-rs†, gdal-feature, exact-raster-array, gdal-feature-rows |
| drive | 4 | skarve-array-xr | 18.69 | 1.62 | exactcover†, burnscars†, controlledburn-rs†, gdal-feature, exact-raster-array, gdal-feature-rows, exact-feature-array (paired only) |
| retail | 1 | skarve-array | 41.97 | 9.50 | exactcover†, controlledburn-rs†, burnscars† |
| retail | 1 | skarve-array-frame | 43.85 | 9.50 | exactcover†, controlledburn-rs†, burnscars† |
| retail | 1 | skarve-array-xr | 43.19 | 9.50 | exactcover†, controlledburn-rs†, burnscars† |
| retail | 4 | skarve-array | 20.84 | 4.07 | exactcover†, burnscars†, controlledburn-rs† |
| retail | 4 | skarve-array-frame | 23.31 | 4.07 | exactcover†, burnscars†, controlledburn-rs†, terrio† |
| retail | 4 | skarve-array-xr | 22.17 | 4.07 | exactcover†, burnscars†, controlledburn-rs†, terrio |
| hex | 1 | skarve-array | 99.69 | 18.69 | exactcover†, controlledburn-rs†, burnscars†, terrio† |
| hex | 1 | skarve-array-frame | 101.95 | 18.69 | exactcover†, controlledburn-rs†, burnscars†, terrio† |
| hex | 1 | skarve-array-xr | 100.75 | 18.69 | exactcover†, controlledburn-rs†, burnscars†, terrio† |
| hex | 4 | skarve-array | 39.26 | 7.17 | exactcover†, burnscars†, controlledburn-rs†, terrio† |
| hex | 4 | skarve-array-frame | 41.70 | 7.17 | exactcover†, burnscars†, controlledburn-rs†, terrio† |
| hex | 4 | skarve-array-xr | 41.04 | 7.17 | exactcover†, burnscars†, controlledburn-rs†, terrio† |
| admin | 1 | skarve-array | 48.03 | 7.06 | controlledburn-rs†, burnscars†, exactcover†, gdal-raster†, gdal-feature†, gdal-raster-rows†, gdal-feature-rows†, terra-latest-grid† |
| admin | 1 | skarve-array-frame | 55.11 | 7.06 | controlledburn-rs†, burnscars†, exactcover†, gdal-raster†, gdal-feature†, gdal-raster-rows†, gdal-feature-rows†, terra-latest-grid†, exact-raster, exact-raster-array |
| admin | 1 | skarve-array-xr | 50.84 | 7.06 | controlledburn-rs†, burnscars†, exactcover†, gdal-raster†, gdal-feature†, gdal-raster-rows†, gdal-feature-rows†, terra-latest-grid† |
| admin | 4 | skarve-array | 30.86 | 3.75 | controlledburn-rs†, burnscars†, exactcover†, gdal-raster, gdal-feature |
| admin | 4 | skarve-array-frame | 34.01 | 3.75 | controlledburn-rs†, burnscars†, exactcover†, gdal-raster†, gdal-feature† |
| admin | 4 | skarve-array-xr | 27.69 | 3.75 | controlledburn-rs†, burnscars†, exactcover† |
| boxes | 1 | skarve-array | 123.18 | 16.94 | exactcover†, gdal-feature†, controlledburn-rs†, gdal-raster†, burnscars†, terrio† |
| boxes | 1 | skarve-array-frame | 126.80 | 16.94 | exactcover†, gdal-feature†, controlledburn-rs†, gdal-raster†, burnscars†, terrio† |
| boxes | 1 | skarve-array-xr | 124.32 | 16.94 | exactcover†, gdal-feature†, controlledburn-rs†, gdal-raster†, burnscars†, terrio† |
| boxes | 4 | skarve-array | 48.94 | 7.87 | exactcover†, burnscars†, controlledburn-rs†, gdal-feature† |
| boxes | 4 | skarve-array-frame | 51.93 | 7.87 | exactcover†, burnscars†, controlledburn-rs†, gdal-feature†, terrio |
| boxes | 4 | skarve-array-xr | 49.73 | 7.87 | exactcover†, burnscars†, controlledburn-rs†, gdal-feature† |

### In-memory five-statistic requests · [decoded-five](data/recheck/public/decoded/measured/decoded-five)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| coast | 1 | skarve-array | 4.00 | 3.27 | gdal-feature†, gdal-raster†, terrio†, exact-raster-array†, gdal-raster-rows, gdal-feature-rows, exact-feature-array, exact-raster |
| coast | 1 | skarve-array-frame | 4.52 | 3.27 | gdal-feature†, gdal-raster†, terrio†, exact-raster-array†, gdal-raster-rows†, gdal-feature-rows†, exact-feature-array†, exact-raster†, exact-feature |
| coast | 1 | skarve-array-xr | 5.29 | 3.27 | gdal-feature†, gdal-raster†, terrio†, exact-raster-array†, gdal-raster-rows†, gdal-feature-rows†, exact-feature-array†, exact-raster†, exact-feature† |
| coast | 4 | skarve-array | 4.20 | 2.96 | terrio†, gdal-feature†, gdal-raster†, exact-raster-array†, exact-feature-array, gdal-raster-rows†, exact-raster, exact-feature, gdal-feature-rows |
| coast | 4 | skarve-array-frame | 4.72 | 2.96 | terrio†, gdal-feature†, gdal-raster†, exact-raster-array†, exact-feature-array†, gdal-raster-rows†, exact-raster†, exact-feature, gdal-feature-rows† |
| coast | 4 | skarve-array-xr | 5.41 | 2.96 | terrio†, gdal-feature†, gdal-raster†, exact-raster-array†, exact-feature-array†, gdal-raster-rows†, exact-raster†, exact-feature†, gdal-feature-rows† |

### R raster and stars on decoded catchments · [decoded-r](data/recheck/public/decoded/measured/decoded-r)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | skarve-array | 2.20 | 0.49 | terrio†, exact-feature†, gdal-feature† |

### Reusable geometry weights · [operators](data/recheck/public/operators/measured/operators)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 38.29 | 19.21 | geohalo-ram (P)†, extractrs-ram (P)†, burnscars†, controlledburn-rs†, exactcover†, gdal-feature†, geohalo-npz (P)†, exact-feature†, exact-raster†, terrio†, pixtract |
| drive | 4 | Direct | 54.91 | 19.61 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exactcover†, burnscars†, controlledburn-rs†, exact-raster†, extractrs†, terrio†, burn-parquet-index (P)†, geohalo†, pixtract†, gdal-feature, exact-feature |
| retail | 4 | Direct | 44.49 | 38.12 | terrio, geohalo-ram (P), extractrs-ram (P) |
| admin | 4 | Direct | 21.09 | 1.87 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, burn-parquet-index (P)†, burnscars†, controlledburn-rs†, exactcover† |
| admin | 4 | SKV | 24.87 | 1.87 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, burn-parquet-index (P)†, burnscars†, controlledburn-rs†, exactcover†, extractrs (paired only) |
| hex | 4 | Direct | 63.48 | 43.43 | terrio†, geohalo-ram (P)†, extractrs-ram (P) |

### Fixed twenty-band SKV recipes · [gha-52344589593-161896314761](https://github.com/FlorentCf/skarve/actions/runs/52344589593/job/161896314761)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_20_three | 4 | SKV | 33.23 | 31.16 | terrio |
| brussels_20_three | 4 | skarve-skv-128r20 | 59.45 | 31.16 | terrio†, exact-feature†, gdal-feature† |
| brussels_20_thirty | 4 | skarve-skv-128r20 | 119.01 | 100.74 | terrio |
| brussels_20_stores | 4 | Direct | 131.55 | 89.55 | terrio† |
| brussels_20_stores | 4 | SKV | 169.14 | 89.55 | terrio† |
| brussels_20_stores | 4 | skarve-skv-128 | 98.97 | 89.55 | terrio† |
| brussels_20_stores | 4 | skarve-skv-256d | 158.23 | 89.55 | terrio† |
| brussels_20_stores | 4 | skarve-skv-128d1 | 91.07 | 89.55 | terrio |
| brussels_20_stores | 4 | skarve-skv-128r20 | 187.51 | 89.55 | terrio† |
| brussels_20_three | 1 | SKV | 64.01 | 60.24 | gdal-feature† |
| brussels_20_three | 1 | skarve-skv-128r20 | 66.30 | 60.24 | gdal-feature† |
| brussels_20_thirty | 1 | skarve-skv-128r20 | 284.01 | 232.11 | terrio†, exact-feature |
| brussels_20_stores | 1 | Direct | 209.74 | 186.92 | terrio† |
| brussels_20_stores | 1 | SKV | 272.44 | 186.92 | terrio†, gdal-feature† |
| brussels_20_stores | 1 | skarve-skv-256d | 217.76 | 186.92 | terrio† |
| brussels_20_stores | 1 | skarve-skv-128r20 | 219.59 | 186.92 | terrio†, gdal-feature |

### Fixed twenty-band SKV recipes · [gha-52344589593-161896315362](https://github.com/FlorentCf/skarve/actions/runs/52344589593/job/161896315362)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_20_three | 4 | SKV | 21.64 | 18.38 | terrio† |
| brussels_20_three | 4 | skarve-skv-128r20 | 34.00 | 18.38 | terrio†, exact-feature†, gdal-feature† |
| brussels_20_thirty | 4 | skarve-skv-128r20 | 66.94 | 59.64 | terrio |
| brussels_20_stores | 4 | Direct | 74.73 | 49.21 | terrio† |
| brussels_20_stores | 4 | SKV | 97.95 | 49.21 | terrio† |
| brussels_20_stores | 4 | skarve-skv-128 | 56.36 | 49.21 | terrio† |
| brussels_20_stores | 4 | skarve-skv-256d | 89.53 | 49.21 | terrio† |
| brussels_20_stores | 4 | skarve-skv-128d | 50.27 | 49.21 | terrio |
| brussels_20_stores | 4 | skarve-skv-128d1 | 50.96 | 49.21 | terrio |
| brussels_20_stores | 4 | skarve-skv-128d20 | 50.69 | 49.21 | terrio |
| brussels_20_stores | 4 | skarve-skv-128r20 | 103.77 | 49.21 | terrio† |
| brussels_20_three | 1 | SKV | 43.80 | 40.14 | gdal-feature |
| brussels_20_thirty | 1 | skarve-skv-128r20 | 162.15 | 158.33 | terrio |
| brussels_20_stores | 1 | SKV | 155.03 | 124.95 | terrio†, gdal-feature† |

### Full public replication · [gha-52347855936-161907548704](https://github.com/FlorentCf/skarve/actions/runs/52347855936/job/161907548704)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| thirty | 4 | Direct | 38.41 | 26.32 | exact-feature†, gdal-feature†, terrio†, exact-raster† |
| thirty | 1 | Direct | 36.88 | 35.79 | terrio |
| drive | 4 | Direct | 55.06 | 34.04 | exact-raster†, terrio†, gdal-feature, exact-feature |
| drive | 1 | Direct | 52.86 | 49.56 | gdal-feature |
| admin | 1 | Direct | 37.56 | 26.36 | gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 38.34 | 26.36 | gdal-feature†, gdal-raster† |
| boxes | 1 | Direct | 89.36 | 43.71 | gdal-feature†, gdal-raster |
| boxes | 1 | SKV | 78.90 | 43.71 | gdal-feature† |
| retail | 4 | Direct | 44.37 | 43.74 | terrio |
| retail | 1 | Direct | 79.22 | 74.11 | terrio |
| hex | 4 | Direct | 64.94 | 46.84 | terrio† |
| hex | 1 | Direct | 114.30 | 89.39 | terrio† |

### Full public replication · [gha-52347855936-161907549390](https://github.com/FlorentCf/skarve/actions/runs/52347855936/job/161907549390)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 10.46 | 9.23 | terrio† |
| three | 1 | Direct | 10.46 | 8.71 | terrio† |
| thirty | 4 | Direct | 43.31 | 22.73 | gdal-feature†, exact-feature†, exact-raster†, terrio†, exactextractr, cogzilla |
| thirty | 1 | Direct | 41.53 | 32.66 | terrio†, exact-feature, gdal-feature |
| drive | 4 | Direct | 62.86 | 31.47 | exact-raster†, terrio†, gdal-feature†, exact-feature†, exactextractr†, gdal-raster† |
| drive | 1 | Direct | 61.68 | 46.60 | gdal-feature†, exact-feature†, terrio†, exact-raster |
| admin | 1 | Direct | 43.55 | 30.08 | gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 46.93 | 30.08 | gdal-feature†, gdal-raster†, exact-raster |
| coast | 4 | Direct | 3.89 | 3.83 | terrio |
| coast | 4 | SKV | 4.00 | 3.83 | terrio |
| boxes | 1 | Direct | 109.24 | 47.97 | gdal-feature†, gdal-raster, terrio |
| boxes | 1 | SKV | 101.37 | 47.97 | gdal-feature†, gdal-raster |
| retail | 4 | Direct | 50.75 | 36.82 | terrio† |
| retail | 1 | Direct | 92.78 | 64.05 | terrio†, exact-raster |
| hex | 4 | Direct | 70.40 | 43.05 | terrio† |
| hex | 1 | Direct | 139.71 | 85.70 | terrio† |
| hex | 1 | SKV | 101.34 | 85.70 | terrio† |

### Live S3 with extra readers · [gha-52375011340-162000700153](https://github.com/FlorentCf/skarve/actions/runs/52375011340/job/162000700153)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| live_cover | 1 | skarve-https-tuned | 1,606.98 | 1,675.45 | terrio (paired only) |
| live_dem | 1 | skarve-https-default | 1,888.34 | 1,735.81 | terrio |
| live_dem | 1 | skarve-https-tuned | 1,990.37 | 1,735.81 | terrio† |

### Live S3 with extra readers · [gha-52375011340-162000700544](https://github.com/FlorentCf/skarve/actions/runs/52375011340/job/162000700544)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| live_cover | 1 | skarve-https-tuned | 1,464.02 | 1,439.58 | terrio |
| live_dem | 1 | skarve-https-default | 1,499.11 | 1,441.41 | terrio |
| live_dem | 1 | skarve-https-tuned | 1,525.51 | 1,441.41 | terrio |

### Brussels population replications · [gha-52363816878-161962311960](https://github.com/FlorentCf/skarve/actions/runs/52363816878/job/161962311960)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_1_three | 4 | Direct | 4.33 | 3.16 | terrio† |
| brussels_1_three | 4 | SKV | 4.30 | 3.16 | terrio† |
| brussels_20_three | 4 | SKV | 26.07 | 24.67 | terrio |
| brussels_20_three | 1 | SKV | 49.77 | 48.39 | gdal-feature |
| brussels_1_thirty | 4 | Direct | 10.48 | 10.01 | terrio |
| brussels_1_thirty | 4 | SKV | 10.02 | 10.01 | terrio |
| brussels_20_stores | 4 | Direct | 93.78 | 64.68 | terrio† |
| brussels_20_stores | 4 | SKV | 116.35 | 64.68 | terrio† |
| brussels_20_stores | 1 | SKV | 180.81 | 145.60 | terrio†, gdal-feature† |

### Brussels population replications · [gha-52363816878-161962312379](https://github.com/FlorentCf/skarve/actions/runs/52363816878/job/161962312379)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| brussels_1_three | 4 | Direct | 3.97 | 3.15 | terrio† |
| brussels_1_three | 4 | SKV | 3.94 | 3.15 | terrio† |
| brussels_1_three | 1 | Direct | 3.78 | 3.78 | terrio (paired only) |
| brussels_1_three | 1 | SKV | 3.79 | 3.78 | terrio |
| brussels_20_three | 4 | SKV | 24.98 | 21.35 | terrio† |
| brussels_1_thirty | 4 | Direct | 9.64 | 8.72 | terrio† |
| brussels_1_thirty | 4 | SKV | 8.93 | 8.72 | terrio |
| brussels_20_stores | 4 | Direct | 82.00 | 52.38 | terrio† |
| brussels_20_stores | 4 | SKV | 107.08 | 52.38 | terrio† |
| brussels_20_stores | 1 | SKV | 166.95 | 136.37 | terrio†, gdal-feature† |

### Native command replicas · [gha-52366246894-161970570296](https://github.com/FlorentCf/skarve/actions/runs/52366246894/job/161970570296)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| boxes | 1 | Direct | 114.21 | 87.19 | gdal-feature†, cpp-feature† |
| boxes | 1 | SKV | 108.80 | 87.19 | gdal-feature†, cpp-feature† |

### Native command replicas · [gha-52366246894-161970570485](https://github.com/FlorentCf/skarve/actions/runs/52366246894/job/161970570485)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| boxes | 1 | Direct | 113.90 | 87.64 | gdal-feature†, cpp-feature† |
| boxes | 1 | SKV | 108.94 | 87.64 | gdal-feature†, cpp-feature† |

### Three additional national WorldPop grids · [gha-52368062723-161976776858](https://github.com/FlorentCf/skarve/actions/runs/52368062723/job/161976776858)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 83.19 | 4.07 | prefix-map (P)†, gdal-feature†, prefix-direct†, exact-feature†, cogzilla†, terrio†, gdal-raster, exact-raster |
| cri_three | 4 | SKV | 5.15 | 4.07 | prefix-map (P)† |
| cri_three | 1 | Direct | 82.14 | 4.13 | prefix-map (P)†, terrio†, cogzilla†, prefix-direct†, exact-feature†, gdal-feature† |
| cri_three | 1 | SKV | 5.05 | 4.13 | prefix-map (P)† |
| cri_thirty | 4 | Direct | 84.78 | 4.29 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio† |
| cri_thirty | 4 | SKV | 13.24 | 4.29 | prefix-map (P)† |
| cri_thirty | 1 | Direct | 83.68 | 4.33 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature†, exact-feature† |
| cri_thirty | 1 | SKV | 13.05 | 4.33 | prefix-map (P)† |
| cri_stores | 4 | Direct | 63.71 | 24.80 | prefix-map (P)†, prefix-direct† |
| cri_stores | 4 | SKV | 24.50 | 24.80 | prefix-map (P) (paired only) |
| cri_stores | 1 | Direct | 124.28 | 24.52 | prefix-map (P)†, prefix-direct†, terrio† |
| cri_stores | 1 | SKV | 47.71 | 24.52 | prefix-map (P)† |
| lka_three | 4 | Direct | 38.91 | 4.00 | prefix-map (P)†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla |
| lka_three | 1 | Direct | 37.46 | 4.02 | prefix-map (P)† |
| lka_thirty | 4 | Direct | 54.28 | 4.17 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio† |
| lka_thirty | 4 | SKV | 12.46 | 4.17 | prefix-map (P)† |
| lka_thirty | 1 | Direct | 53.06 | 4.24 | prefix-map (P)†, terrio† |
| lka_thirty | 1 | SKV | 12.05 | 4.24 | prefix-map (P)† |
| lka_stores | 4 | Direct | 73.73 | 24.41 | prefix-map (P)†, prefix-direct†, terrio† |
| lka_stores | 4 | SKV | 29.43 | 24.41 | prefix-map (P) |
| lka_stores | 1 | Direct | 84.79 | 24.15 | prefix-map (P)†, prefix-direct†, terrio |
| lka_stores | 1 | SKV | 52.15 | 24.15 | prefix-map (P)† |
| mwi_three | 4 | Direct | 28.68 | 4.02 | prefix-map (P)†, exact-feature†, gdal-feature†, prefix-direct†, terrio†, cogzilla |
| mwi_three | 1 | Direct | 28.61 | 4.14 | prefix-map (P)†, exact-feature†, gdal-feature†, terrio†, prefix-direct†, cogzilla |
| mwi_thirty | 4 | Direct | 51.54 | 4.23 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio |
| mwi_thirty | 4 | SKV | 12.16 | 4.23 | prefix-map (P)† |
| mwi_thirty | 1 | Direct | 50.40 | 4.32 | prefix-map (P)†, terrio |
| mwi_thirty | 1 | SKV | 11.91 | 4.32 | prefix-map (P)† |
| mwi_stores | 4 | Direct | 54.35 | 24.61 | prefix-map (P)†, prefix-direct† |
| mwi_stores | 4 | SKV | 24.90 | 24.61 | prefix-map (P) |
| mwi_stores | 1 | Direct | 82.95 | 24.58 | prefix-map (P)†, prefix-direct† |
| mwi_stores | 1 | SKV | 49.90 | 24.58 | prefix-map (P)† |

### Three additional national WorldPop grids · [gha-52368062723-161976777387](https://github.com/FlorentCf/skarve/actions/runs/52368062723/job/161976777387)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 91.10 | 4.06 | prefix-map (P)†, prefix-direct†, exact-feature†, gdal-feature†, cogzilla†, terrio†, exact-raster†, gdal-raster† |
| cri_three | 4 | SKV | 5.44 | 4.06 | prefix-map (P)† |
| cri_three | 1 | Direct | 89.18 | 4.07 | prefix-map (P)†, terrio†, cogzilla†, prefix-direct†, exact-feature†, gdal-feature† |
| cri_three | 1 | SKV | 5.44 | 4.07 | prefix-map (P)† |
| cri_thirty | 4 | Direct | 92.24 | 4.18 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla†, exact-raster†, gdal-raster |
| cri_thirty | 4 | SKV | 13.39 | 4.18 | prefix-map (P)† |
| cri_thirty | 1 | Direct | 90.28 | 4.25 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature†, exact-feature† |
| cri_thirty | 1 | SKV | 13.28 | 4.25 | prefix-map (P)† |
| cri_stores | 4 | Direct | 61.37 | 24.51 | prefix-map (P)†, prefix-direct† |
| cri_stores | 1 | Direct | 128.56 | 24.11 | prefix-map (P)†, prefix-direct†, terrio†, gdal-feature† |
| cri_stores | 1 | SKV | 45.00 | 24.11 | prefix-map (P)† |
| lka_three | 4 | Direct | 41.11 | 3.90 | prefix-map (P)†, gdal-feature†, prefix-direct†, exact-feature†, cogzilla, terrio† |
| lka_three | 1 | Direct | 38.72 | 3.96 | prefix-map (P)†, terrio† |
| lka_thirty | 4 | Direct | 57.85 | 4.10 | prefix-map (P)†, gdal-feature†, prefix-direct†, exact-feature†, terrio† |
| lka_thirty | 4 | SKV | 13.01 | 4.10 | prefix-map (P)† |
| lka_thirty | 1 | Direct | 55.61 | 4.10 | prefix-map (P)†, terrio†, prefix-direct†, gdal-feature, exact-feature |
| lka_thirty | 1 | SKV | 12.81 | 4.10 | prefix-map (P)† |
| lka_stores | 4 | Direct | 73.18 | 24.37 | prefix-map (P)†, prefix-direct†, terrio† |
| lka_stores | 1 | Direct | 84.66 | 24.11 | prefix-map (P)†, prefix-direct†, terrio† |
| lka_stores | 1 | SKV | 49.40 | 24.11 | prefix-map (P)† |
| mwi_three | 4 | Direct | 30.32 | 3.98 | prefix-map (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_three | 1 | Direct | 30.26 | 4.17 | prefix-map (P)†, terrio†, exact-feature†, prefix-direct†, gdal-feature†, cogzilla† |
| mwi_thirty | 4 | Direct | 56.58 | 4.33 | prefix-map (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio† |
| mwi_thirty | 4 | SKV | 12.41 | 4.33 | prefix-map (P)† |
| mwi_thirty | 1 | Direct | 53.87 | 4.18 | prefix-map (P)†, terrio†, gdal-feature†, prefix-direct |
| mwi_thirty | 1 | SKV | 12.28 | 4.18 | prefix-map (P)† |
| mwi_stores | 4 | Direct | 67.00 | 24.62 | prefix-map (P)†, prefix-direct†, terrio |
| mwi_stores | 1 | Direct | 82.93 | 24.82 | prefix-map (P)†, prefix-direct†, terrio† |
| mwi_stores | 1 | SKV | 46.93 | 24.82 | prefix-map (P)† |

### WorldPop strips and paid tile conversion · [gha-52371896197-161989977825](https://github.com/FlorentCf/skarve/actions/runs/52371896197/job/161989977825)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 79.47 | 3.93 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, exact-feature†, gdal-feature†, cogzilla†, terrio†, exact-raster†, exact-raster-cog (P)†, gdal-raster†, gdal-raster-cog (P) |
| cri_three | 4 | SKV | 4.72 | 3.93 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P)† |
| cri_three | 4 | skarve-cog | 4.60 | 3.93 | prefix-map (P)†, terrio-cog (P)†, exact-feature-cog (P) |
| cri_thirty | 4 | Direct | 81.05 | 3.94 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla-cog (P)†, exact-raster†, cogzilla†, exact-raster-cog (P)†, gdal-raster |
| cri_thirty | 4 | SKV | 11.29 | 3.94 | prefix-map (P)†, terrio-cog (P) |
| cri_thirty | 4 | skarve-cog | 11.67 | 3.94 | prefix-map (P)†, terrio-cog (P) |
| cri_stores | 4 | Direct | 51.77 | 19.23 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio |
| lka_three | 4 | Direct | 35.86 | 3.47 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, exact-feature†, gdal-feature†, prefix-direct†, terrio†, cogzilla, exact-raster-cog (P)† |
| lka_thirty | 4 | Direct | 50.01 | 3.83 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, gdal-feature†, exact-feature†, prefix-direct†, terrio†, exact-raster-cog (P)†, cogzilla-cog (P)† |
| lka_thirty | 4 | SKV | 10.92 | 3.83 | prefix-map (P)†, terrio-cog (P)† |
| lka_thirty | 4 | skarve-cog | 11.31 | 3.83 | prefix-map (P)†, terrio-cog (P)† |
| lka_stores | 4 | Direct | 60.68 | 20.45 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio |
| mwi_three | 4 | Direct | 25.64 | 2.72 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, terrio†, gdal-feature†, exact-feature†, prefix-direct†, cogzilla† |
| mwi_thirty | 4 | Direct | 49.48 | 4.05 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla-cog (P)† |
| mwi_thirty | 4 | SKV | 10.53 | 4.05 | prefix-map (P)†, terrio-cog (P) |
| mwi_thirty | 4 | skarve-cog | 10.96 | 4.05 | prefix-map (P)†, terrio-cog (P)† |
| mwi_stores | 4 | Direct | 46.24 | 19.87 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio |

### WorldPop strips and paid tile conversion · [gha-52371896197-161989978230](https://github.com/FlorentCf/skarve/actions/runs/52371896197/job/161989978230)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| cri_three | 4 | Direct | 56.76 | 3.09 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla†, terrio†, exact-raster-cog (P)†, exact-raster†, gdal-raster, gdal-raster-cog (P) |
| cri_three | 4 | SKV | 3.69 | 3.09 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P) |
| cri_three | 4 | skarve-cog | 3.71 | 3.09 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P) |
| cri_thirty | 4 | Direct | 57.14 | 3.54 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla-cog (P)†, cogzilla†, exact-raster-cog (P), exact-raster |
| cri_thirty | 4 | SKV | 8.37 | 3.54 | prefix-map (P)†, terrio-cog (P) |
| cri_thirty | 4 | skarve-cog | 8.83 | 3.54 | prefix-map (P)†, terrio-cog (P)† |
| cri_stores | 4 | Direct | 36.50 | 13.43 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct, terrio |
| lka_three | 4 | Direct | 25.95 | 2.88 | terrio-cog (P)†, prefix-map (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, exact-feature†, gdal-feature†, prefix-direct†, terrio†, cogzilla†, exact-raster-cog (P)† |
| lka_thirty | 4 | Direct | 35.42 | 3.43 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, gdal-feature†, exact-feature†, prefix-direct†, terrio†, exact-raster-cog (P)†, cogzilla-cog (P)† |
| lka_thirty | 4 | SKV | 8.12 | 3.43 | prefix-map (P)†, terrio-cog (P)† |
| lka_thirty | 4 | skarve-cog | 8.60 | 3.43 | prefix-map (P)†, terrio-cog (P)† |
| lka_stores | 4 | Direct | 43.58 | 13.82 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio†, gdal-feature-cog (P) |
| mwi_three | 4 | Direct | 17.68 | 2.22 | terrio-cog (P)†, exact-feature-cog (P)†, gdal-feature-cog (P)†, prefix-map (P)†, cogzilla-cog (P)†, prefix-direct-cog (P)†, terrio†, exact-feature†, gdal-feature†, prefix-direct†, cogzilla† |
| mwi_thirty | 4 | Direct | 35.08 | 3.40 | prefix-map (P)†, terrio-cog (P)†, gdal-feature-cog (P)†, exact-feature-cog (P)†, prefix-direct-cog (P)†, prefix-direct†, gdal-feature†, exact-feature†, terrio†, cogzilla-cog (P)† |
| mwi_thirty | 4 | SKV | 7.79 | 3.40 | prefix-map (P)†, terrio-cog (P) |
| mwi_thirty | 4 | skarve-cog | 8.31 | 3.40 | prefix-map (P)†, terrio-cog (P)† |
| mwi_stores | 4 | Direct | 40.85 | 14.15 | terrio-cog (P)†, prefix-map (P)†, prefix-direct-cog (P)†, prefix-direct†, terrio† |

### Fixed zones and grids on other hosts · [gha-52389605944-162050560343](https://github.com/FlorentCf/skarve/actions/runs/52389605944/job/162050560343)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| admin | 4 | Direct | 29.68 | 2.21 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 4 | SKV | 32.03 | 2.21 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 1 | Direct | 56.19 | 2.23 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 60.86 | 2.23 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-feature†, gdal-raster†, exact-raster |
| drive | 4 | Direct | 81.28 | 20.32 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exact-raster†, extractrs†, terrio†, geohalo†, gdal-feature†, exact-feature†, gdal-raster† |
| drive | 4 | SKV | 25.66 | 20.32 | geohalo-ram (P)†, extractrs-ram (P) |
| drive | 1 | Direct | 79.16 | 47.41 | extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)†, gdal-feature†, exact-feature†, extractrs†, geohalo†, terrio† |
| retail | 4 | Direct | 60.36 | 41.12 | geohalo-ram (P)†, terrio†, extractrs-ram (P)†, geohalo-npz (P)† |
| retail | 4 | SKV | 43.58 | 41.12 | geohalo-ram (P) |
| retail | 1 | Direct | 119.38 | 78.59 | extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)†, terrio† |
| hex | 4 | Direct | 87.03 | 56.99 | geohalo-ram (P)†, terrio†, extractrs-ram (P)†, geohalo-npz (P)† |
| hex | 1 | Direct | 177.92 | 56.40 | geohalo-ram (P)†, geohalo-npz (P)†, extractrs-ram (P)†, terrio† |
| hex | 1 | SKV | 130.81 | 56.40 | geohalo-ram (P)†, geohalo-npz (P)†, extractrs-ram (P)†, terrio† |
| three | 4 | Direct | 13.33 | 11.19 | geohalo-ram (P)†, extractrs-ram (P)†, terrio†, geohalo-npz (P) |
| three | 1 | Direct | 13.29 | 11.15 | terrio†, extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P) |
| thirty | 4 | Direct | 55.22 | 19.77 | geohalo-ram (P)†, extractrs-ram (P)†, gdal-feature†, geohalo-npz (P)†, terrio†, exact-feature†, exact-raster†, extractrs† |
| thirty | 1 | Direct | 53.37 | 34.73 | geohalo-ram (P)†, extractrs-ram (P)†, terrio†, extractrs†, geohalo-npz (P), gdal-feature, exact-feature |
| boxes | 4 | Direct | 54.97 | 32.73 | geohalo-ram (P)†, extractrs-ram (P) |
| boxes | 4 | SKV | 52.22 | 32.73 | geohalo-ram (P)† |
| boxes | 1 | Direct | 146.31 | 50.27 | geohalo-ram (P)†, gdal-feature†, extractrs-ram (P)†, gdal-raster†, extractrs†, geohalo-npz (P)†, terrio |
| boxes | 1 | SKV | 130.11 | 50.27 | geohalo-ram (P)†, gdal-feature†, extractrs-ram (P)†, gdal-raster, extractrs, geohalo-npz (P) (paired only) |

### Fixed zones and grids on other hosts · [gha-52389605944-162050560966](https://github.com/FlorentCf/skarve/actions/runs/52389605944/job/162050560966)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| admin | 4 | Direct | 18.26 | 1.54 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)† |
| admin | 4 | SKV | 21.21 | 1.54 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs |
| admin | 1 | Direct | 33.61 | 1.66 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-feature†, gdal-raster†, exact-raster |
| admin | 1 | SKV | 35.16 | 1.66 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, extractrs†, gdal-feature†, gdal-raster†, exact-raster |
| drive | 4 | Direct | 47.95 | 12.44 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, exact-raster†, extractrs†, terrio†, geohalo†, gdal-feature†, exact-feature†, gdal-raster |
| drive | 4 | SKV | 15.46 | 12.44 | geohalo-ram (P)† |
| drive | 1 | Direct | 46.16 | 31.44 | extractrs-ram (P)†, geohalo-ram (P)†, geohalo-npz (P)†, gdal-feature†, exact-raster, exact-feature†, terrio†, extractrs |
| retail | 4 | Direct | 37.03 | 26.44 | geohalo-ram (P)†, terrio†, extractrs-ram (P)†, geohalo-npz (P) |
| retail | 1 | Direct | 68.36 | 48.21 | extractrs-ram (P)†, geohalo-ram (P)†, terrio†, geohalo-npz (P)† |
| hex | 4 | Direct | 52.17 | 35.03 | terrio†, geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P) |
| hex | 1 | Direct | 103.95 | 50.20 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, terrio† |
| hex | 1 | SKV | 77.85 | 50.20 | geohalo-ram (P)†, extractrs-ram (P)†, geohalo-npz (P)†, terrio† |
| three | 4 | Direct | 8.31 | 7.62 | terrio†, geohalo-ram (P), extractrs-ram (P) |
| three | 1 | Direct | 8.19 | 6.59 | terrio†, extractrs-ram (P), geohalo-ram (P) |
| thirty | 4 | Direct | 33.65 | 12.80 | geohalo-ram (P)†, extractrs-ram (P)†, gdal-feature†, exact-feature†, geohalo-npz (P)†, exact-raster†, terrio† |
| thirty | 1 | Direct | 32.45 | 23.52 | geohalo-ram (P)†, terrio† |
| boxes | 4 | Direct | 32.76 | 22.52 | geohalo-ram (P)† |
| boxes | 4 | SKV | 30.79 | 22.52 | geohalo-ram (P)† |
| boxes | 1 | Direct | 84.55 | 33.59 | geohalo-ram (P)†, gdal-feature†, extractrs-ram (P)† |
| boxes | 1 | SKV | 75.32 | 33.59 | geohalo-ram (P)†, gdal-feature†, extractrs-ram (P)† |

### Rust coverage versions and R binding · [gha-52387503463-162043404512](https://github.com/FlorentCf/skarve/actions/runs/52387503463/job/162043404512)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 1 | Direct | 9.96 | 9.77 | terrio |
| thirty | 4 | Direct | 37.58 | 23.72 | burnscars†, terrio†, controlledburn-rs†, controlledburn-033†, exactcover†, gdal-feature†, exact-feature†, exact-raster†, cbr† |
| thirty | 1 | Direct | 36.46 | 32.96 | terrio† |
| retail | 4 | Direct | 45.35 | 36.85 | terrio† |
| retail | 1 | Direct | 78.95 | 70.76 | terrio† |
| hex | 4 | Direct | 63.28 | 49.60 | terrio† |
| hex | 1 | Direct | 116.03 | 87.60 | terrio†, exactcover†, controlledburn-rs†, controlledburn-033†, burnscars |
| drive | 4 | Direct | 55.12 | 27.28 | exactcover†, burnscars†, controlledburn-rs†, controlledburn-033†, exact-raster†, cbr†, terrio†, gdal-feature†, exact-feature |
| drive | 1 | Direct | 53.91 | 47.80 | exactcover†, gdal-feature†, controlledburn-rs†, controlledburn-033†, burnscars†, cbr, exact-feature |
| boxes | 1 | Direct | 89.10 | 44.42 | gdal-feature†, gdal-raster, exactcover |
| boxes | 1 | SKV | 79.56 | 44.42 | gdal-feature† |
| admin | 4 | Direct | 24.50 | 15.68 | burnscars†, controlledburn-rs†, controlledburn-033†, exactcover†, cbr† |
| admin | 4 | SKV | 24.88 | 15.68 | burnscars†, controlledburn-rs†, controlledburn-033†, exactcover†, cbr† |
| admin | 1 | Direct | 38.21 | 19.37 | controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exactcover†, gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 39.02 | 19.37 | controlledburn-rs†, controlledburn-033†, burnscars†, cbr†, exactcover†, gdal-feature†, gdal-raster† |

### Rust coverage versions and R binding · [gha-52387503463-162043405260](https://github.com/FlorentCf/skarve/actions/runs/52387503463/job/162043405260)

| ID | CPUs | Skarve | ms | Lowest rival ms | Rivals in median-time order |
| --- | --- | --- | --- | --- | --- |
| three | 4 | Direct | 8.64 | 7.40 | terrio† |
| three | 1 | Direct | 8.88 | 6.98 | terrio† |
| thirty | 4 | Direct | 34.79 | 18.09 | terrio†, gdal-feature†, burnscars†, controlledburn-033†, controlledburn-rs†, exact-feature†, exact-raster†, exactcover†, cbr† |
| thirty | 1 | Direct | 33.61 | 25.11 | terrio† |
| retail | 4 | Direct | 38.28 | 28.49 | terrio†, exactcover, controlledburn-033, burnscars, controlledburn-rs |
| retail | 1 | Direct | 73.03 | 53.43 | terrio†, controlledburn-rs, controlledburn-033, exactcover, burnscars |
| hex | 4 | Direct | 51.26 | 36.73 | terrio† |
| hex | 1 | Direct | 109.63 | 71.50 | terrio†, exactcover†, controlledburn-rs†, controlledburn-033†, burnscars† |
| hex | 1 | SKV | 79.29 | 71.50 | terrio† |
| drive | 4 | Direct | 50.58 | 21.64 | exactcover†, burnscars†, controlledburn-rs†, controlledburn-033†, exact-raster†, terrio†, cbr†, gdal-feature†, exact-feature†, exactextractr, gdal-raster |
| drive | 1 | Direct | 48.49 | 40.26 | exactcover†, gdal-feature†, controlledburn-033†, controlledburn-rs†, burnscars†, exact-raster†, exact-feature†, terrio† |
| boxes | 1 | Direct | 88.67 | 41.49 | gdal-feature†, exactcover†, gdal-raster |
| boxes | 1 | SKV | 78.86 | 41.49 | gdal-feature†, exactcover |
| admin | 4 | Direct | 20.00 | 16.95 | controlledburn-033†, controlledburn-rs†, burnscars†, exactcover† |
| admin | 4 | SKV | 21.05 | 16.95 | controlledburn-033†, controlledburn-rs†, burnscars†, exactcover†, cbr |
| admin | 1 | Direct | 38.13 | 18.10 | controlledburn-rs†, burnscars†, controlledburn-033†, exactcover†, cbr†, gdal-feature†, gdal-raster† |
| admin | 1 | SKV | 39.87 | 18.10 | controlledburn-rs†, burnscars†, controlledburn-033†, exactcover†, cbr†, gdal-feature†, gdal-raster†, exact-raster |
