# Registered Direct and SKV on 23155a0

[Selected decisions](export/registered-decisions.csv) · [Both stages](export/registered-stages.csv) · [Claims](export/registered-claims.csv) · [Settings](export/registered-cells.csv) · [Conversion](export/registered-costs.csv) · [Raw clocks](public/family) · [Methods](METHODS.md)

Each comparison uses two readers in the same round. The paired ratio is rival time divided by Skarve time. Times in ms are separate medians. A ratio above one favors Skarve. The final column counts ratios below 20/21 and can overlap uncertain results. All 306 slots count toward the simultaneous limits, including failures and 18 internal comparisons.

## External decisions

| Target | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| skarve | 124 | 0 | 0 | 0 | 20 | 0 |
| skarve-skv | 124 | 0 | 0 | 0 | 20 | 0 |
| All | 248 | 0 | 0 | 0 | 40 | 0 |

No pair triggered confirmation. All eligible pairs use the 21-round stage. Established decisions conflicted across stages in 0 cases.

The registered API clock includes opening the sources, evaluating the statistics and normalizing the table. SKV reads a previously converted raster. The build bill appears below. The check mark requires a supported win against every eligible setting at that budget.

| Workload | CPUs | Target | Wins | Losses | Uncertain | Smallest ratio vs | Ratio | Rivals over 5% faster |
|---|---:|---|---:|---:|---:|---|---:|---|
| three | 1 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.46655 | — |
| three | 1 | SKV | 7/7 ✓ | 0 | 0 | terrio | 6.08943 | — |
| three | 4 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.51304 | — |
| three | 4 | SKV | 7/7 ✓ | 0 | 0 | terrio | 6.00299 | — |
| thirty | 1 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.34078 | — |
| thirty | 1 | SKV | 7/7 ✓ | 0 | 0 | terrio | 7.26311 | — |
| thirty | 4 | Direct | 7/7 ✓ | 0 | 0 | GDAL feature | 1.84460 | — |
| thirty | 4 | SKV | 7/7 ✓ | 0 | 0 | GDAL feature | 10.00741 | — |
| retail | 1 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.26946 | — |
| retail | 1 | SKV | 7/7 ✓ | 0 | 0 | terrio | 1.85960 | — |
| retail | 4 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.58620 | — |
| retail | 4 | SKV | 7/7 ✓ | 0 | 0 | terrio | 2.68398 | — |
| hex | 1 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.27604 | — |
| hex | 1 | SKV | 7/7 ✓ | 0 | 0 | terrio | 1.78194 | — |
| hex | 4 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.44923 | — |
| hex | 4 | SKV | 7/7 ✓ | 0 | 0 | terrio | 2.04435 | — |
| drive | 1 | Direct | 7/7 ✓ | 0 | 0 | exact-feature | 1.13500 | — |
| drive | 1 | SKV | 7/7 ✓ | 0 | 0 | exact-feature | 3.11025 | — |
| drive | 4 | Direct | 7/7 ✓ | 0 | 0 | exact-raster | 1.68803 | — |
| drive | 4 | SKV | 7/7 ✓ | 0 | 0 | exact-raster | 5.49997 | — |
| admin | 1 | Direct | 7/7 ✓ | 0 | 0 | GDAL raster | 1.73202 | — |
| admin | 1 | SKV | 7/7 ✓ | 0 | 0 | GDAL raster | 1.73658 | — |
| admin | 4 | Direct | 7/7 ✓ | 0 | 0 | GDAL raster | 4.10771 | — |
| admin | 4 | SKV | 7/7 ✓ | 0 | 0 | GDAL raster | 4.02796 | — |
| coast | 1 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.38005 | — |
| coast | 1 | SKV | 7/7 ✓ | 0 | 0 | terrio | 1.44442 | — |
| coast | 4 | Direct | 7/7 ✓ | 0 | 0 | terrio | 1.71450 | — |
| coast | 4 | SKV | 7/7 ✓ | 0 | 0 | terrio | 1.74055 | — |
| landsat | 1 | Direct | 6/6 ✓ | 0 | 0 | terrio | 1.33782 | — |
| landsat | 1 | SKV | 6/6 ✓ | 0 | 0 | terrio | 3.20456 | — |
| landsat | 4 | Direct | 6/6 ✓ | 0 | 0 | terrio | 1.76788 | — |
| landsat | 4 | SKV | 6/6 ✓ | 0 | 0 | terrio | 3.74598 | — |
| boxes | 1 | Direct | 7/7 ✓ | 0 | 0 | GDAL feature | 2.23446 | — |
| boxes | 1 | SKV | 7/7 ✓ | 0 | 0 | GDAL feature | 1.82798 | — |
| boxes | 4 | Direct | 7/7 ✓ | 0 | 0 | terrio | 3.74608 | — |
| boxes | 4 | SKV | 7/7 ✓ | 0 | 0 | terrio | 3.91735 | — |

## All eligible external results short of a supported win

None.

## By registered reader

| Rival | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| cogzilla | 32 | 0 | 0 | 0 | 4 | 0 |
| exact-feature | 36 | 0 | 0 | 0 | 0 | 0 |
| exact-raster | 36 | 0 | 0 | 0 | 0 | 0 |
| exactextractr | 36 | 0 | 0 | 0 | 0 | 0 |
| gdal-feature | 36 | 0 | 0 | 0 | 0 | 0 |
| gdal-raster | 36 | 0 | 0 | 0 | 0 | 0 |
| terra | 0 | 0 | 0 | 0 | 36 | 0 |
| terrio | 36 | 0 | 0 | 0 | 0 | 0 |
| All | 248 | 0 | 0 | 0 | 40 | 0 |

## Exclusions

The [setting list](export/exclusions.csv) records the first failure or definition mismatch. The original terra reader uses ellipsoidal area on these geographic grids. Its definition is outside the planar target. The cogzilla reader refused Landsat’s 1,060 source blocks on both budgets. Each setting consumes one slot per target. See the [original rulings](../DECISIONS.md).

## Internal SKV versus Direct

Both readers use 23155a0. These comparisons price a query on an existing SKV against a fresh TIFF call. The control also consumes a slot in the registered family.

| Target | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| skarve-skv | 12 | 1 | 1 | 4 | 0 | 1 |
| All | 12 | 1 | 1 | 4 | 0 | 1 |

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Simultaneous limits | Rounds | Decision |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| three | 4 | SKV | Direct | query | 1 | 1.549907 | 6.123088 | 3.9715103 | 3.79565–4.60216 | 21 | win |
| three | 1 | SKV | Direct | query | 1 | 1.478440 | 6.046747 | 4.0769318 | 3.86406–4.39509 | 21 | win |
| thirty | 4 | SKV | Direct | query | 1 | 2.253315 | 12.301753 | 5.4100822 | 3.97968–8.36320 | 21 | win |
| thirty | 1 | SKV | Direct | query | 1 | 4.455534 | 24.295190 | 5.4209900 | 5.01604–5.66398 | 21 | win |
| drive | 4 | SKV | Direct | query | 1 | 5.715755 | 18.686202 | 3.2817340 | 2.88910–3.42198 | 21 | win |
| drive | 1 | SKV | Direct | query | 1 | 13.923594 | 38.111244 | 2.7270187 | 2.61031–2.79532 | 21 | win |
| admin | 4 | SKV | Direct | query | 1 | 7.438338 | 7.385930 | 0.9824661 | 0.89422–1.09604 | 21 | inconclusive |
| admin | 1 | SKV | Direct | query | 1 | 17.311473 | 17.322856 | 0.9991445 | 0.95953–1.01587 | 21 | equivalent |
| coast | 4 | SKV | Direct | query | 1 | 2.385166 | 2.316695 | 0.9822300 | 0.88185–1.21439 | 21 | inconclusive |
| coast | 1 | SKV | Direct | query | 1 | 2.904415 | 3.058222 | 1.0445397 | 1.00258–1.09323 | 21 | inconclusive |
| boxes | 4 | SKV | Direct | query | 1 | 13.050880 | 13.439360 | 1.0317874 | 0.98718–1.18165 | 21 | inconclusive |
| boxes | 1 | SKV | Direct | query | 1 | 26.651073 | 21.692212 | 0.8158688 | 0.80134–0.83954 | 21 | loss |
| retail | 4 | SKV | Direct | query | 1 | 13.550043 | 22.639471 | 1.6795407 | 1.60977–1.97520 | 21 | win |
| retail | 1 | SKV | Direct | query | 1 | 34.797400 | 51.520643 | 1.4662757 | 1.41893–1.53439 | 21 | win |
| hex | 4 | SKV | Direct | query | 1 | 20.939447 | 29.932814 | 1.4153957 | 1.34099–1.61853 | 21 | win |
| hex | 1 | SKV | Direct | query | 1 | 47.184836 | 65.662239 | 1.3943317 | 1.31616–1.54119 | 21 | win |
| landsat | 4 | SKV | Direct | query | 1 | 7.149291 | 14.972051 | 2.1060154 | 1.95038–2.26573 | 21 | win |
| landsat | 1 | SKV | Direct | query | 1 | 15.646776 | 37.099806 | 2.3711637 | 2.31466–2.40948 | 21 | win |

## SKV conversion and first cheaper request

One median build fee plus repeated queries competes with repeated fresh calls. Model uses marginal medians. Seen uses accumulated savings in the 21 original matched rounds. A dash means no crossing on that measure. A first crossing can reverse. The lowest median among eligible external readers is a descriptive choice. The three build samples and sensitivity to their spread are in the [cost file](export/registered-costs.csv).

| Case | CPUs | Build ms | SKV ms | Direct ms | Model vs Direct | Seen vs Direct | Rival | Rival ms | Model vs rival | Seen vs rival |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| three | 1 | 266.571 | 1.478 | 6.047 | 59 | — | terrio | 8.860 | 37 | — |
| three | 4 | 161.280 | 1.550 | 6.123 | 36 | — | terrio | 9.258 | 21 | 21 |
| thirty | 1 | 266.571 | 4.456 | 24.295 | 14 | 14 | terrio | 32.665 | 10 | 10 |
| thirty | 4 | 161.280 | 2.253 | 12.302 | 17 | 15 | gdal-feature | 22.852 | 8 | 8 |
| retail | 1 | 266.571 | 34.797 | 51.521 | 16 | 16 | terrio | 65.094 | 9 | 9 |
| retail | 4 | 161.280 | 13.550 | 22.639 | 18 | 17 | terrio | 36.095 | 8 | 7 |
| hex | 1 | 266.571 | 47.185 | 65.662 | 15 | 15 | terrio | 84.322 | 8 | 7 |
| hex | 4 | 161.280 | 20.939 | 29.933 | 18 | 18 | terrio | 43.132 | 8 | 7 |
| drive | 1 | 266.571 | 13.924 | 38.111 | 12 | 11 | exact-feature | 43.243 | 10 | 9 |
| drive | 4 | 161.280 | 5.716 | 18.686 | 13 | 13 | exact-raster | 31.502 | 7 | 7 |
| admin | 1 | 6.113 | 17.311 | 17.323 | 538 | — | gdal-raster | 29.977 | 1 | 1 |
| admin | 4 | 6.230 | 7.438 | 7.386 | — | — | gdal-raster | 30.044 | 1 | 1 |
| coast | 1 | 4.929 | 2.904 | 3.058 | 33 | — | terrio | 4.184 | 4 | 4 |
| coast | 4 | 5.135 | 2.385 | 2.317 | — | — | terrio | 4.136 | 3 | 4 |
| landsat | 1 | 327.492 | 15.647 | 37.100 | 16 | 16 | terrio | 49.919 | 10 | 10 |
| landsat | 4 | 215.233 | 7.149 | 14.972 | 28 | — | terrio | 26.781 | 11 | 11 |
| boxes | 1 | 119.988 | 26.651 | 21.692 | — | — | gdal-feature | 48.311 | 6 | 6 |
| boxes | 4 | 71.562 | 13.051 | 13.439 | 185 | — | terrio | 50.626 | 2 | 2 |

## Changes from d4207ab

These are independent decisions from separate runs. Each ratio comes from matched rounds within its own job. Only the [Rwanda diagnostic](ADMIN.md) pairs both experimental builds on one worker. The [transition file](export/changes.csv) includes unchanged decisions.

| Panel | Case | CPUs | Target | Rival | d4207ab | Ratio | 23155a0 | Ratio |
|---|---|---:|---|---|---|---:|---|---:|
| registered | admin | 1 | Direct | GDAL feature | inconclusive | 0.960668 | win | 1.738654 |
| registered | admin | 1 | Direct | GDAL raster | loss | 0.932238 | win | 1.732022 |
| registered | admin | 1 | SKV | GDAL feature | inconclusive | 0.962151 | win | 1.741411 |
| registered | admin | 1 | SKV | GDAL raster | loss | 0.932403 | win | 1.736585 |
| registered | boxes | 1 | SKV | Direct | inconclusive | 0.881447 | loss | 0.815869 |
