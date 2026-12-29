# Rwanda admin · one CPU

[Registered](REGISTERED.md) · [Four calls](SPECIALISTS.md) · [Supplement design](ADMIN_PLAN.md) · [Clocks](export/admin-cells.csv) · [Pairs](export/admin-pairs.csv) · [Conversions](export/admin-builds.csv) · [Raw records](public/round-admin)

This case uses the registered 416 Rwanda reporting areas with 136,704 vertices on the population grid. The handoff describes a separate local fixture. Every ratio below uses matched calls within one job. Values above one favor 23155a0.

## Release comparison panels

Direct and SKV appear under the registered rule. The plan has its own setup-paid family. The two families use separate jobs and separate simultaneous limits.

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Simultaneous limits | Rounds | Decision |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| admin | 1 | Direct | exact-feature | query | 1 | 17.322856 | 55.633812 | 3.2104628 | 3.13884–3.29681 | 21 | win |
| admin | 1 | Direct | exact-raster | query | 1 | 17.322856 | 44.850077 | 2.5852851 | 2.51215–2.63491 | 21 | win |
| admin | 1 | Direct | GDAL feature | query | 1 | 17.322856 | 30.160695 | 1.7386544 | 1.68450–1.78644 | 21 | win |
| admin | 1 | Direct | GDAL raster | query | 1 | 17.322856 | 29.977358 | 1.7320218 | 1.67681–1.77011 | 21 | win |
| admin | 1 | Direct | exactextractr | query | 1 | 17.322856 | 98.344803 | 5.6799982 | 5.49967–6.07140 | 21 | win |
| admin | 1 | Direct | terra | query | 1 | — | — | — | — | 0 | excluded |
| admin | 1 | Direct | terrio | query | 1 | 17.322856 | 87.165858 | 5.0353697 | 4.93144–5.48120 | 21 | win |
| admin | 1 | Direct | cogzilla | query | 1 | 17.322856 | 96.050693 | 5.5626570 | 5.35465–5.81249 | 21 | win |
| admin | 1 | SKV | exact-feature | query | 1 | 17.311473 | 55.633812 | 3.2105881 | 3.05780–3.25240 | 21 | win |
| admin | 1 | SKV | exact-raster | query | 1 | 17.311473 | 44.850077 | 2.5877482 | 2.45521–2.63616 | 21 | win |
| admin | 1 | SKV | GDAL feature | query | 1 | 17.311473 | 30.160695 | 1.7414113 | 1.65504–1.78223 | 21 | win |
| admin | 1 | SKV | GDAL raster | query | 1 | 17.311473 | 29.977358 | 1.7365849 | 1.63454–1.74320 | 21 | win |
| admin | 1 | SKV | exactextractr | query | 1 | 17.311473 | 98.344803 | 5.6614503 | 5.34972–6.09623 | 21 | win |
| admin | 1 | SKV | terra | query | 1 | — | — | — | — | 0 | excluded |
| admin | 1 | SKV | terrio | query | 1 | 17.311473 | 87.165858 | 5.0240452 | 4.72091–5.48934 | 21 | win |
| admin | 1 | SKV | cogzilla | query | 1 | 17.311473 | 96.050693 | 5.5486585 | 5.29148–5.61442 | 21 | win |
| admin | 1 | Plan | Terrio.ZonalReducer | total | 4 | 24.256695 | 105.202294 | 4.3255316 | 4.25444–4.39919 | 21 | win |
| admin | 1 | Plan | GeoHalo RAM | total | 4 | 24.256695 | 101.439937 | 4.1534819 | 4.09073–4.24770 | 21 | win |
| admin | 1 | Plan | extractrs RAM | total | 4 | 24.256695 | 35.405911 | 1.4534586 | 1.40348–1.50547 | 21 | win |

## Direct version comparisons on the same worker

This diagnostic pairs 23155a0 with d4207ab in the same shuffled rounds. The raw `rc-*` labels here alone denote d4207ab. The export relabels them `prior-*`. Each process mapped the designated library. There are 13 measured single requests and 21 four-call trajectories per eligible method and budget. One warm-up precedes each block. Pointwise limits are descriptive. No decision above uses these observations.

Conversion is separate in query rows. Build compares the initial plan construction phases. Reuse compares each trajectory’s median increment over calls two through four, including cleanup in the last. The total or query clock for the plan always charges construction.

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Pointwise limits | Rounds | Direction |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| admin | 1 | SKV | prior-auto | all-in | 1 | 26.100356 | 45.566732 | 1.7420680 | 1.74014–1.76655 | 13 | win |
| admin | 1 | SKV | prior-auto | query | 1 | 19.331766 | 38.808921 | 2.0024442 | 1.99921–2.03830 | 13 | win |
| admin | 1 | Direct | prior-direct | total | 1 | 19.237237 | 40.007493 | 2.0738725 | 2.06439–2.09983 | 13 | win |
| admin | 1 | Plan | prior-plan | build | — | 18.343872 | 38.593465 | 2.1114894 | 2.09343–2.14233 | 13 | win |
| admin | 1 | Plan | prior-plan | total | 1 | 19.791207 | 40.330103 | 2.0455877 | 2.02168–2.07773 | 13 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | all-in | 1 | 26.722898 | 47.834400 | 1.7981954 | 1.76715–1.80598 | 13 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | build | — | 18.142690 | 39.100924 | 2.1552298 | 2.11012–2.18369 | 13 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | query | 1 | 19.954308 | 41.076589 | 2.0652269 | 2.02291–2.08199 | 13 | win |
| admin | 1 | SKV | prior-auto | all-in | 4 | 82.658276 | 165.763546 | 2.0044977 | 1.98755–2.02424 | 21 | win |
| admin | 1 | SKV | prior-auto | query | 4 | 75.889686 | 159.005735 | 2.0939681 | 2.07495–2.11656 | 21 | win |
| admin | 1 | SKV | prior-auto | reuse | — | 18.747974 | 39.618057 | 2.1106869 | 2.10290–2.13396 | 21 | win |
| admin | 1 | Direct | prior-direct | reuse | — | 18.821997 | 39.680746 | 2.1082350 | 2.10286–2.11883 | 21 | win |
| admin | 1 | Direct | prior-direct | total | 4 | 75.828227 | 159.032085 | 2.0986844 | 2.08962–2.11170 | 21 | win |
| admin | 1 | Plan | prior-plan | build | — | 18.388002 | 38.939431 | 2.1226922 | 2.10390–2.13058 | 21 | win |
| admin | 1 | Plan | prior-plan | reuse | — | 1.233887 | 1.500440 | 1.2192000 | 1.19986–1.23439 | 21 | win |
| admin | 1 | Plan | prior-plan | total | 4 | 23.563283 | 45.132570 | 1.9229656 | 1.90730–1.93458 | 21 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | all-in | 4 | 31.164226 | 52.946453 | 1.6921572 | 1.68253–1.70641 | 21 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | build | — | 18.050041 | 39.110107 | 2.1701893 | 2.13038–2.18482 | 21 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | query | 4 | 24.395636 | 46.188642 | 1.8843295 | 1.87037–1.90333 | 21 | win |
| admin | 1 | Plan on SKV | prior-plan-skv | reuse | — | 1.539756 | 1.713833 | 1.1127954 | 1.10472–1.11961 | 21 | win |
| admin | 4 | SKV | prior-auto | all-in | 1 | 16.249789 | 24.501211 | 1.5172973 | 1.46948–1.54334 | 13 | win |
| admin | 4 | SKV | prior-auto | query | 1 | 9.733426 | 17.784152 | 1.8141728 | 1.76194–1.89682 | 13 | win |
| admin | 4 | Direct | prior-direct | total | 1 | 9.687971 | 17.450601 | 1.8106812 | 1.71999–1.95199 | 13 | win |
| admin | 4 | Plan | prior-plan | build | — | 8.382838 | 15.967820 | 1.8935471 | 1.64971–1.92413 | 13 | win |
| admin | 4 | Plan | prior-plan | total | 1 | 9.945395 | 17.824514 | 1.7922379 | 1.58119–1.82368 | 13 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | all-in | 1 | 17.158267 | 24.983178 | 1.4401290 | 1.42927–1.50012 | 13 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | build | — | 8.824740 | 16.227473 | 1.8132548 | 1.76704–1.94379 | 13 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | query | 1 | 10.641904 | 18.266119 | 1.6883081 | 1.65752–1.79422 | 13 | win |
| admin | 4 | SKV | prior-auto | all-in | 4 | 44.006374 | 76.095038 | 1.7425254 | 1.72515–1.76488 | 21 | win |
| admin | 4 | SKV | prior-auto | query | 4 | 37.490011 | 69.377979 | 1.8676172 | 1.84650–1.89245 | 21 | win |
| admin | 4 | SKV | prior-auto | reuse | — | 9.138436 | 17.113944 | 1.8873006 | 1.82556–1.90852 | 21 | win |
| admin | 4 | Direct | prior-direct | reuse | — | 8.960813 | 17.231598 | 1.9175811 | 1.87149–1.96499 | 21 | win |
| admin | 4 | Direct | prior-direct | total | 4 | 36.287337 | 69.399161 | 1.9169244 | 1.87217–1.93285 | 21 | win |
| admin | 4 | Plan | prior-plan | build | — | 8.349743 | 16.012327 | 1.9228930 | 1.88178–1.95396 | 21 | win |
| admin | 4 | Plan | prior-plan | reuse | — | 1.257870 | 1.570601 | 1.2353486 | 1.21739–1.26775 | 21 | win |
| admin | 4 | Plan | prior-plan | total | 4 | 13.642709 | 22.567325 | 1.6464912 | 1.63694–1.68061 | 21 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | all-in | 4 | 21.494973 | 29.798143 | 1.3879184 | 1.36430–1.40549 | 21 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | build | — | 8.493008 | 15.997232 | 1.8790744 | 1.82966–1.91921 | 21 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | query | 4 | 14.978610 | 23.081084 | 1.5417014 | 1.49920–1.56820 | 21 | win |
| admin | 4 | Plan on SKV | prior-plan-skv | reuse | — | 1.547509 | 1.727805 | 1.1071600 | 1.07763–1.13760 | 21 | win |

## Setup and native persistence

Native disk includes preparation, save, close, load and all four applications. Ordered zone IDs come from the v2 file. No external ID check or sidecar is used. Each application reopens TIFF. File length and SHA-256 are read outside the clock. The earlier [Node finding](IDENTITY.md) applies to wide integer keys. This panel uses the original reporting-area IDs. Phase values are separate medians in ms.

| CPUs | Reader | Build | Save | Load | First | Later | Total | Plan B | File B |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | SKV | — | — | — | 19.328 | 18.748 | 75.890 | — | — |
| 1 | Direct | — | — | — | 19.336 | 18.822 | 75.828 | — | — |
| 1 | extractrs RAM | 28.606 | — | — | 31.049 | 1.913 | 36.838 | — | — |
| 1 | GeoHalo RAM | 82.093 | — | — | 84.315 | 1.550 | 89.189 | — | — |
| 1 | Native disk plan | 18.355 | 1.305 | 0.657 | 21.753 | 1.331 | 25.834 | 651703 | 430065 |
| 1 | Plan | 18.388 | — | — | 19.782 | 1.234 | 23.563 | 651703 | — |
| 1 | Plan on SKV | 18.050 | — | — | 19.778 | 1.540 | 24.396 | 651703 | — |
| 1 | prior-auto | — | — | — | 39.886 | 39.618 | 159.006 | — | — |
| 1 | prior-direct | — | — | — | 39.935 | 39.681 | 159.032 | — | — |
| 1 | prior-plan | 38.939 | — | — | 40.651 | 1.500 | 45.133 | 646608 | — |
| 1 | prior-plan-skv | 39.110 | — | — | 41.037 | 1.714 | 46.189 | 646608 | — |
| 1 | Terrio.ZonalReducer | 102.666 | — | — | 104.104 | 1.265 | 107.898 | — | — |
| 4 | SKV | — | — | — | 9.513 | 9.138 | 37.490 | — | — |
| 4 | Direct | — | — | — | 9.403 | 8.961 | 36.287 | — | — |
| 4 | extractrs RAM | 28.712 | — | — | 31.284 | 1.941 | 37.404 | — | — |
| 4 | GeoHalo RAM | 82.555 | — | — | 84.760 | 1.575 | 89.719 | — | — |
| 4 | Native disk plan | 8.381 | 1.282 | 0.649 | 11.979 | 1.323 | 15.944 | 651703 | 430065 |
| 4 | Plan | 8.350 | — | — | 9.860 | 1.258 | 13.643 | 651703 | — |
| 4 | Plan on SKV | 8.493 | — | — | 10.246 | 1.548 | 14.979 | 651703 | — |
| 4 | prior-auto | — | — | — | 17.758 | 17.114 | 69.378 | — | — |
| 4 | prior-direct | — | — | — | 17.436 | 17.232 | 69.399 | — | — |
| 4 | prior-plan | 16.012 | — | — | 17.753 | 1.571 | 22.567 | 646608 | — |
| 4 | prior-plan-skv | 15.997 | — | — | 17.920 | 1.728 | 23.081 | 646608 | — |
| 4 | Terrio.ZonalReducer | 46.566 | — | — | 47.898 | 1.178 | 51.484 | — | — |

## Single requests on one CPU

All eligible file-to-table rivals on that worker. The original SKV is already present for query comparisons. See the [admin CSV](export/admin-pairs.csv) for conversion-inclusive versions, plans on both sources and both budgets.

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Pointwise limits | Rounds | Direction |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| admin | 1 | SKV | GDAL raster | query | 1 | 19.331766 | 33.784702 | 1.7476256 | 1.72954–1.76559 | 13 | win |
| admin | 1 | SKV | GDAL feature | query | 1 | 19.331766 | 33.923622 | 1.7548124 | 1.73887–1.76967 | 13 | win |
| admin | 1 | SKV | exact-raster | query | 1 | 19.331766 | 54.919180 | 2.8384508 | 2.80898–2.87025 | 13 | win |
| admin | 1 | SKV | exact-feature | query | 1 | 19.331766 | 70.014636 | 3.6227484 | 3.59941–3.67256 | 13 | win |
| admin | 1 | SKV | terrio | query | 1 | 19.331766 | 105.096741 | 5.4341737 | 5.39925–5.45603 | 13 | win |
| admin | 1 | SKV | extractrs | query | 1 | 19.331766 | 32.074100 | 1.6591031 | 1.60609–1.68242 | 13 | win |
| admin | 1 | SKV | geohalo | query | 1 | 19.331766 | 84.036567 | 4.3470714 | 4.32131–4.39744 | 13 | win |
| admin | 1 | SKV | burnscars | query | 1 | 19.331766 | 25.844779 | 1.3347090 | 1.32088–1.35356 | 13 | win |
| admin | 1 | SKV | exactcover | query | 1 | 19.331766 | 27.262372 | 1.4116523 | 1.38907–1.41341 | 13 | win |
| admin | 1 | SKV | controlledburn-rs | query | 1 | 19.331766 | 23.574188 | 1.2163558 | 1.15596–1.22675 | 13 | win |
| admin | 1 | SKV | controlledburn-033 | query | 1 | 19.331766 | 23.670777 | 1.2217224 | 1.20982–1.23717 | 13 | win |
| admin | 1 | Direct | GDAL raster | total | 1 | 19.237237 | 33.784702 | 1.7508542 | 1.74873–1.77240 | 13 | win |
| admin | 1 | Direct | GDAL feature | total | 1 | 19.237237 | 33.923622 | 1.7656187 | 1.75137–1.77396 | 13 | win |
| admin | 1 | Direct | exact-raster | total | 1 | 19.237237 | 54.919180 | 2.8589366 | 2.83288–2.86870 | 13 | win |
| admin | 1 | Direct | exact-feature | total | 1 | 19.237237 | 70.014636 | 3.6483746 | 3.62042–3.67339 | 13 | win |
| admin | 1 | Direct | terrio | total | 1 | 19.237237 | 105.096741 | 5.4607604 | 5.42187–5.49931 | 13 | win |
| admin | 1 | Direct | extractrs | total | 1 | 19.237237 | 32.074100 | 1.6620152 | 1.60773–1.68449 | 13 | win |
| admin | 1 | Direct | geohalo | total | 1 | 19.237237 | 84.036567 | 4.3658957 | 4.33597–4.40881 | 13 | win |
| admin | 1 | Direct | burnscars | total | 1 | 19.237237 | 25.844779 | 1.3454224 | 1.32359–1.36682 | 13 | win |
| admin | 1 | Direct | exactcover | total | 1 | 19.237237 | 27.262372 | 1.4142193 | 1.40786–1.43241 | 13 | win |
| admin | 1 | Direct | controlledburn-rs | total | 1 | 19.237237 | 23.574188 | 1.2170602 | 1.15876–1.23938 | 13 | win |
| admin | 1 | Direct | controlledburn-033 | total | 1 | 19.237237 | 23.670777 | 1.2310283 | 1.22088–1.23896 | 13 | win |

## Four requests on one CPU

| Case | CPUs | Path | Rival | Clock | Calls | Path ms | Rival ms | Ratio | Pointwise limits | Rounds | Direction |
|---|---:|---|---|---|---:|---:|---:|---:|---|---:|---|
| admin | 1 | Native disk plan | Terrio.ZonalReducer | total | 4 | 25.834402 | 107.898361 | 4.1715415 | 4.13385–4.21363 | 21 | win |
| admin | 1 | Native disk plan | GeoHalo RAM | total | 4 | 25.834402 | 89.188984 | 3.4487763 | 3.41886–3.47860 | 21 | win |
| admin | 1 | Native disk plan | extractrs RAM | total | 4 | 25.834402 | 36.837538 | 1.4179704 | 1.40398–1.44826 | 21 | win |
| admin | 1 | Plan | Terrio.ZonalReducer | total | 4 | 23.563283 | 107.898361 | 4.5948282 | 4.56486–4.62456 | 21 | win |
| admin | 1 | Plan | GeoHalo RAM | total | 4 | 23.563283 | 89.188984 | 3.7907651 | 3.76103–3.82826 | 21 | win |
| admin | 1 | Plan | extractrs RAM | total | 4 | 23.563283 | 36.837538 | 1.5835572 | 1.54322–1.60452 | 21 | win |
