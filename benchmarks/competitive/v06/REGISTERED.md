# Registered results on d4207ab

[Selected decisions](export/registered-decisions.csv) · [Both stages](export/registered-stages.csv) · [Cells](export/registered-cells.csv) · [SKV payback](export/registered-costs.csv) · [Claims](export/registered-claims.csv) · [Exclusions](ELIGIBILITY.md) · [Decision changes](CHANGES.md) · [Reader keys](ROSTER.md) · [Raw records](public/family)

The primary family contains 288 external contrasts and 18 internal SKV versus Direct controls. Each eligible metric comes from 21 paired rounds or the prespecified 31-round confirmation. All intervals below use simultaneous limits. The over-5% column counts point estimates, including uncertain ones. It overlaps the other columns.

## External settings

| Target | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| skarve | 122 | 1 | 0 | 1 | 20 | 1 |
| skarve-skv | 122 | 1 | 0 | 1 | 20 | 1 |
| All | 244 | 2 | 0 | 2 | 40 | 2 |

No contrast triggered confirmation. All eligible decisions use the 21-round stage.

The table below gives supported wins over eligible external settings. A check mark requires every eligible contrast to be a supported win without a replication conflict. The final column lists all rivals with a paired median under 20/21, including uncertain results.

| Workload | CPUs | Target | Wins | Losses | Over 5% faster |
|---|---:|---|---:|---:|---|
| three | 1 | Direct | 7/7 ✓ | 0 | — |
| three | 1 | SKV | 7/7 ✓ | 0 | — |
| three | 4 | Direct | 7/7 ✓ | 0 | — |
| three | 4 | SKV | 7/7 ✓ | 0 | — |
| thirty | 1 | Direct | 7/7 ✓ | 0 | — |
| thirty | 1 | SKV | 7/7 ✓ | 0 | — |
| thirty | 4 | Direct | 7/7 ✓ | 0 | — |
| thirty | 4 | SKV | 7/7 ✓ | 0 | — |
| retail | 1 | Direct | 7/7 ✓ | 0 | — |
| retail | 1 | SKV | 7/7 ✓ | 0 | — |
| retail | 4 | Direct | 7/7 ✓ | 0 | — |
| retail | 4 | SKV | 7/7 ✓ | 0 | — |
| hex | 1 | Direct | 7/7 ✓ | 0 | — |
| hex | 1 | SKV | 7/7 ✓ | 0 | — |
| hex | 4 | Direct | 7/7 ✓ | 0 | — |
| hex | 4 | SKV | 7/7 ✓ | 0 | — |
| drive | 1 | Direct | 7/7 ✓ | 0 | — |
| drive | 1 | SKV | 7/7 ✓ | 0 | — |
| drive | 4 | Direct | 7/7 ✓ | 0 | — |
| drive | 4 | SKV | 7/7 ✓ | 0 | — |
| admin | 1 | Direct | 5/7 | 1 | gdal-raster |
| admin | 1 | SKV | 5/7 | 1 | gdal-raster |
| admin | 4 | Direct | 7/7 ✓ | 0 | — |
| admin | 4 | SKV | 7/7 ✓ | 0 | — |
| coast | 1 | Direct | 7/7 ✓ | 0 | — |
| coast | 1 | SKV | 7/7 ✓ | 0 | — |
| coast | 4 | Direct | 7/7 ✓ | 0 | — |
| coast | 4 | SKV | 7/7 ✓ | 0 | — |
| landsat | 1 | Direct | 6/6 ✓ | 0 | — |
| landsat | 1 | SKV | 6/6 ✓ | 0 | — |
| landsat | 4 | Direct | 6/6 ✓ | 0 | — |
| landsat | 4 | SKV | 6/6 ✓ | 0 | — |
| boxes | 1 | Direct | 7/7 ✓ | 0 | — |
| boxes | 1 | SKV | 7/7 ✓ | 0 | — |
| boxes | 4 | Direct | 7/7 ✓ | 0 | — |
| boxes | 4 | SKV | 7/7 ✓ | 0 | — |

## Every external loss signal

Times are marginal medians in ms. The ratio is the median of the rival time divided by the target time **in each round**. Values below one favor the rival. For an exact lookup use [the full ledger](export/registered-decisions.csv).

| Workload | CPUs | Target | Rival | Target ms | Rival ms | Ratio | Limits | n | Verdict |
|---|---:|---|---|---:|---:|---:|---|---:|---|
| admin | 1 | Direct | gdal-raster | 38.817611 | 36.091905 | 0.93223781 | 0.8935–0.9414 | 21 | loss |
| admin | 1 | SKV | gdal-raster | 38.708480 | 36.091905 | 0.93240305 | 0.9178–0.9399 | 21 | loss |

## Other inconclusive external results

These rivals did not reach the 5% median threshold. Their intervals leave the size of the difference uncertain.

| Workload | CPUs | Target | Rival | Target ms | Rival ms | Ratio | Limits | n | Verdict |
|---|---:|---|---|---:|---:|---:|---|---:|---|
| admin | 1 | Direct | gdal-feature | 38.817611 | 37.274187 | 0.96066782 | 0.9217–0.9695 | 21 | inconclusive |
| admin | 1 | SKV | gdal-feature | 38.708480 | 37.274187 | 0.96215080 | 0.9289–0.9705 | 21 | inconclusive |

## Internal SKV versus Direct

| Target | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| skarve-skv | 12 | 0 | 1 | 5 | 0 | 2 |
| All | 12 | 0 | 1 | 5 | 0 | 2 |

The following cases favor Direct by over 5% at the paired median. The rival key `skarve` is Direct on the same d4207ab build.

| Workload | CPUs | Target | Rival | Target ms | Rival ms | Ratio | Limits | n | Verdict |
|---|---:|---|---|---:|---:|---:|---|---:|---|
| coast | 4 | SKV | skarve | 3.028715 | 2.881179 | 0.93944767 | 0.8016–1.1394 | 21 | inconclusive |
| boxes | 1 | SKV | skarve | 35.454656 | 31.298017 | 0.88144686 | 0.8690–1.0930 | 21 | inconclusive |

## External exclusions

Excluded external contrasts by setting were cogzilla (4), terra (36). The unmodified terra definition remains ineligible. A reader refusal counts as an exclusion. The planar terra control belongs to the separate paired extension.

## When does the SKV build pay back?

Use the same 21-round stage for both alternatives. The model compares the median build plus repeated median SKV queries with repeated median calls to Direct or the eligible external setting with the smallest median. The reported external minimum is descriptive. Observed columns use the actual running difference through the 21 trials with one median build fee. Each entry is the first strictly cheaper request count. A dash means no crossing on that definition. A first crossing can reverse. The [cost file](export/registered-costs.csv) includes the three build prices and separate estimates from within-round savings.

| Workload | CPUs | Build ms | SKV ms | Direct ms | Model vs Direct | Observed vs Direct | Rival | Rival ms | Model vs rival | Observed vs rival |
|---|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| three | 1 | 297.494 | 1.692 | 7.227 | 54 | — | terrio | 10.639 | 34 | — |
| three | 4 | 162.087 | 1.804 | 7.364 | 30 | — | terrio | 12.287 | 16 | 16 |
| thirty | 1 | 297.494 | 5.150 | 28.536 | 13 | 13 | terrio | 37.636 | 10 | 9 |
| thirty | 4 | 162.087 | 2.691 | 14.963 | 14 | 13 | gdal-feature | 27.758 | 7 | 7 |
| retail | 1 | 297.494 | 42.214 | 62.504 | 15 | 15 | terrio | 83.759 | 8 | 8 |
| retail | 4 | 162.087 | 17.417 | 27.753 | 16 | 16 | terrio | 44.962 | 6 | 6 |
| hex | 1 | 297.494 | 60.694 | 82.229 | 14 | 14 | terrio | 103.832 | 7 | 8 |
| hex | 4 | 162.087 | 27.033 | 36.557 | 18 | 16 | terrio | 53.905 | 7 | 6 |
| drive | 1 | 297.494 | 16.306 | 44.834 | 11 | 11 | gdal-feature | 50.776 | 9 | 9 |
| drive | 4 | 162.087 | 7.105 | 23.775 | 10 | 10 | exact-raster | 38.578 | 6 | 6 |
| admin | 1 | 7.233 | 38.708 | 38.818 | 67 | — | gdal-raster | 36.092 | — | — |
| admin | 4 | 7.214 | 16.064 | 15.919 | — | — | gdal-raster | 35.994 | 1 | 1 |
| coast | 1 | 5.911 | 3.365 | 3.520 | 39 | — | terrio | 5.017 | 4 | 4 |
| coast | 4 | 6.048 | 3.029 | 2.881 | — | — | terrio | 4.926 | 4 | 4 |
| landsat | 1 | 360.956 | 18.448 | 43.396 | 15 | 15 | terrio | 57.100 | 10 | 10 |
| landsat | 4 | 204.370 | 8.831 | 18.321 | 22 | — | terrio | 32.640 | 9 | 9 |
| boxes | 1 | 146.057 | 35.455 | 31.298 | — | — | gdal-feature | 57.580 | 7 | 7 |
| boxes | 4 | 80.771 | 18.474 | 19.364 | 91 | — | terrio | 61.812 | 2 | 2 |
