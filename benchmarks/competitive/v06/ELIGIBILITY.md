# Reader eligibility

[Every excluded setting](export/exclusions.csv) · [Registered cells](export/registered-cells.csv) · [Supplemental cells](export/cells.csv) · [Answer rules](METHODS.md)

A setting fixes the workload, CPU budget, band selection, reader and stage. One failed call, including warm-up, removes it from all comparisons in that block. A different area definition is also ineligible. A single setting can affect several comparisons. The conditional replication includes all settings in each selected workload, even though only the triggered pairs can supply a new decision.

| Panel | Stage | Settings | Eligible | Excluded | Excluded readers |
|---|---|---:|---:|---:|---|
| registered | primary | 180 | 160 | 20 | cogzilla (2), terra (18) |
| primary | supplement | 288 | 286 | 2 | cogzilla (2) |
| coverage | supplement | 210 | 210 | 0 | — |
| sparse | supplement | 196 | 196 | 0 | — |
| fixed | supplement | 196 | 196 | 0 | — |
| arrivals | supplement | 60 | 60 | 0 | — |
| bundle | supplement | 60 | 60 | 0 | — |
| startup | supplement | 54 | 54 | 0 | — |
| belgium | supplement | 528 | 522 | 6 | cogzilla (6) |
| known | supplement | 528 | 514 | 14 | cogzilla (14) |
| unseen | supplement | 528 | 490 | 38 | cogzilla (6), exact-raster (8), exactextractr (8), terra-grid (8), terrio (8) |
| positions | supplement | 144 | 140 | 4 | cogzilla-columns (2), cogzilla-per-band (2) |
| indexes | supplement | 480 | 480 | 0 | — |
| blocks | supplement | 112 | 112 | 0 | — |

## What went wrong

The summaries below show the first reason for each group. The CSV retains the exact reason and status counts per setting. The two terra adapters implement different area definitions on a geographic grid. The original terra is excluded even when it happens to agree. The planar adapter is checked on its own answers.

### Int16 mask on the unseen stack

The first mismatch on each affected request is the sum for the inner rectangle. An [integer reconstruction](mask_review.py) gives an area of 235,994 pixel equivalents and a valid area of 222,112. The first requested band is 1 for all or first and 9 for last or spread. Each of the 448 original answers from the four readers below, including warm-ups, has the first discrepancy predicted by this table.

| First band | Correct with mask | All pixels | All pixels as Float32 |
|---:|---:|---:|---:|
| 1 | -2410415084.0 | -2561065886.5 | -2561065984.0 |
| 9 | 1976963252.0 | 2100523595.5 | 2100523648.0 |

The exact-raster, Terrio and terra-grid results agree with the all-pixels column. The exactextractr result agrees with that sum rounded to Float32. This is consistent with omitting the mask in these configurations. It does not identify which layer in a reader or binding was responsible. The exact-feature and GDAL paths passed. All 32 failed settings stay excluded.

### Cogzilla selection adapter

The first spread adapter assumed source-band column names for a nonconsecutive request. Missing column names prevented verification in 16 settings across belgium (6), known (4), unseen (6). The [separate recheck](COLUMNS.md) tested both naming conventions and one band per call. The original naming failures are benchmark limitations and remain in this table. A different block limit affects native satellite requests. The [partitioned worker](BLOCKS.md) pays for splitting and merging them separately.

### cogzilla in belgium (supplement)

6 settings across brussels_20_stores, brussels_20_thirty, brussels_20_three. First observation on brussels_20_three with 4 CPUs and selection spread.

```text
KeyError 'b20_sum'
```

### cogzilla in known (supplement)

14 settings across landsat, stack, weather. First observation on landsat with 4 CPUs and selection all.

```text
BadRequestError bbox request spans 1060 source blocks, exceeding limit (512)
```

### cogzilla-columns in positions (supplement)

2 settings across landsat. First observation on landsat with 4 CPUs and selection spread.

```text
BadRequestError bbox request spans 1060 source blocks, exceeding limit (512)
```

### cogzilla-per-band in positions (supplement)

2 settings across landsat. First observation on landsat with 4 CPUs and selection spread.

```text
BadRequestError bbox request spans 1060 source blocks, exceeding limit (512)
```

### cogzilla in primary (supplement)

2 settings across landsat. First observation on landsat with 4 CPUs and selection all.

```text
BadRequestError bbox request spans 1060 source blocks, exceeding limit (512)
```

### cogzilla in registered (primary)

2 settings across landsat. First observation on landsat with 4 CPUs and selection all.

```text
Round 0 · BadRequestError bbox request spans 1060 source blocks, exceeding limit (512)
```

### terra in registered (primary)

18 settings across admin, boxes, coast, drive, hex, landsat, retail, thirty, three. First observation on three with 4 CPUs and selection all.

```text
Ellipsoidal cell fraction
```

### cogzilla in unseen (supplement)

6 settings across byte, noise, smooth. First observation on byte with 4 CPUs and selection spread.

```text
KeyError 'b5_count'
```

### exact-raster in unseen (supplement)

8 settings across smooth. First observation on smooth with 4 CPUs and selection all.

```text
["inner",0,"sum",-2561065886.5,-2410415084.0]
```

### exactextractr in unseen (supplement)

8 settings across smooth. First observation on smooth with 4 CPUs and selection all.

```text
["inner",0,"sum",-2561065984,-2410415084.0]
```

### terra-grid in unseen (supplement)

8 settings across smooth. First observation on smooth with 4 CPUs and selection all.

```text
["inner",0,"sum",-2561065886.5,-2410415084.0]
```

### terrio in unseen (supplement)

8 settings across smooth. First observation on smooth with 4 CPUs and selection all.

```text
["inner",0,"sum",-2561065886.5,-2410415084.0]
```
