# Where rivals are more than 5% faster

[All signals](export/losses.csv) · [All denominators](export/outcomes.csv) · [All supplemental pairs](export/comparisons.csv) · [Registered decisions](export/registered-decisions.csv)

Each signal has one run, workload, selection, CPU count, target, rival, accounting boundary and horizon. The cutoff is a median rival-to-target ratio below 20/21. CSV files contain the marginal medians and the paired ratio at full recorded precision. A measured difference can be too uncertain to support a formal loss. [Every registered stage](export/registered-stages.csv) also gives the non-selected replications and their flags. The rows below count only the selected stage. The profile columns are hypotheses to test. See the [admin and boxes cost controls](COSTS.md) for evidence on decoding, geometry and reuse.

## External rivals

Open a panel name for all its qualifying rival rows. The eligible column counts comparisons, including separately priced alternatives where applicable. A cell holds the target, clock and horizon fixed. Reuse and cumulative clocks overlap. The four-application specialist endpoint is included in fixed and arrivals. The separate [long diagnostic](LONG.md) has its own complete prefix ledger.

| Panel | Eligible | Over 5% | Cells | Smallest ratio in this panel | Ratio |
|---|---:|---:|---:|---|---:|
| [registered](export/losses-registered.csv) | 248 | 2 | 2 | admin · 1c · all · skarve · query · gdal-raster | 0.93224 |
| [primary](export/losses-primary.csv) | 1068 | 248 | 38 | three · 1c · all · plan-skv · all-in · terrio | 0.03161 |
| [coverage](export/losses-coverage.csv) | 756 | 215 | 32 | three · 1c · all · plan-skv · all-in · terrio | 0.03853 |
| [sparse](export/losses-sparse.csv) | 700 | 164 | 38 | three · 1c · all · plan-skv · all-in · terrio | 0.04498 |
| [fixed](export/losses-fixed.csv) | 3234 | 538 | 141 | admin · 1c · all · direct · reuse · terrio-reducer | 0.03367 |
| [arrivals](export/losses-arrivals.csv) | 924 | 11 | 10 | grid_boxes · 4c · all · plan-disk · total · terrio | 0.59179 |
| [startup](export/losses-startup.csv) | 180 | 32 | 6 | three · 4c · all · auto · all-in · terrio | 0.25599 |
| [belgium](export/losses-belgium.csv) | 1116 | 349 | 49 | brussels_20_three · 1c · last · plan-skv · all-in · terrio | 0.00076 |
| [known](export/losses-known.csv) | 1068 | 276 | 60 | stack · 1c · last · auto · all-in · terrio | 0.00196 |
| [unseen](export/losses-unseen.csv) | 924 | 191 | 51 | noise · 1c · last · plan-skv · all-in · terrio | 0.15419 |
| [bundle](export/losses-bundle.csv) | 132 | 2 | 2 | grid_boxes · 4c · all · plan-disk · total · terrio | 0.80813 |
| [positions](export/losses-positions.csv) | 192 | 30 | 18 | brussels_20_three · 1c · spread · auto · all-in · cogzilla-columns | 0.00323 |
| [indexes](export/losses-indexes.csv) | 3512 | 614 | 99 | three · 1c · all · plan-skv · all-in · exact-feature | 0.05128 |
| [blocks](export/losses-blocks.csv) | 96 | 30 | 30 | stack · 1c · last · auto · all-in · cogzilla-blocks | 0.01408 |

## Prior engine

693 qualifying ratios across 661 cells, with [every row](export/losses-previous.csv). Controls can have different preparation requirements. For the same-path order only, see [version pairs](export/versions.csv).

## Internal paths and layouts

3,997 qualifying ratios across 1,511 cells, with [every row](export/losses-internal.csv). Controls can have different preparation requirements. For the same-path order only, see [version pairs](export/versions.csv).

## One-shot and four-call settings

The detailed tables list every external loss signal on the query or total clock for a single request or the full four-call sequence. The registered comparison uses its selected stage. Additional rows cover steady reuse of a fixed plan. See the panel links above for earlier prefixes, incremental clocks and losses that appear only with conversion fees. Stack selections and prepared files have their own tables below. An asterisk marks a pointwise direction.

### Registered

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| admin | 1 | skarve | query | gdal-raster | 38.817611 | 36.091905 | 0.932238 | loss |
| admin | 1 | skarve-skv | query | gdal-raster | 38.708480 | 36.091905 | 0.932403 | loss |

### Primary

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| admin | 1 | auto | query | gdal-feature | 35.794177 | 30.354284 | 0.853876 | loss* |
| admin | 1 | auto | query | gdal-raster | 35.794177 | 30.670608 | 0.857646 | loss* |
| admin | 1 | direct | total | gdal-feature | 34.119768 | 30.354284 | 0.888016 | loss* |
| admin | 1 | direct | total | gdal-raster | 34.119768 | 30.670608 | 0.893638 | loss* |
| admin | 1 | plan | total | gdal-feature | 36.756893 | 30.354284 | 0.827212 | loss* |
| admin | 1 | plan | total | gdal-raster | 36.756893 | 30.670608 | 0.832561 | loss* |
| admin | 1 | plan-skv | query | gdal-feature | 36.918261 | 30.354284 | 0.820416 | loss* |
| admin | 1 | plan-skv | query | gdal-raster | 36.918261 | 30.670608 | 0.830892 | loss* |

### Coverage

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| admin | 1 | auto | query | controlledburn-rs | 38.547575 | 23.084643 | 0.593692 | loss* |
| admin | 1 | auto | query | controlledburn-033 | 38.547575 | 23.041281 | 0.595143 | loss* |
| admin | 1 | auto | query | burnscars | 38.547575 | 22.867581 | 0.595459 | loss* |
| admin | 1 | auto | query | exactcover | 38.547575 | 26.281456 | 0.680828 | loss* |
| admin | 1 | auto | query | cbr | 38.547575 | 27.549267 | 0.711519 | loss* |
| admin | 1 | direct | total | burnscars | 38.636845 | 22.867581 | 0.586667 | loss* |
| admin | 1 | direct | total | controlledburn-033 | 38.636845 | 23.041281 | 0.594511 | loss* |
| admin | 1 | direct | total | controlledburn-rs | 38.636845 | 23.084643 | 0.595630 | loss* |
| admin | 1 | direct | total | exactcover | 38.636845 | 26.281456 | 0.682436 | loss* |
| admin | 1 | direct | total | cbr | 38.636845 | 27.549267 | 0.713932 | loss* |
| admin | 1 | plan | total | burnscars | 41.689148 | 22.867581 | 0.550626 | loss* |
| admin | 1 | plan | total | controlledburn-033 | 41.689148 | 23.041281 | 0.552056 | loss* |
| admin | 1 | plan | total | controlledburn-rs | 41.689148 | 23.084643 | 0.553799 | loss* |
| admin | 1 | plan | total | exactcover | 41.689148 | 26.281456 | 0.629567 | loss* |
| admin | 1 | plan | total | cbr | 41.689148 | 27.549267 | 0.656762 | loss* |
| admin | 1 | plan | total | controlledburn | 41.689148 | 37.166595 | 0.882411 | loss* |
| admin | 1 | plan-skv | query | burnscars | 41.646034 | 22.867581 | 0.548149 | loss* |
| admin | 1 | plan-skv | query | controlledburn-rs | 41.646034 | 23.084643 | 0.551031 | loss* |
| admin | 1 | plan-skv | query | controlledburn-033 | 41.646034 | 23.041281 | 0.551274 | loss* |
| admin | 1 | plan-skv | query | exactcover | 41.646034 | 26.281456 | 0.632221 | loss* |
| admin | 1 | plan-skv | query | cbr | 41.646034 | 27.549267 | 0.649274 | loss* |
| admin | 1 | plan-skv | query | controlledburn | 41.646034 | 37.166595 | 0.894824 | loss* |

### Sparse

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| admin | 1 | auto | query | geos-grid | 30.641416 | 26.220586 | 0.849043 | loss* |
| admin | 1 | auto | query | extractrs | 30.641416 | 26.284644 | 0.849077 | loss* |
| admin | 1 | direct | total | extractrs | 31.473126 | 26.284644 | 0.832410 | loss* |
| admin | 1 | direct | total | geos-grid | 31.473126 | 26.220586 | 0.836756 | loss* |
| admin | 1 | plan | total | extractrs | 32.245161 | 26.284644 | 0.812421 | loss* |
| admin | 1 | plan | total | geos-grid | 32.245161 | 26.220586 | 0.813130 | loss* |
| admin | 1 | plan-skv | query | geos-grid | 32.399667 | 26.220586 | 0.809065 | loss* |
| admin | 1 | plan-skv | query | extractrs | 32.399667 | 26.284644 | 0.810918 | loss* |
| admin | 4 | plan-skv | query | geos-grid | 13.904996 | 13.191016 | 0.950152 | inconclusive* |

### Indexes

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| admin | 1 | auto | query | prefix-direct | 38.567683 | 34.707438 | 0.899624 | loss* |
| admin | 1 | direct | total | prefix-direct | 38.525467 | 34.707438 | 0.897147 | loss* |
| admin | 1 | plan | total | prefix-direct | 41.158819 | 34.707438 | 0.840315 | loss* |
| admin | 1 | plan-skv | query | prefix-direct | 41.639857 | 34.707438 | 0.831824 | loss* |

### Fixed

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| admin | 1 | auto | query | extractrs-ram | 118.703310 | 30.209120 | 0.252965 | loss* |
| admin | 1 | auto | query | geohalo-ram | 118.703310 | 65.209073 | 0.548631 | loss* |
| admin | 1 | auto | query | geohalo-npz | 118.703310 | 68.253306 | 0.574991 | loss* |
| admin | 1 | auto | query | terrio-reducer | 118.703310 | 85.983441 | 0.723797 | loss* |
| admin | 1 | auto | query | extractrs | 118.703310 | 93.501109 | 0.787074 | loss* |
| admin | 1 | direct | total | extractrs-ram | 123.771752 | 30.209120 | 0.243933 | loss* |
| admin | 1 | direct | total | geohalo-ram | 123.771752 | 65.209073 | 0.527585 | loss* |
| admin | 1 | direct | total | geohalo-npz | 123.771752 | 68.253306 | 0.552799 | loss* |
| admin | 1 | direct | total | terrio-reducer | 123.771752 | 85.983441 | 0.694921 | loss* |
| admin | 1 | direct | total | extractrs | 123.771752 | 93.501109 | 0.752918 | loss* |
| admin | 1 | plan | reuse | terrio-reducer | 1.138931 | 1.029173 | 0.905715 | loss* |
| admin | 1 | plan | total | extractrs-ram | 35.641510 | 30.209120 | 0.846616 | loss |
| admin | 1 | plan-disk | reuse | terrio-reducer | 1.157647 | 1.029173 | 0.888049 | loss* |
| admin | 1 | plan-disk | total | extractrs-ram | 46.951622 | 30.209120 | 0.641213 | loss* |
| admin | 1 | plan-skv | query | extractrs-ram | 36.322211 | 30.209120 | 0.826385 | loss* |
| admin | 1 | plan-skv | reuse | terrio-reducer | 1.325777 | 1.029173 | 0.780875 | loss* |
| admin | 4 | auto | query | extractrs-ram | 50.000638 | 29.312836 | 0.587200 | loss* |
| admin | 4 | auto | query | terrio-reducer | 50.000638 | 37.130393 | 0.747459 | loss* |
| admin | 4 | direct | total | extractrs-ram | 50.233891 | 29.312836 | 0.580402 | loss* |
| admin | 4 | direct | total | terrio-reducer | 50.233891 | 37.130393 | 0.744082 | loss* |
| admin | 4 | plan | reuse | terrio-reducer | 1.187250 | 0.896084 | 0.756600 | loss* |
| admin | 4 | plan-disk | reuse | terrio-reducer | 1.206563 | 0.896084 | 0.743850 | loss* |
| admin | 4 | plan-skv | reuse | terrio-reducer | 1.390962 | 0.896084 | 0.641714 | loss* |
| admin | 4 | plan-skv | reuse | geohalo-ram | 1.390962 | 1.272333 | 0.916534 | loss* |
| admin | 4 | plan-skv | reuse | geohalo-npz | 1.390962 | 1.279565 | 0.927271 | inconclusive* |
| hex | 1 | direct | total | terrio-reducer | 235.867392 | 216.123158 | 0.913390 | loss* |

### Bundle

| Workload | CPUs | Path | Clock | Rival | Target ms | Rival ms | Ratio | Evidence |
|---|---:|---|---|---|---:|---:|---:|---|
| grid_boxes | 1 | plan-disk | total | terrio-reducer | 171.866971 | 163.218550 | 0.950030 | inconclusive* |
| grid_boxes | 4 | plan-disk | total | terrio | 96.676865 | 78.644001 | 0.808131 | loss* |

## Stack selections

The screen covers four selections and both Cogzilla follow-ups. The plan clock includes preparation on its first and only use. See [layout options](LAYOUTS.md) for all internal controls. Each row is an external loss signal before conversion pricing. The last column gives the paired ratio after each side pays its own conversion once. A dash means neither reader requires a conversion. Directions use pointwise intervals on the original clock.

| Panel | Workload | CPUs | Bands | Path | Rival | Target ms | Rival ms | Ratio | Direction | Paid ratio |
|---|---|---:|---|---|---|---:|---:|---:|---|---:|
| belgium | brussels_20_three | 4 | all | plan | terrio | 22.372834 | 20.747820 | 0.921713 | inconclusive | — |
| known | weather | 1 | all | auto | terrio | 3.629601 | 2.561039 | 0.708608 | loss | 0.254129 |
| known | weather | 1 | all | direct | terrio | 3.360958 | 2.561039 | 0.766696 | loss | — |
| known | weather | 1 | all | plan | terrio | 2.962260 | 2.561039 | 0.867864 | loss | — |
| known | weather | 1 | all | plan-skv | terrio | 3.168708 | 2.561039 | 0.801207 | loss | 0.266332 |
| known | weather | 1 | first | direct | terrio | 1.970782 | 1.821483 | 0.934027 | inconclusive | — |
| known | weather | 1 | first | plan | terrio | 2.087762 | 1.821483 | 0.866381 | loss | — |
| known | weather | 1 | first | plan-skv | terrio | 2.138567 | 1.821483 | 0.826975 | loss | 0.213110 |
| known | weather | 1 | last | plan | terrio | 1.968139 | 1.659360 | 0.853023 | loss | — |
| known | weather | 1 | last | plan-skv | terrio | 1.927133 | 1.659360 | 0.856902 | loss | 0.198622 |
| known | weather | 1 | spread | auto | terrio | 1.908588 | 1.790587 | 0.942809 | inconclusive | 0.215761 |
| known | weather | 1 | spread | plan | terrio | 2.061846 | 1.790587 | 0.863654 | loss | — |
| known | weather | 1 | spread | plan-skv | terrio | 2.179696 | 1.790587 | 0.836974 | loss | 0.210086 |
| unseen | noise | 1 | all | plan | terrio | 53.484629 | 49.953297 | 0.937074 | inconclusive | — |
| unseen | noise | 1 | first | plan | terrio | 44.369632 | 41.563609 | 0.937758 | loss | — |
| unseen | noise | 1 | last | plan | terrio | 34.789106 | 32.870465 | 0.946218 | inconclusive | — |
| unseen | noise | 1 | spread | plan | terrio | 44.145437 | 41.466532 | 0.940370 | loss | — |
| unseen | noise | 4 | last | plan | terrio | 22.418604 | 21.160374 | 0.939446 | inconclusive | — |

## Prepared files and value indexes

The mapped integral tables, [tiled inputs](CONVERSIONS.md) and BURN Parquet operator all take work to create. The BURN operator stores polygon intersections on a particular grid. An integral table also depends on the raster values. Each row is an external loss signal before conversion pricing. The last column gives the paired ratio after each side pays its own conversion once. A dash means neither reader requires a conversion. Directions use pointwise intervals on the original clock.

| Panel | Workload | CPUs | Bands | Path | Rival | Target ms | Rival ms | Ratio | Direction | Paid ratio |
|---|---|---:|---|---|---|---:|---:|---:|---|---:|
| indexes | admin | 1 | all | auto | gdal-feature-cog | 38.567683 | 35.547485 | 0.921691 | loss | 1.058276 |
| indexes | admin | 1 | all | auto | gdal-raster-cog | 38.567683 | 35.561583 | 0.921527 | loss | 1.058627 |
| indexes | admin | 1 | all | auto | prefix-direct-cog | 38.567683 | 34.637559 | 0.900228 | loss | 1.040475 |
| indexes | admin | 1 | all | auto | prefix-map | 38.567683 | 31.594520 | 0.818670 | loss | 0.919723 |
| indexes | admin | 1 | all | direct | gdal-feature-cog | 38.525467 | 35.547485 | 0.921425 | loss | 1.256513 |
| indexes | admin | 1 | all | direct | gdal-raster-cog | 38.525467 | 35.561583 | 0.923002 | loss | 1.257999 |
| indexes | admin | 1 | all | direct | prefix-direct-cog | 38.525467 | 34.637559 | 0.898192 | loss | 1.231364 |
| indexes | admin | 1 | all | direct | prefix-map | 38.525467 | 31.594520 | 0.822973 | loss | 1.096414 |
| indexes | admin | 1 | all | direct-cog | gdal-feature-cog | 39.740413 | 35.547485 | 0.893007 | loss | 0.919151 |
| indexes | admin | 1 | all | direct-cog | gdal-raster-cog | 39.740413 | 35.561583 | 0.896425 | loss | 0.921744 |
| indexes | admin | 1 | all | direct-cog | prefix-direct | 39.740413 | 34.707438 | 0.875712 | loss | 0.661647 |
| indexes | admin | 1 | all | direct-cog | prefix-direct-cog | 39.740413 | 34.637559 | 0.872021 | loss | 0.903300 |
| indexes | admin | 1 | all | direct-cog | prefix-map | 39.740413 | 31.594520 | 0.798477 | loss | 0.802663 |
| indexes | admin | 1 | all | plan | gdal-feature-cog | 41.158819 | 35.547485 | 0.861158 | loss | 1.175046 |
| indexes | admin | 1 | all | plan | gdal-raster-cog | 41.158819 | 35.561583 | 0.864960 | loss | 1.179973 |
| indexes | admin | 1 | all | plan | prefix-direct-cog | 41.158819 | 34.637559 | 0.833621 | loss | 1.142841 |
| indexes | admin | 1 | all | plan | prefix-map | 41.158819 | 31.594520 | 0.764222 | loss | 1.016039 |
| indexes | admin | 1 | all | plan-cog | gdal-feature-cog | 41.056474 | 35.547485 | 0.863599 | loss | 0.896153 |
| indexes | admin | 1 | all | plan-cog | gdal-raster-cog | 41.056474 | 35.561583 | 0.867893 | loss | 0.899424 |
| indexes | admin | 1 | all | plan-cog | prefix-direct | 41.056474 | 34.707438 | 0.839085 | loss | 0.638814 |
| indexes | admin | 1 | all | plan-cog | prefix-direct-cog | 41.056474 | 34.637559 | 0.843656 | loss | 0.881043 |
| indexes | admin | 1 | all | plan-cog | prefix-map | 41.056474 | 31.594520 | 0.767224 | loss | 0.778794 |
| indexes | admin | 1 | all | plan-skv | gdal-feature-cog | 41.639857 | 35.547485 | 0.853313 | loss | 0.991151 |
| indexes | admin | 1 | all | plan-skv | gdal-raster-cog | 41.639857 | 35.561583 | 0.854069 | loss | 0.992135 |
| indexes | admin | 1 | all | plan-skv | prefix-direct-cog | 41.639857 | 34.637559 | 0.831837 | loss | 0.973103 |
| indexes | admin | 1 | all | plan-skv | prefix-map | 41.639857 | 31.594520 | 0.758777 | loss | 0.862134 |
| indexes | boxes | 1 | all | plan-skv | numpy-integral | 43.129684 | 40.457798 | 0.935257 | inconclusive | 0.894941 |
| indexes | drive | 1 | all | auto | prefix-map | 15.171880 | 8.974311 | 0.583827 | loss | 0.405862 |
| indexes | drive | 1 | all | direct | exact-feature-cog | 42.011147 | 27.409366 | 0.654500 | loss | 6.696688 |
| indexes | drive | 1 | all | direct | gdal-feature-cog | 42.011147 | 26.804269 | 0.635900 | loss | 6.695646 |
| indexes | drive | 1 | all | direct | gdal-feature-rows-cog | 42.011147 | 26.964524 | 0.645387 | loss | 6.692574 |
| indexes | drive | 1 | all | direct | prefix-direct-cog | 42.011147 | 25.497088 | 0.609961 | loss | 6.642770 |
| indexes | drive | 1 | all | direct | prefix-map | 42.011147 | 8.974311 | 0.212431 | loss | 3.192634 |
| indexes | drive | 1 | all | direct-cog | prefix-map | 15.781887 | 8.974311 | 0.560956 | loss | 0.496046 |
| indexes | drive | 1 | all | plan | exact-feature-cog | 41.996397 | 27.409366 | 0.655892 | loss | 6.698960 |
| indexes | drive | 1 | all | plan | gdal-feature-cog | 41.996397 | 26.804269 | 0.634353 | loss | 6.676605 |
| indexes | drive | 1 | all | plan | gdal-feature-rows-cog | 41.996397 | 26.964524 | 0.640897 | loss | 6.686292 |
| indexes | drive | 1 | all | plan | prefix-direct-cog | 41.996397 | 25.497088 | 0.608549 | loss | 6.638097 |
| indexes | drive | 1 | all | plan | prefix-map | 41.996397 | 8.974311 | 0.210641 | loss | 3.182500 |
| indexes | drive | 1 | all | plan-cog | prefix-map | 14.721634 | 8.974311 | 0.599231 | loss | 0.498050 |
| indexes | drive | 1 | all | plan-skv | prefix-map | 14.073919 | 8.974311 | 0.632194 | loss | 0.407290 |
| indexes | drive | 4 | all | direct | prefix-direct-cog | 23.016884 | 19.968995 | 0.872247 | loss | 6.632244 |
| indexes | drive | 4 | all | direct | prefix-map | 23.016884 | 9.233105 | 0.392136 | loss | 5.011645 |
| indexes | drive | 4 | all | plan | prefix-direct-cog | 24.948207 | 19.968995 | 0.800079 | loss | 6.157884 |
| indexes | drive | 4 | all | plan | prefix-map | 24.948207 | 9.233105 | 0.368962 | loss | 4.625032 |
| indexes | hex | 1 | all | auto | prefix-map | 54.312130 | 46.360860 | 0.854670 | loss | 0.464462 |
| indexes | hex | 1 | all | direct | prefix-map | 75.169667 | 46.360860 | 0.623513 | loss | 2.287411 |
| indexes | hex | 1 | all | direct-cog | prefix-map | 59.061721 | 46.360860 | 0.786790 | loss | 0.547524 |
| indexes | hex | 1 | all | plan | prefix-map | 76.320609 | 46.360860 | 0.606616 | loss | 2.243994 |
| indexes | hex | 1 | all | plan-cog | prefix-map | 64.098112 | 46.360860 | 0.722288 | loss | 0.538478 |
| indexes | hex | 1 | all | plan-skv | prefix-map | 59.429264 | 46.360860 | 0.782406 | loss | 0.458645 |
| indexes | retail | 1 | all | auto | prefix-map | 37.615223 | 22.781793 | 0.609231 | loss | 0.419771 |
| indexes | retail | 1 | all | direct | prefix-map | 57.212089 | 22.781793 | 0.401062 | loss | 2.579856 |
| indexes | retail | 1 | all | direct-cog | prefix-map | 40.835751 | 22.781793 | 0.545364 | loss | 0.499452 |
| indexes | retail | 1 | all | plan | prefix-map | 57.219475 | 22.781793 | 0.402836 | loss | 2.582738 |
| indexes | retail | 1 | all | plan-cog | prefix-map | 44.528032 | 22.781793 | 0.518974 | loss | 0.496095 |
| indexes | retail | 1 | all | plan-skv | prefix-map | 38.019020 | 22.781793 | 0.596116 | loss | 0.419047 |
| indexes | retail | 4 | all | direct | prefix-map | 26.567307 | 23.583456 | 0.862566 | loss | 4.873454 |
| indexes | retail | 4 | all | plan | prefix-map | 33.603784 | 23.583456 | 0.704559 | loss | 3.866045 |
| indexes | thirty | 1 | all | auto | prefix-map | 5.199017 | 4.287596 | 0.816808 | loss | 0.404115 |
| indexes | thirty | 1 | all | direct | exact-feature-cog | 26.791997 | 15.909390 | 0.590641 | loss | 10.069301 |
| indexes | thirty | 1 | all | direct | gdal-feature-cog | 26.791997 | 18.336962 | 0.665441 | loss | 10.166328 |
| indexes | thirty | 1 | all | direct | gdal-feature-rows-cog | 26.791997 | 14.850584 | 0.551496 | loss | 10.030026 |
| indexes | thirty | 1 | all | direct | prefix-direct-cog | 26.791997 | 17.331292 | 0.636989 | loss | 10.108623 |
| indexes | thirty | 1 | all | direct | prefix-map | 26.791997 | 4.287596 | 0.160020 | loss | 4.827017 |
| indexes | thirty | 1 | all | direct | terrio-cog | 26.791997 | 11.355431 | 0.427217 | loss | 9.914007 |
| indexes | thirty | 1 | all | direct-cog | prefix-map | 5.578076 | 4.287596 | 0.770509 | loss | 0.498010 |
| indexes | thirty | 1 | all | plan | exact-feature-cog | 27.285591 | 15.909390 | 0.579459 | loss | 9.885163 |
| indexes | thirty | 1 | all | plan | gdal-feature-cog | 27.285591 | 18.336962 | 0.652386 | loss | 9.992908 |
| indexes | thirty | 1 | all | plan | gdal-feature-rows-cog | 27.285591 | 14.850584 | 0.544613 | loss | 9.853825 |
| indexes | thirty | 1 | all | plan | prefix-direct-cog | 27.285591 | 17.331292 | 0.630849 | loss | 9.955459 |
| indexes | thirty | 1 | all | plan | prefix-map | 27.285591 | 4.287596 | 0.154055 | loss | 4.739517 |
| indexes | thirty | 1 | all | plan | terrio-cog | 27.285591 | 11.355431 | 0.416995 | loss | 9.723361 |
| indexes | thirty | 1 | all | plan-cog | prefix-map | 5.065309 | 4.287596 | 0.843931 | loss | 0.498874 |
| indexes | thirty | 1 | all | plan-skv | prefix-map | 5.302183 | 4.287596 | 0.810916 | loss | 0.404132 |
| indexes | thirty | 4 | all | direct | gdal-feature-cog | 14.689055 | 12.914942 | 0.878149 | loss | 9.900892 |
| indexes | thirty | 4 | all | direct | gdal-feature-rows-cog | 14.689055 | 12.590103 | 0.857151 | loss | 9.898708 |
| indexes | thirty | 4 | all | direct | prefix-direct-cog | 14.689055 | 14.130299 | 0.947871 | inconclusive | 10.026541 |
| indexes | thirty | 4 | all | direct | prefix-map | 14.689055 | 4.299786 | 0.295294 | loss | 7.516576 |
| indexes | thirty | 4 | all | direct | terrio-cog | 14.689055 | 10.499043 | 0.702022 | loss | 9.741165 |
| indexes | thirty | 4 | all | plan | exact-feature-cog | 21.982095 | 14.100083 | 0.643183 | loss | 6.689559 |
| indexes | thirty | 4 | all | plan | gdal-feature-cog | 21.982095 | 12.914942 | 0.584270 | loss | 6.614370 |
| indexes | thirty | 4 | all | plan | gdal-feature-rows-cog | 21.982095 | 12.590103 | 0.577113 | loss | 6.622599 |
| indexes | thirty | 4 | all | plan | prefix-direct-cog | 21.982095 | 14.130299 | 0.646390 | loss | 6.665470 |
| indexes | thirty | 4 | all | plan | prefix-map | 21.982095 | 4.299786 | 0.195258 | loss | 5.032168 |
| indexes | thirty | 4 | all | plan | terrio-cog | 21.982095 | 10.499043 | 0.475269 | loss | 6.538281 |
| indexes | three | 1 | all | direct | cogzilla-cog | 7.351625 | 5.033804 | 0.665258 | loss | 35.198412 |
| indexes | three | 1 | all | direct | exact-feature-cog | 7.351625 | 4.141772 | 0.561396 | loss | 35.111703 |
| indexes | three | 1 | all | direct | gdal-feature-cog | 7.351625 | 4.167226 | 0.570727 | loss | 35.116899 |
| indexes | three | 1 | all | direct | gdal-feature-rows-cog | 7.351625 | 4.070102 | 0.553982 | loss | 35.102072 |
| indexes | three | 1 | all | direct | prefix-direct-cog | 7.351625 | 5.264940 | 0.708942 | loss | 35.249025 |
| indexes | three | 1 | all | direct | prefix-map | 7.351625 | 3.947599 | 0.529289 | loss | 17.552297 |
| indexes | three | 1 | all | direct | terrio-cog | 7.351625 | 2.204685 | 0.292945 | loss | 34.846790 |
| indexes | three | 1 | all | plan | cogzilla-cog | 7.688830 | 5.033804 | 0.644223 | loss | 33.650208 |
| indexes | three | 1 | all | plan | exact-feature-cog | 7.688830 | 4.141772 | 0.525770 | loss | 33.553179 |
| indexes | three | 1 | all | plan | gdal-feature-cog | 7.688830 | 4.167226 | 0.542588 | loss | 33.570706 |
| indexes | three | 1 | all | plan | gdal-feature-rows-cog | 7.688830 | 4.070102 | 0.519643 | loss | 33.548364 |
| indexes | three | 1 | all | plan | prefix-direct-cog | 7.688830 | 5.264940 | 0.684070 | loss | 33.713473 |
| indexes | three | 1 | all | plan | prefix-map | 7.688830 | 3.947599 | 0.511832 | loss | 16.766305 |
| indexes | three | 1 | all | plan | terrio-cog | 7.688830 | 2.204685 | 0.284484 | loss | 33.315830 |
| indexes | three | 4 | all | direct | cogzilla-cog | 7.459218 | 5.105004 | 0.682109 | loss | 18.465004 |
| indexes | three | 4 | all | direct | exact-feature-cog | 7.459218 | 4.087334 | 0.542049 | loss | 18.374338 |
| indexes | three | 4 | all | direct | gdal-feature-cog | 7.459218 | 4.129002 | 0.549449 | loss | 18.346793 |
| indexes | three | 4 | all | direct | gdal-feature-rows-cog | 7.459218 | 3.962528 | 0.534978 | loss | 18.344858 |
| indexes | three | 4 | all | direct | prefix-direct-cog | 7.459218 | 5.296782 | 0.715135 | loss | 18.497205 |
| indexes | three | 4 | all | direct | prefix-map | 7.459218 | 3.974891 | 0.531108 | loss | 14.790655 |
| indexes | three | 4 | all | direct | terrio-cog | 7.459218 | 2.816356 | 0.377619 | loss | 18.177326 |
| indexes | three | 4 | all | plan | cogzilla-cog | 7.921872 | 5.105004 | 0.643182 | loss | 17.493391 |
| indexes | three | 4 | all | plan | exact-feature-cog | 7.921872 | 4.087334 | 0.511802 | loss | 17.258368 |
| indexes | three | 4 | all | plan | gdal-feature-cog | 7.921872 | 4.129002 | 0.517577 | loss | 17.282877 |
| indexes | three | 4 | all | plan | gdal-feature-rows-cog | 7.921872 | 3.962528 | 0.502712 | loss | 17.291377 |
| indexes | three | 4 | all | plan | prefix-direct-cog | 7.921872 | 5.296782 | 0.666535 | loss | 17.437843 |
| indexes | three | 4 | all | plan | prefix-map | 7.921872 | 3.974891 | 0.501724 | loss | 13.906345 |
| indexes | three | 4 | all | plan | terrio-cog | 7.921872 | 2.816356 | 0.356672 | loss | 17.132133 |
| sparse | admin | 1 | all | auto | burn-parquet-index | 30.641416 | 8.037832 | 0.260499 | loss | 1.687779 |
| sparse | admin | 1 | all | direct | burn-parquet-index | 31.473126 | 8.037832 | 0.254467 | loss | 1.938906 |
| sparse | admin | 1 | all | plan | burn-parquet-index | 32.245161 | 8.037832 | 0.248910 | loss | 1.898205 |
| sparse | admin | 1 | all | plan-skv | burn-parquet-index | 32.399667 | 8.037832 | 0.247566 | loss | 1.613735 |
| sparse | admin | 4 | all | auto | burn-parquet-index | 13.403399 | 8.340805 | 0.615457 | loss | 2.791613 |
| sparse | admin | 4 | all | direct | burn-parquet-index | 13.480948 | 8.340805 | 0.618718 | loss | 3.917017 |
| sparse | admin | 4 | all | plan | burn-parquet-index | 13.732742 | 8.340805 | 0.597589 | loss | 3.825455 |
| sparse | admin | 4 | all | plan-skv | burn-parquet-index | 13.904996 | 8.340805 | 0.592709 | loss | 2.702190 |
