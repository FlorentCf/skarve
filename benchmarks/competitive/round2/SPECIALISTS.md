# Four calls with setup included

[All 54 decisions](export/specialist.csv) · [Builds and calls](REUSE.md) · [Crossings](export/crossovers.csv) · [Fixed raw data](public/next-fixed) · [Arrivals raw data](public/next-arrivals) · [Methods](METHODS.md)

Each side starts with the input zones, constructs its operator, opens each raster and returns four checked tables. The Skarve target is the RAM plan applied to TIFF. The endpoint includes cleanup. Each eligible comparison has 21 measured rounds. The simultaneous limits cover the separate 54-slot family. Ratios divide rival time by plan time within each round.

| Panel | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| arrivals | 12 | 0 | 0 | 0 | 0 | 0 |
| fixed | 42 | 0 | 0 | 0 | 0 | 0 |
| All | 54 | 0 | 0 | 0 | 0 | 0 |

| Rival | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| extractrs-ram | 18 | 0 | 0 | 0 | 0 | 0 |
| geohalo-ram | 18 | 0 | 0 | 0 | 0 | 0 |
| terrio-reducer | 18 | 0 | 0 | 0 | 0 | 0 |
| All | 54 | 0 | 0 | 0 | 0 | 0 |

## One source reopened four times

First gives the earliest cumulative call where the median paired ratio exceeds one. Sustained requires that lead through call four. Both are descriptive.

| Case | CPUs | Rival | Plan ms | Rival ms | Ratio | Limits | Decision | First | Sustained |
|---|---:|---|---:|---:|---:|---|---|---:|---:|
| admin | 1 | extractrs RAM | 24.256695 | 35.405911 | 1.4534586 | 1.40348–1.50547 | win | 1 | 1 |
| admin | 1 | GeoHalo RAM | 24.256695 | 101.439937 | 4.1534819 | 4.09073–4.24770 | win | 1 | 1 |
| admin | 1 | Terrio.ZonalReducer | 24.256695 | 105.202294 | 4.3255316 | 4.25444–4.39919 | win | 1 | 1 |
| admin | 4 | extractrs RAM | 12.822377 | 35.378590 | 2.7339417 | 2.40981–2.88511 | win | 1 | 1 |
| admin | 4 | GeoHalo RAM | 12.822377 | 100.701917 | 7.8141424 | 7.22153–8.01285 | win | 1 | 1 |
| admin | 4 | Terrio.ZonalReducer | 12.822377 | 45.774971 | 3.5526484 | 3.26727–3.62562 | win | 1 | 1 |
| boxes | 1 | extractrs RAM | 95.903725 | 356.518355 | 3.7162730 | 3.46652–3.77334 | win | 1 | 1 |
| boxes | 1 | GeoHalo RAM | 95.903725 | 792.406553 | 8.2928413 | 8.20537–8.42329 | win | 1 | 1 |
| boxes | 1 | Terrio.ZonalReducer | 95.903725 | 245.811286 | 2.5753298 | 2.52554–2.62436 | win | 1 | 1 |
| boxes | 4 | extractrs RAM | 55.733230 | 238.318285 | 4.3090134 | 4.09621–4.35548 | win | 1 | 1 |
| boxes | 4 | GeoHalo RAM | 55.733230 | 735.272908 | 13.2496706 | 12.82590–13.44612 | win | 1 | 1 |
| boxes | 4 | Terrio.ZonalReducer | 55.733230 | 153.928498 | 2.7651699 | 2.65908–2.82845 | win | 1 | 1 |
| drive | 1 | extractrs RAM | 152.609904 | 194.527228 | 1.2773606 | 1.25605–1.30484 | win | 1 | 1 |
| drive | 1 | GeoHalo RAM | 152.609904 | 174.892608 | 1.1485517 | 1.13372–1.18305 | win | 1 | 1 |
| drive | 1 | Terrio.ZonalReducer | 152.609904 | 164.014587 | 1.0748756 | 1.05918–1.09027 | win | 1 | 1 |
| drive | 4 | extractrs RAM | 85.545957 | 106.850935 | 1.2400229 | 1.15484–1.28653 | win | 1 | 1 |
| drive | 4 | GeoHalo RAM | 85.545957 | 103.456786 | 1.2055866 | 1.11929–1.24446 | win | 1 | 1 |
| drive | 4 | Terrio.ZonalReducer | 85.545957 | 151.825991 | 1.7672562 | 1.65020–1.79605 | win | 1 | 1 |
| hex | 1 | extractrs RAM | 213.227695 | 464.659099 | 2.1790321 | 2.13206–2.20032 | win | 1 | 1 |
| hex | 1 | GeoHalo RAM | 213.227695 | 685.532468 | 3.2175082 | 3.10916–3.25299 | win | 1 | 1 |
| hex | 1 | Terrio.ZonalReducer | 213.227695 | 261.762061 | 1.2174834 | 1.20364–1.24216 | win | 1 | 1 |
| hex | 4 | extractrs RAM | 122.930519 | 379.646972 | 3.1071815 | 3.01948–3.43739 | win | 1 | 1 |
| hex | 4 | GeoHalo RAM | 122.930519 | 673.078792 | 5.5174580 | 5.39466–6.06250 | win | 1 | 1 |
| hex | 4 | Terrio.ZonalReducer | 122.930519 | 208.635770 | 1.7237203 | 1.67239–1.87345 | win | 1 | 1 |
| retail | 1 | extractrs RAM | 195.710835 | 321.823267 | 1.6416904 | 1.62129–1.67173 | win | 1 | 1 |
| retail | 1 | GeoHalo RAM | 195.710835 | 356.723779 | 1.8229241 | 1.79426–1.84244 | win | 1 | 1 |
| retail | 1 | Terrio.ZonalReducer | 195.710835 | 237.978622 | 1.2147139 | 1.19228–1.23876 | win | 1 | 1 |
| retail | 4 | extractrs RAM | 110.996295 | 218.884578 | 1.9884780 | 1.89707–2.07725 | win | 1 | 1 |
| retail | 4 | GeoHalo RAM | 110.996295 | 263.045565 | 2.3807790 | 2.30243–2.54745 | win | 1 | 1 |
| retail | 4 | Terrio.ZonalReducer | 110.996295 | 212.711008 | 1.9186017 | 1.83892–2.01437 | win | 1 | 1 |
| thirty | 1 | extractrs RAM | 111.852298 | 142.954164 | 1.2834103 | 1.26026–1.31118 | win | 1 | 1 |
| thirty | 1 | GeoHalo RAM | 111.852298 | 179.116672 | 1.6014533 | 1.58598–1.62023 | win | 1 | 1 |
| thirty | 1 | Terrio.ZonalReducer | 111.852298 | 138.700508 | 1.2461322 | 1.22272–1.26428 | win | 1 | 1 |
| thirty | 4 | extractrs RAM | 82.068463 | 115.392803 | 1.3998784 | 1.34373–1.42984 | win | 1 | 1 |
| thirty | 4 | GeoHalo RAM | 82.068463 | 126.866606 | 1.5503169 | 1.50498–1.56134 | win | 1 | 1 |
| thirty | 4 | Terrio.ZonalReducer | 82.068463 | 131.566764 | 1.6052049 | 1.57428–1.62855 | win | 1 | 1 |
| three | 1 | extractrs RAM | 26.613401 | 42.724341 | 1.6088486 | 1.58558–1.63718 | win | 1 | 1 |
| three | 1 | GeoHalo RAM | 26.613401 | 48.582450 | 1.8326729 | 1.80802–1.85813 | win | 1 | 1 |
| three | 1 | Terrio.ZonalReducer | 26.613401 | 33.232418 | 1.2468314 | 1.23161–1.27784 | win | 1 | 1 |
| three | 4 | extractrs RAM | 26.511075 | 41.946660 | 1.5849275 | 1.55137–1.60017 | win | 1 | 1 |
| three | 4 | GeoHalo RAM | 26.511075 | 47.685650 | 1.8069113 | 1.77247–1.82732 | win | 1 | 1 |
| three | 4 | Terrio.ZonalReducer | 26.511075 | 33.363620 | 1.2616450 | 1.23226–1.32140 | win | 1 | 1 |

## Four different rasters in sequence

First gives the earliest cumulative call where the median paired ratio exceeds one. Sustained requires that lead through call four. Both are descriptive.

| Case | CPUs | Rival | Plan ms | Rival ms | Ratio | Limits | Decision | First | Sustained |
|---|---:|---|---:|---:|---:|---|---|---:|---:|
| grid_admin | 1 | extractrs RAM | 140.507296 | 560.247794 | 3.9620860 | 3.91023–4.11761 | win | 1 | 1 |
| grid_admin | 1 | GeoHalo RAM | 140.507296 | 691.341368 | 4.8917912 | 4.78153–5.10631 | win | 1 | 1 |
| grid_admin | 1 | Terrio.ZonalReducer | 140.507296 | 345.482392 | 2.4423337 | 2.41837–2.49108 | win | 1 | 1 |
| grid_admin | 4 | extractrs RAM | 60.105362 | 459.387864 | 7.6216123 | 7.22136–7.74520 | win | 1 | 1 |
| grid_admin | 4 | GeoHalo RAM | 60.105362 | 607.651065 | 10.0638328 | 9.50601–10.22891 | win | 1 | 1 |
| grid_admin | 4 | Terrio.ZonalReducer | 60.105362 | 154.140101 | 2.5613403 | 2.42285–2.65412 | win | 1 | 1 |
| grid_boxes | 1 | extractrs RAM | 120.256911 | 417.575558 | 3.4652757 | 3.38949–3.54270 | win | 1 | 1 |
| grid_boxes | 1 | GeoHalo RAM | 120.256911 | 652.167290 | 5.4381700 | 5.36610–5.64394 | win | 1 | 1 |
| grid_boxes | 1 | Terrio.ZonalReducer | 120.256911 | 214.949854 | 1.7940190 | 1.76700–1.85148 | win | 1 | 1 |
| grid_boxes | 4 | extractrs RAM | 55.204402 | 263.451533 | 4.7577032 | 4.46935–4.89012 | win | 1 | 1 |
| grid_boxes | 4 | GeoHalo RAM | 55.204402 | 556.830609 | 10.1289037 | 9.47797–10.43252 | win | 1 | 1 |
| grid_boxes | 4 | Terrio.ZonalReducer | 55.204402 | 132.314805 | 2.3965828 | 2.21750–2.48167 | win | 1 | 1 |

## Changes from d4207ab

These are independent decisions from separate runs. Each ratio comes from matched rounds within its own job. Only the [Rwanda diagnostic](ADMIN.md) pairs both experimental builds on one worker. The [transition file](export/changes.csv) includes unchanged decisions.

| Panel | Case | CPUs | Target | Rival | d4207ab | Ratio | 23155a0 | Ratio |
|---|---|---:|---|---|---|---:|---|---:|
| fixed | admin | 1 | Plan | extractrs RAM | loss | 0.846616 | win | 1.453459 |

The [loss ledger](LOSSES.md) also covers earlier prefixes, later applications, other Skarve paths and the separate four-layer bundle.
