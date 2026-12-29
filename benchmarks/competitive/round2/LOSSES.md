# All median losses above 5%

[All qualifying comparisons](export/losses.csv) · [Registered stages](export/registered-stages.csv) · [Four-call details](export/comparisons.csv) · [Admin details](export/admin-pairs.csv) · [Exclusions](export/exclusions.csv)

A rival qualifies where the paired median rival time divided by target time is below 20/21. This includes inconclusive signals. A formal loss needs the simultaneous upper limit below 20/21. Prefix, reuse, build, conversion-inclusive and bundle observations can overlap the same physical trials. Counts for those clocks describe different questions and cannot be summed as workloads.

## Registered and specialist external losses

None.

## Registered internal losses

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Simultaneous limits | Rounds | Decision |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| boxes | 1 | SKV | Direct | query | 1 | 26.651073 | 21.692212 | 0.8158688 | 0.80134–0.83954 | 21 | loss |

SKV versus Direct compares one query with the conversion already paid. The [registered report](REGISTERED.md) lists any additional observations on unselected stages.

## Other TIFF plan signals

These pointwise results cover early calls, steady reuse, arrivals and four-layer bundles. A zero horizon denotes the median of increments two through four. Increment prices one additional layer on the sequential arrivals panel. The formal four-call comparisons above are omitted from this table.

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Pointwise limits | Rounds | Direction |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| thirty | 4 | Plan | GeoHalo RAM | reuse | — | 20.024227 | 18.611566 | 0.9332772 | 0.91654–0.94620 | 21 | loss |
| thirty | 4 | Plan | geohalo-npz | reuse | — | 20.024227 | 18.257201 | 0.9131934 | 0.90601–0.92123 | 21 | loss |
| drive | 4 | Plan | GeoHalo RAM | reuse | — | 20.201140 | 18.511539 | 0.9144123 | 0.90114–0.92367 | 21 | loss |
| drive | 4 | Plan | geohalo-npz | reuse | — | 20.201140 | 18.349505 | 0.9092733 | 0.89962–0.92924 | 21 | loss |
| admin | 4 | Plan | Terrio.ZonalReducer | reuse | — | 1.241672 | 0.982905 | 0.7879356 | 0.76609–0.80185 | 21 | loss |
| drive | 1 | Plan | Terrio.ZonalReducer | reuse | — | 36.033337 | 32.757788 | 0.9090316 | 0.89817–0.91757 | 21 | loss |
| admin | 1 | Plan | Terrio.ZonalReducer | reuse | — | 1.241862 | 1.132807 | 0.9062312 | 0.89565–0.92295 | 21 | loss |

## What if the first request pays for SKV?

Charging conversion once puts 89 of 124 eligible external pairs below 20/21. These are descriptive first-use prices on the 21-round stage. They reuse the registered query observations and do not enter the formal ledger. The [sensitivity file](export/conversion.csv) includes every rival, the separate build samples’ range and the first request that sustains a lead through the observed horizon.

Loss signals by workload appear below. The numerator counts rivals that meet the threshold. The worst ratio is the lowest paired ratio among eligible rivals, charging one median build fee.

| Case | CPUs | Signals | Paid SKV ms | Rival | Rival ms | Worst ratio | Faster by over 5% |
|---|---:|---:|---:|---|---:|---:|---|
| three | 1 | 7/7 | 268.04926 | terrio | 8.85974 | 0.033059 | terrio, exact-feature, GDAL feature, cogzilla, exactextractr, exact-raster, GDAL raster |
| three | 4 | 7/7 | 162.83035 | terrio | 9.25835 | 0.056799 | terrio, exact-feature, GDAL feature, cogzilla, exact-raster, exactextractr, GDAL raster |
| thirty | 1 | 7/7 | 271.02636 | terrio | 32.66461 | 0.120503 | terrio, exact-feature, GDAL feature, exactextractr, exact-raster, cogzilla, GDAL raster |
| thirty | 4 | 7/7 | 163.53376 | GDAL feature | 22.85161 | 0.139783 | GDAL feature, exact-feature, exact-raster, terrio, exactextractr, cogzilla, GDAL raster |
| retail | 1 | 7/7 | 301.36822 | terrio | 65.09380 | 0.215643 | terrio, exact-raster, GDAL feature, exact-feature, GDAL raster, exactextractr, cogzilla |
| retail | 4 | 6/7 | 174.83049 | terrio | 36.09486 | 0.205848 | terrio, exact-raster, GDAL raster, GDAL feature, exact-feature, exactextractr |
| hex | 1 | 5/7 | 313.75566 | terrio | 84.32214 | 0.268240 | terrio, GDAL feature, GDAL raster, exact-raster, exact-feature |
| hex | 4 | 1/7 | 182.21989 | terrio | 43.13150 | 0.236563 | terrio |
| drive | 1 | 7/7 | 280.49442 | exact-feature | 43.24319 | 0.154106 | exact-feature, GDAL feature, terrio, exact-raster, exactextractr, GDAL raster, cogzilla |
| drive | 4 | 7/7 | 166.99620 | exact-raster | 31.50244 | 0.188430 | exact-raster, terrio, GDAL feature, exact-feature, exactextractr, GDAL raster, cogzilla |
| admin | 1 | 0/7 | 23.42429 | GDAL raster | 29.97736 | 1.282648 | — |
| admin | 4 | 0/7 | 13.66848 | GDAL raster | 30.04354 | 2.193421 | — |
| coast | 1 | 5/7 | 7.83391 | terrio | 4.18406 | 0.534901 | terrio, GDAL feature, GDAL raster, exact-raster, exact-feature |
| coast | 4 | 5/7 | 7.51991 | terrio | 4.13627 | 0.550683 | terrio, GDAL feature, exact-raster, exact-feature, GDAL raster |
| landsat | 1 | 6/6 | 343.13915 | terrio | 49.91876 | 0.145504 | terrio, GDAL feature, exact-feature, exact-raster, GDAL raster, exactextractr |
| landsat | 4 | 6/6 | 222.38257 | terrio | 26.78110 | 0.120428 | terrio, GDAL feature, exact-feature, exact-raster, GDAL raster, exactextractr |
| boxes | 1 | 3/7 | 146.63933 | GDAL feature | 48.31053 | 0.329943 | GDAL feature, GDAL raster, terrio |
| boxes | 4 | 3/7 | 84.61334 | terrio | 50.62647 | 0.595895 | terrio, GDAL raster, GDAL feature |

## Additional fixed, sequential and bundle comparisons

The complete file includes controls against other Skarve paths and previous builds. The table gives every external signal grouped by price. Each group links back to a unique set of rows via scope, panel, target and clock in the [loss file](export/losses.csv).

| Panel | Target | Clock | Signals | Pointwise losses | Readers | Worst case | CPUs | Call | Rival | Ratio |
|---|---|---|---:|---:|---|---|---:|---:|---|---:|
| arrivals | Direct | increment | 11 | 11 | GeoHalo RAM, Terrio.ZonalReducer, geohalo-npz | grid_admin | 1 | 2 | Terrio.ZonalReducer | 0.569168 |
| arrivals | Disk plan + ID check | total | 4 | 4 | GDAL feature, Terrio.ZonalReducer, terrio | grid_boxes | 4 | 1 | terrio | 0.648193 |
| bundle | Disk plan + ID check | total | 1 | 1 | terrio | grid_boxes | 4 | 4 | terrio | 0.832036 |
| fixed | SKV | all-in | 238 | 236 | GeoHalo RAM, Terrio.ZonalReducer, extractrs, extractrs RAM, geohalo, geohalo-npz, terrio | three | 1 | 1 | Terrio.ZonalReducer | 0.031802 |
| fixed | SKV | query | 3 | 3 | extractrs RAM | admin | 1 | 4 | extractrs RAM | 0.454454 |
| fixed | SKV | reuse | 10 | 10 | GeoHalo RAM, Terrio.ZonalReducer, extractrs RAM, geohalo-npz | admin | 1 | 0 | Terrio.ZonalReducer | 0.059123 |
| fixed | Direct | reuse | 19 | 19 | GeoHalo RAM, Terrio.ZonalReducer, extractrs RAM, geohalo-npz | admin | 1 | 0 | Terrio.ZonalReducer | 0.058926 |
| fixed | Direct | total | 6 | 6 | Terrio.ZonalReducer, extractrs RAM | admin | 1 | 4 | extractrs RAM | 0.457779 |
| fixed | Plan | reuse | 7 | 7 | GeoHalo RAM, Terrio.ZonalReducer, geohalo-npz | admin | 4 | 0 | Terrio.ZonalReducer | 0.787936 |
| fixed | Disk plan + ID check | reuse | 7 | 7 | GeoHalo RAM, Terrio.ZonalReducer, geohalo-npz | admin | 4 | 0 | Terrio.ZonalReducer | 0.774060 |
| fixed | Disk plan + ID check | total | 11 | 10 | Terrio.ZonalReducer, extractrs, extractrs RAM, terrio | three | 1 | 1 | Terrio.ZonalReducer | 0.778217 |
| fixed | Plan on SKV | all-in | 230 | 227 | GeoHalo RAM, Terrio.ZonalReducer, extractrs, extractrs RAM, geohalo, geohalo-npz, terrio | three | 1 | 1 | Terrio.ZonalReducer | 0.031743 |
| fixed | Plan on SKV | reuse | 6 | 6 | GeoHalo RAM, Terrio.ZonalReducer, geohalo-npz | admin | 4 | 0 | Terrio.ZonalReducer | 0.646343 |

Internal signals by path or earlier object are included in the CSV. Other 23155a0 paths account for 1065 rows. Earlier builds account for 151 rows.

## Same-worker Rwanda diagnostic

The complete file includes controls against other Skarve paths and previous builds. The table gives every external signal grouped by price. Each group links back to a unique set of rows via scope, panel, target and clock in the [loss file](export/losses.csv).

| Panel | Target | Clock | Signals | Pointwise losses | Readers | Worst case | CPUs | Call | Rival | Ratio |
|---|---|---|---:|---:|---|---|---:|---:|---|---:|
| fixed | SKV | all-in | 4 | 4 | extractrs RAM | admin | 1 | 4 | extractrs RAM | 0.448423 |
| fixed | SKV | query | 3 | 3 | extractrs RAM | admin | 1 | 4 | extractrs RAM | 0.488784 |
| fixed | SKV | reuse | 6 | 6 | GeoHalo RAM, Terrio.ZonalReducer, extractrs RAM | admin | 1 | 0 | Terrio.ZonalReducer | 0.067033 |
| fixed | Direct | reuse | 6 | 6 | GeoHalo RAM, Terrio.ZonalReducer, extractrs RAM | admin | 1 | 0 | Terrio.ZonalReducer | 0.067421 |
| fixed | Direct | total | 3 | 3 | extractrs RAM | admin | 1 | 4 | extractrs RAM | 0.487497 |
| fixed | Native disk plan | reuse | 2 | 1 | Terrio.ZonalReducer | admin | 4 | 0 | Terrio.ZonalReducer | 0.891313 |
| fixed | Plan | reuse | 1 | 0 | Terrio.ZonalReducer | admin | 4 | 0 | Terrio.ZonalReducer | 0.946002 |
| fixed | Plan on SKV | reuse | 2 | 2 | Terrio.ZonalReducer | admin | 4 | 0 | Terrio.ZonalReducer | 0.751114 |
| primary | SKV | all-in | 2 | 2 | controlledburn-033, controlledburn-rs | admin | 1 | 1 | controlledburn-rs | 0.900525 |
| primary | Plan on SKV | all-in | 2 | 2 | controlledburn-033, controlledburn-rs | admin | 1 | 1 | controlledburn-rs | 0.874425 |

Internal signals by path or earlier object are included in the CSV. Other 23155a0 paths account for 144 rows. Earlier builds account for 37 rows.

## Four-call signals on other paths

These totals use the existing file. They cover reopening the source without a plan, plans on SKV and the archived disk adapter. See the [loss CSV](export/losses.csv) for each separate conversion-inclusive signal.

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Pointwise limits | Rounds | Direction |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| hex | 1 | Direct | Terrio.ZonalReducer | total | 4 | 321.097815 | 261.762061 | 0.8160902 | 0.80790–0.81920 | 21 | loss |
| drive | 1 | Direct | Terrio.ZonalReducer | total | 4 | 177.703282 | 164.014587 | 0.9194088 | 0.91600–0.92433 | 21 | loss |
| admin | 1 | Disk plan + ID check | extractrs RAM | total | 4 | 37.805856 | 35.405911 | 0.9301773 | 0.91647–0.94870 | 21 | loss |
| admin | 1 | Direct | extractrs RAM | total | 4 | 77.510366 | 35.405911 | 0.4577790 | 0.44686–0.46090 | 21 | loss |
| admin | 1 | SKV | extractrs RAM | query | 4 | 77.196971 | 35.405911 | 0.4544537 | 0.44800–0.46529 | 21 | loss |
| grid_boxes | 4 | Disk plan + ID check | terrio | total | 4 | 135.128901 | 111.330387 | 0.8320359 | 0.54513–0.93249 | 13 | loss |

## Single-call admin and four-call admin totals

The diagnostic uses pointwise limits and a separate worker. All-in adds one median conversion. The totals below include any native-disk losses.

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Pointwise limits | Rounds | Direction |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| admin | 4 | SKV | extractrs RAM | all-in | 4 | 44.006374 | 37.403529 | 0.8488715 | 0.83269–0.86027 | 21 | loss |
| admin | 1 | Plan on SKV | controlledburn-rs | all-in | 1 | 26.722898 | 23.574188 | 0.8744246 | 0.83878–0.88631 | 13 | loss |
| admin | 1 | Plan on SKV | controlledburn-033 | all-in | 1 | 26.722898 | 23.670777 | 0.8841144 | 0.87114–0.89849 | 13 | loss |
| admin | 1 | SKV | controlledburn-rs | all-in | 1 | 26.100356 | 23.574188 | 0.9005245 | 0.85563–0.90845 | 13 | loss |
| admin | 1 | SKV | controlledburn-033 | all-in | 1 | 26.100356 | 23.670777 | 0.9061411 | 0.89975–0.91387 | 13 | loss |
| admin | 1 | SKV | extractrs RAM | query | 4 | 75.889686 | 36.837538 | 0.4887844 | 0.47919–0.49723 | 21 | loss |
| admin | 1 | SKV | extractrs RAM | all-in | 4 | 82.658276 | 36.837538 | 0.4484228 | 0.43966–0.45667 | 21 | loss |
| admin | 1 | Direct | extractrs RAM | total | 4 | 75.828227 | 36.837538 | 0.4874972 | 0.47778–0.49692 | 21 | loss |
