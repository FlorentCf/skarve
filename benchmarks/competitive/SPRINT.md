# Which rivals were over 5% faster on `3071aa4`?

[Every qualifying pair](sprint_targets.csv) · [Other clocks and session prefixes](sprint_clocks.csv)

The threshold is the [registered](registration.json) paired median of rival time divided by Skarve time below 1/1.05. The CSV retains the full recorded precision, the two individual median times in milliseconds and a separate flag for more than 5% less elapsed time (ratio below 0.95). Only complete, eligible planar fractional pairs enter this list. Each cell fixes the worker, study, workload, CPU budget and Skarve path. Each qualifying rival gets its own row.

**Registered.** 30 of 248 eligible external pairs met the speed threshold in 16 cells. 26 were supported losses under the simultaneous rule. Only the selected stage counts. A point estimate alone is a profiling target.

**Descriptive.** 2215 of 12176 eligible external pairs met the threshold in 637 cells. These include replication workers, access modes and specialists with different preparation costs. Keep each worker and timing boundary separate. Compare the build columns before extrapolating to one-off work. Session clocks include preparation where applicable.

**Interpretation.** The end-to-end clocks do not identify a dominant cause. Each bottleneck is a hypothesis to test. The CSV includes a specific check on each row. In particular, single-feature and remote calls may be limited by reduction, storage or request scheduling. No cross-host timing ratios are used. The second CSV adds 5382 qualifying secondary observations on overlapping calls. They are separate from the main counts. The evidence and record columns identify the CSV and one-based data row in the [export](data/recheck/export). See the [release verdict](RECHECK.md) for scope and exclusions.

## Selected registered comparisons

| Workload | CPUs | Pairs | Target | Rival | Skarve ms | Rival ms | Ratio | Decision | Profile first |
|---|---:|---:|---|---|---:|---:|---:|---|---|
| three | 1 | 21 | skarve | terrio | 10.7417 | 9.1215 | 0.85254 | loss | LZW/strip decode |
| thirty | 4 | 21 | skarve | exact-feature | 44.8821 | 23.7477 | 0.53077 | loss | LZW/strip decode |
| thirty | 4 | 21 | skarve | exact-raster | 44.8821 | 24.8229 | 0.55377 | loss | LZW/strip decode |
| thirty | 4 | 21 | skarve | gdal-feature | 44.8821 | 23.2685 | 0.51642 | loss | LZW/strip decode |
| thirty | 4 | 21 | skarve | terrio | 44.8821 | 26.1012 | 0.57356 | loss | LZW/strip decode |
| thirty | 1 | 21 | skarve | terrio | 42.4675 | 33.5148 | 0.78931 | loss | LZW/strip decode |
| drive | 4 | 21 | skarve | exact-feature | 63.5352 | 49.1977 | 0.77434 | loss | multi-core scaling |
| drive | 4 | 21 | skarve | exact-raster | 63.5352 | 32.3639 | 0.51033 | loss | multi-core scaling |
| drive | 4 | 21 | skarve | gdal-feature | 63.5352 | 45.7683 | 0.71983 | loss | multi-core scaling |
| drive | 4 | 21 | skarve | gdal-raster | 63.5352 | 56.0085 | 0.87928 | loss | multi-core scaling |
| drive | 4 | 21 | skarve | exactextractr | 63.5352 | 53.6513 | 0.84213 | inconclusive | multi-core scaling |
| drive | 4 | 21 | skarve | terrio | 63.5352 | 41.8535 | 0.65867 | loss | multi-core scaling |
| drive | 1 | 21 | skarve | exact-feature | 62.1273 | 43.6324 | 0.70245 | loss | per-feature geometry/check |
| drive | 1 | 21 | skarve | exact-raster | 62.1273 | 49.8423 | 0.80296 | inconclusive | per-feature geometry/check |
| drive | 1 | 21 | skarve | gdal-feature | 62.1273 | 46.7818 | 0.75186 | loss | per-feature geometry/check |
| drive | 1 | 21 | skarve | terrio | 62.1273 | 56.2337 | 0.90021 | loss | per-feature geometry/check |
| admin | 1 | 21 | skarve | gdal-feature | 46.6952 | 30.3814 | 0.65055 | loss | per-feature geometry/check |
| admin | 1 | 21 | skarve | gdal-raster | 46.6952 | 30.4169 | 0.65385 | loss | per-feature geometry/check |
| admin | 1 | 21 | skarve-skv | gdal-feature | 47.1827 | 30.3814 | 0.64552 | loss | per-feature geometry/check |
| admin | 1 | 21 | skarve-skv | gdal-raster | 47.1827 | 30.4169 | 0.65015 | loss | per-feature geometry/check |
| boxes | 1 | 21 | skarve | gdal-feature | 113.8377 | 49.6788 | 0.43498 | loss | per-feature geometry/check |
| boxes | 1 | 21 | skarve | gdal-raster | 113.8377 | 99.6428 | 0.87426 | loss | per-feature geometry/check |
| boxes | 1 | 21 | skarve-skv | gdal-feature | 101.8676 | 49.6788 | 0.48700 | loss | per-feature geometry/check |
| retail | 4 | 21 | skarve | terrio | 49.0663 | 36.2389 | 0.76834 | inconclusive | LZW/strip decode |
| retail | 1 | 21 | skarve | terrio | 92.7518 | 67.8269 | 0.73086 | loss | LZW/strip decode |
| hex | 4 | 21 | skarve | terrio | 68.7377 | 43.0571 | 0.63342 | loss | per-feature geometry/check |
| hex | 1 | 21 | skarve | terrio | 139.6054 | 86.3042 | 0.61821 | loss | per-feature geometry/check |
| hex | 1 | 21 | skarve-skv | terrio | 101.4838 | 86.3042 | 0.84635 | loss | per-feature geometry/check |
| three | 4 | 31 | skarve | terrio | 10.5735 | 9.3581 | 0.88686 | loss | LZW/strip decode |
| thirty | 4 | 31 | skarve | exactextractr | 44.0726 | 39.6154 | 0.88336 | inconclusive | LZW/strip decode |

## Descriptive targets by rival

For orientation, each line shows the lowest observed paired ratio for that project. The counts include its other settings, hosts and workload matches. These extremes are selected after measurement. They do not rank projects.

| Project | Pairs | Series | Case | CPUs | Target | Rival | Skarve ms | Rival ms | Ratio | Profile first |
|---|---:|---|---|---:|---|---|---:|---:|---:|---|
| Boundary integral | 255 | response-3071aa4 | visit | 1 | skarve-memory | prefix-map | 258.1965 | 5.2943 | 0.02047 | per-feature geometry/check |
| burnscars | 77 | decoded | three | 4 | skarve-array-xr | burnscars | 3.5197 | 0.1239 | 0.03517 | per-feature geometry/check |
| cbr | 10 | gha-52387503463-162043404512 | admin | 1 | skarve-skv | cbr | 39.0187 | 21.8525 | 0.56283 | per-feature geometry/check |
| Cogzilla | 96 | gha-52371896197-161989977825 | cri_three | 4 | skarve | cogzilla-cog | 79.4733 | 5.4581 | 0.06890 | LZW/strip decode |
| controlledburn | 6 | sparse | admin | 1 | skarve-skv | controlledburn | 38.0607 | 27.4882 | 0.73013 | per-feature geometry/check |
| controlledburn-rs | 95 | decoded | three | 1 | skarve-array-xr | controlledburn-rs | 3.4029 | 0.1556 | 0.04342 | per-feature geometry/check |
| exactcover | 82 | decoded | three | 4 | skarve-array-xr | exactcover | 3.5197 | 0.0878 | 0.02510 | per-feature geometry/check |
| exactextract CLI and library | 6 | gha-52366246894-161970570296 | boxes | 1 | skarve | cpp-feature | 114.2103 | 98.2190 | 0.85981 | per-feature geometry/check |
| exactextract Python | 425 | gha-52371896197-161989977825 | cri_three | 4 | skarve | exact-feature-cog | 79.4733 | 4.3342 | 0.05447 | LZW/strip decode |
| exactextractr | 3 | gha-52347855936-161907549390 | drive | 4 | skarve | exactextractr | 62.8617 | 51.6961 | 0.82197 | multi-core scaling |
| extractrs | 49 | gha-52389605944-162050560343 | admin | 1 | skarve-skv | extractrs-ram | 60.8613 | 2.5695 | 0.04146 | fixed-polygon reuse |
| GDAL burn | 3 | operators | admin | 4 | skarve-skv | burn-parquet-index | 24.8712 | 8.0583 | 0.32320 | fixed-polygon reuse |
| GDAL raster zonal-stats | 503 | gha-52371896197-161989977825 | cri_three | 4 | skarve | gdal-feature-cog | 79.4733 | 4.8303 | 0.06076 | LZW/strip decode |
| GeoHalo | 78 | gha-52389605944-162050560343 | admin | 1 | skarve-skv | geohalo-ram | 60.8613 | 2.2250 | 0.03659 | fixed-polygon reuse |
| GEOS GridIntersection | 27 | planar | drive | 4 | skarve | geos-grid | 49.2151 | 19.3647 | 0.39231 | multi-core scaling |
| gridburn | 2 | sparse | drive | 4 | skarve | gridburn | 48.6045 | 39.7277 | 0.81807 | multi-core scaling |
| pixtract | 1 | operators | drive | 4 | skarve | pixtract | 54.9122 | 47.3471 | 0.86479 | per-feature geometry/check |
| Summed-area table | 4 | rectangles | boxes | 1 | skarve | numpy-integral | 151.0070 | 43.5157 | 0.28916 | per-feature geometry/check |
| terra | 3 | decoded | admin | 1 | skarve-array-frame | terra-latest-grid | 55.1106 | 44.2162 | 0.79590 | per-feature geometry/check |
| Terrio | 485 | response-3071aa4 | return | 1 | skarve-memory | terrio-lazy | 245.1362 | 10.6969 | 0.04322 | fixed-polygon reuse |
| Terrio.ZonalReducer | 5 | arrivals | grid_boxes | 1 | skarve | terrio-reducer | 682.0044 | 274.9877 | 0.40071 | fixed-polygon reuse |
