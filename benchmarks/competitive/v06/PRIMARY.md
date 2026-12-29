# Same-host comparisons with 3071aa4

[All version comparisons](export/versions.csv) · [All timed cells](export/cells.csv) · [Build measurements](export/builds.csv) · [Ratios](export/comparisons.csv) · [Reader exclusions](ELIGIBILITY.md)

Each row uses one worker and one ordered workload, with both engines in the same shuffled rounds. Marginal medians are in milliseconds. Each × value is the median paired ratio of the old time to the new time. Values above one favor d4207ab. Pointwise intervals are descriptive. See the [separate registered verdict](REGISTERED.md).

## Primary nine

Plans include construction. SKV query columns assume an existing file. Paid columns add the median raster conversion. A dash denotes an unavailable result.

| Workload | CPUs | RC Direct | Direct | × | RC SKV | Auto | × | Plan | Plan on SKV | Auto paid | Plan on SKV paid |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| three | 1 | 10.520 | 6.094 | 1.732 | 2.140 | 1.467 | 1.398 | 6.493 | 1.828 | 281.675 | 282.036 |
| three | 4 | 10.639 | 6.206 | 1.723 | 2.272 | 1.539 | 1.476 | 6.550 | 1.880 | 160.217 | 160.558 |
| thirty | 1 | 42.405 | 24.689 | 1.715 | 6.214 | 4.893 | 1.268 | 24.982 | 5.033 | 285.101 | 285.241 |
| thirty | 4 | 43.563 | 15.287 | 2.813 | 6.247 | 2.516 | 2.480 | 20.576 | 3.128 | 161.194 | 161.806 |
| retail | 1 | 92.833 | 52.221 | 1.785 | 55.628 | 34.007 | 1.632 | 51.256 | 34.560 | 314.215 | 314.768 |
| retail | 4 | 49.398 | 22.339 | 2.219 | 33.157 | 13.839 | 2.385 | 28.212 | 15.030 | 172.517 | 173.708 |
| hex | 1 | 139.755 | 66.843 | 2.095 | 101.652 | 48.259 | 2.101 | 67.430 | 52.949 | 328.467 | 333.157 |
| hex | 4 | 70.581 | 30.694 | 2.308 | 39.010 | 22.431 | 1.768 | 38.148 | 24.618 | 181.109 | 183.296 |
| drive | 1 | 61.971 | 38.077 | 1.635 | 19.876 | 14.227 | 1.398 | 38.100 | 13.227 | 294.435 | 293.435 |
| drive | 4 | 62.994 | 19.894 | 3.161 | 19.568 | 6.479 | 3.028 | 20.752 | 5.875 | 165.157 | 164.553 |
| admin | 1 | 45.389 | 34.120 | 1.332 | 45.638 | 35.794 | 1.294 | 36.757 | 36.918 | 42.010 | 43.134 |
| admin | 4 | 23.170 | 13.322 | 1.748 | 23.902 | 13.420 | 1.783 | 13.664 | 13.771 | 19.715 | 20.066 |
| coast | 1 | 4.173 | 3.069 | 1.353 | 4.215 | 3.101 | 1.378 | 3.091 | 3.125 | 8.249 | 8.273 |
| coast | 4 | 4.021 | 2.338 | 1.727 | 4.163 | 2.361 | 1.753 | 2.419 | 2.456 | 7.702 | 7.797 |
| landsat | 1 | 42.760 | 37.104 | 1.149 | 38.997 | 16.316 | 2.388 | 41.468 | 16.071 | 351.016 | 350.771 |
| landsat | 4 | 16.410 | 15.752 | 1.045 | 13.080 | 7.647 | 1.706 | 15.639 | 7.377 | 213.345 | 213.075 |
| boxes | 1 | 113.325 | 25.004 | 4.518 | 101.643 | 29.587 | 3.445 | 36.282 | 38.710 | 154.368 | 163.491 |
| boxes | 4 | 43.866 | 17.406 | 2.531 | 40.614 | 15.954 | 2.557 | 15.681 | 15.986 | 100.592 | 100.623 |

The smallest rival-to-target paired ratio is shown for orientation. The final columns count rivals more than 5% faster and all eligible rivals, respectively. Choosing the smallest observed ratio is descriptive.

| Workload | CPUs | Path | ms | Rival | Rival ms | Ratio | Pointwise | Faster | Eligible |
|---|---:|---|---:|---|---:|---:|---|---:|---:|
| three | 1 | Direct | 6.094 | terrio | 8.915 | 1.4740 | 1.4624–1.6045 | 0 | 10 |
| three | 1 | SKV | 1.467 | terrio | 8.915 | 6.1138 | 5.8934–7.3409 | 0 | 10 |
| three | 1 | Plan | 6.493 | terrio | 8.915 | 1.3815 | 1.3525–1.5059 | 0 | 10 |
| three | 1 | Plan on SKV | 1.828 | terrio | 8.915 | 4.9946 | 4.7741–5.4220 | 0 | 10 |
| three | 4 | Direct | 6.206 | terrio | 9.393 | 1.5136 | 1.4948–1.5517 | 0 | 10 |
| three | 4 | SKV | 1.539 | terrio | 9.393 | 6.1231 | 5.9753–6.3687 | 0 | 10 |
| three | 4 | Plan | 6.550 | terrio | 9.393 | 1.4356 | 1.4247–1.4538 | 0 | 10 |
| three | 4 | Plan on SKV | 1.880 | terrio | 9.393 | 5.0074 | 4.9017–5.1960 | 0 | 10 |
| thirty | 1 | Direct | 24.689 | terrio | 32.008 | 1.2875 | 1.2282–1.3438 | 0 | 10 |
| thirty | 1 | SKV | 4.893 | terrio | 32.008 | 6.5302 | 6.4511–6.7267 | 0 | 10 |
| thirty | 1 | Plan | 24.982 | terrio | 32.008 | 1.2915 | 1.2512–1.3359 | 0 | 10 |
| thirty | 1 | Plan on SKV | 5.033 | terrio | 32.008 | 6.3771 | 6.0735–6.6809 | 0 | 10 |
| thirty | 4 | Direct | 15.287 | gdal-feature-rows | 22.627 | 1.5081 | 1.2076–1.7793 | 0 | 10 |
| thirty | 4 | SKV | 2.516 | gdal-feature | 22.555 | 9.0838 | 8.3782–9.5701 | 0 | 10 |
| thirty | 4 | Plan | 20.576 | gdal-feature-rows | 22.627 | 1.0962 | 1.0698–1.1187 | 0 | 10 |
| thirty | 4 | Plan on SKV | 3.128 | gdal-feature-rows | 22.627 | 7.2436 | 6.9048–7.7008 | 0 | 10 |
| retail | 1 | Direct | 52.221 | terrio | 66.408 | 1.2667 | 1.2442–1.2960 | 0 | 10 |
| retail | 1 | SKV | 34.007 | terrio | 66.408 | 1.9420 | 1.8881–1.9651 | 0 | 10 |
| retail | 1 | Plan | 51.256 | terrio | 66.408 | 1.3047 | 1.2612–1.3176 | 0 | 10 |
| retail | 1 | Plan on SKV | 34.560 | terrio | 66.408 | 1.9189 | 1.8944–1.9502 | 0 | 10 |
| retail | 4 | Direct | 22.339 | terrio | 37.703 | 1.6426 | 1.5322–1.7423 | 0 | 10 |
| retail | 4 | SKV | 13.839 | terrio | 37.703 | 2.6433 | 2.4314–2.9653 | 0 | 10 |
| retail | 4 | Plan | 28.212 | terrio | 37.703 | 1.3506 | 1.2092–1.4789 | 0 | 10 |
| retail | 4 | Plan on SKV | 15.030 | terrio | 37.703 | 2.4270 | 2.1701–2.6646 | 0 | 10 |
| hex | 1 | Direct | 66.843 | terrio | 84.525 | 1.2619 | 1.2275–1.3207 | 0 | 10 |
| hex | 1 | SKV | 48.259 | terrio | 84.525 | 1.7266 | 1.6929–1.8048 | 0 | 10 |
| hex | 1 | Plan | 67.430 | terrio | 84.525 | 1.2421 | 1.2328–1.3071 | 0 | 10 |
| hex | 1 | Plan on SKV | 52.949 | terrio | 84.525 | 1.6071 | 1.5670–1.6641 | 0 | 10 |
| hex | 4 | Direct | 30.694 | terrio | 43.142 | 1.3865 | 1.3528–1.4776 | 0 | 10 |
| hex | 4 | SKV | 22.431 | terrio | 43.142 | 1.9140 | 1.8466–2.0473 | 0 | 10 |
| hex | 4 | Plan | 38.148 | terrio | 43.142 | 1.1389 | 1.0582–1.2360 | 0 | 10 |
| hex | 4 | Plan on SKV | 24.618 | terrio | 43.142 | 1.7235 | 1.6722–1.8801 | 0 | 10 |
| drive | 1 | Direct | 38.077 | gdal-feature | 43.165 | 1.1379 | 1.1126–1.1606 | 0 | 10 |
| drive | 1 | SKV | 14.227 | gdal-feature | 43.165 | 3.0434 | 3.0019–3.0971 | 0 | 10 |
| drive | 1 | Plan | 38.100 | gdal-feature | 43.165 | 1.1286 | 1.1127–1.1464 | 0 | 10 |
| drive | 1 | Plan on SKV | 13.227 | gdal-feature | 43.165 | 3.2871 | 3.2192–3.3361 | 0 | 10 |
| drive | 4 | Direct | 19.894 | exact-raster | 31.468 | 1.6054 | 1.5469–1.6672 | 0 | 10 |
| drive | 4 | SKV | 6.479 | exact-raster | 31.468 | 4.9787 | 4.8104–5.2184 | 0 | 10 |
| drive | 4 | Plan | 20.752 | exact-raster | 31.468 | 1.5163 | 1.4706–1.5520 | 0 | 10 |
| drive | 4 | Plan on SKV | 5.875 | exact-raster | 31.468 | 5.3960 | 5.1875–5.7246 | 0 | 10 |
| admin | 1 | Direct | 34.120 | gdal-feature | 30.354 | 0.8880 | 0.8732–0.8936 | 2 | 10 |
| admin | 1 | SKV | 35.794 | gdal-feature | 30.354 | 0.8539 | 0.8390–0.8870 | 2 | 10 |
| admin | 1 | Plan | 36.757 | gdal-feature | 30.354 | 0.8272 | 0.8209–0.8322 | 2 | 10 |
| admin | 1 | Plan on SKV | 36.918 | gdal-feature | 30.354 | 0.8204 | 0.8129–0.8356 | 2 | 10 |
| admin | 4 | Direct | 13.322 | gdal-raster | 30.130 | 2.2546 | 2.0019–2.3167 | 0 | 10 |
| admin | 4 | SKV | 13.420 | gdal-raster | 30.130 | 2.2528 | 2.2133–2.2729 | 0 | 10 |
| admin | 4 | Plan | 13.664 | gdal-raster | 30.130 | 2.2021 | 2.1108–2.2448 | 0 | 10 |
| admin | 4 | Plan on SKV | 13.771 | gdal-raster | 30.130 | 2.1914 | 2.1623–2.2070 | 0 | 10 |
| coast | 1 | Direct | 3.069 | terrio | 4.205 | 1.3816 | 1.3221–1.4069 | 0 | 10 |
| coast | 1 | SKV | 3.101 | terrio | 4.205 | 1.3904 | 1.3349–1.4135 | 0 | 10 |
| coast | 1 | Plan | 3.091 | terrio | 4.205 | 1.3742 | 1.3333–1.3872 | 0 | 10 |
| coast | 1 | Plan on SKV | 3.125 | terrio | 4.205 | 1.3454 | 1.3000–1.3884 | 0 | 10 |
| coast | 4 | Direct | 2.338 | terrio | 3.919 | 1.7259 | 1.6059–1.8537 | 0 | 10 |
| coast | 4 | SKV | 2.361 | terrio | 3.919 | 1.6689 | 1.5733–1.7956 | 0 | 10 |
| coast | 4 | Plan | 2.419 | terrio | 3.919 | 1.6445 | 1.5359–1.8666 | 0 | 10 |
| coast | 4 | Plan on SKV | 2.456 | terrio | 3.919 | 1.6158 | 1.5809–1.7457 | 0 | 10 |
| landsat | 1 | Direct | 37.104 | terrio | 48.745 | 1.3081 | 1.2537–1.3317 | 0 | 9 |
| landsat | 1 | SKV | 16.316 | terrio | 48.745 | 2.9611 | 2.9014–2.9997 | 0 | 9 |
| landsat | 1 | Plan | 41.468 | terrio | 48.745 | 1.1705 | 1.1397–1.1954 | 0 | 9 |
| landsat | 1 | Plan on SKV | 16.071 | terrio | 48.745 | 3.0196 | 2.9531–3.0677 | 0 | 9 |
| landsat | 4 | Direct | 15.752 | terrio | 26.834 | 1.7138 | 1.6588–1.7780 | 0 | 9 |
| landsat | 4 | SKV | 7.647 | terrio | 26.834 | 3.4967 | 3.3955–3.5705 | 0 | 9 |
| landsat | 4 | Plan | 15.639 | terrio | 26.834 | 1.7158 | 1.6480–1.8087 | 0 | 9 |
| landsat | 4 | Plan on SKV | 7.377 | terrio | 26.834 | 3.6603 | 3.5031–3.7895 | 0 | 9 |
| boxes | 1 | Direct | 25.004 | gdal-feature | 48.379 | 1.9209 | 1.8721–1.9492 | 0 | 10 |
| boxes | 1 | SKV | 29.587 | gdal-feature | 48.379 | 1.6360 | 1.5111–1.6599 | 0 | 10 |
| boxes | 1 | Plan | 36.282 | gdal-feature | 48.379 | 1.3361 | 1.2958–1.3583 | 0 | 10 |
| boxes | 1 | Plan on SKV | 38.710 | gdal-feature | 48.379 | 1.2602 | 1.2102–1.3011 | 0 | 10 |
| boxes | 4 | Direct | 17.406 | terrio | 52.140 | 2.9839 | 2.8233–3.0970 | 0 | 10 |
| boxes | 4 | SKV | 15.954 | terrio | 52.140 | 3.2902 | 3.1509–3.3229 | 0 | 10 |
| boxes | 4 | Plan | 15.681 | terrio | 52.140 | 3.3276 | 3.1827–3.4044 | 0 | 10 |
| boxes | 4 | Plan on SKV | 15.986 | terrio | 52.140 | 3.2563 | 3.0742–3.3524 | 0 | 10 |

### What changes with four CPUs?

Each multiplier is the median one-CPU wall time divided by the median four-CPU wall time for that same method on this worker. In parentheses is the ratio of median process CPU time to median wall time in the four-CPU setting. A value near 1 there indicates about one CPU’s worth of work per second. The CPU blocks were measured separately. These ratios of marginal medians describe scaling and have no paired decision. Plan construction is charged. SKV conversion is outside this table.

| Workload | RC Direct | Direct | RC SKV | Auto | Plan | Plan on SKV |
|---|---:|---:|---:|---:|---:|---:|
| three | 0.99× (1.03) | 0.98× (1.03) | 0.94× (1.14) | 0.95× (1.12) | 0.99× (1.02) | 0.97× (1.07) |
| thirty | 0.97× (1.01) | 1.61× (1.89) | 0.99× (1.06) | 1.94× (2.14) | 1.21× (1.26) | 1.61× (1.67) |
| retail | 1.88× (2.14) | 2.34× (3.36) | 1.68× (2.01) | 2.46× (3.40) | 1.82× (2.46) | 2.30× (3.03) |
| hex | 1.98× (2.47) | 2.18× (3.20) | 2.61× (3.53) | 2.15× (3.20) | 1.77× (2.46) | 2.15× (2.93) |
| drive | 0.98× (1.01) | 1.91× (2.49) | 1.02× (1.06) | 2.20× (2.77) | 1.84× (1.69) | 2.25× (2.54) |
| admin | 1.96× (2.09) | 2.56× (3.37) | 1.91× (2.14) | 2.67× (3.39) | 2.69× (3.27) | 2.68× (3.25) |
| coast | 1.04× (1.18) | 1.31× (1.77) | 1.01× (1.17) | 1.31× (1.73) | 1.28× (1.73) | 1.27× (1.63) |
| landsat | 2.61× (3.06) | 2.36× (3.46) | 2.98× (3.53) | 2.13× (3.30) | 2.65× (3.40) | 2.18× (2.96) |
| boxes | 2.58× (3.29) | 1.44× (2.72) | 2.50× (3.54) | 1.85× (2.85) | 2.31× (2.59) | 2.42× (2.74) |

## Cold process

The parent clock spans launch through exit, including imports. The machine and OS caches are warm.

Plans include construction. SKV query columns assume an existing file. Paid columns add the median raster conversion. A dash denotes an unavailable result.

| Workload | CPUs | RC Direct | Direct | × | RC SKV | Auto | × | Plan | Plan on SKV | Auto paid | Plan on SKV paid |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| three | 4 | 44.495 | 39.083 | 1.153 | 36.784 | 34.015 | 1.074 | 39.419 | 34.615 | 173.732 | 174.332 |
| thirty | 4 | 67.127 | 44.628 | 1.492 | 38.883 | 34.931 | 1.112 | 51.833 | 35.673 | 174.648 | 175.390 |
| retail | 4 | 80.369 | 55.087 | 1.474 | 63.673 | 46.466 | 1.370 | 59.122 | 47.813 | 186.183 | 187.530 |

The smallest rival-to-target paired ratio is shown for orientation. The final columns count rivals more than 5% faster and all eligible rivals, respectively. Choosing the smallest observed ratio is descriptive.

| Workload | CPUs | Path | ms | Rival | Rival ms | Ratio | Pointwise | Faster | Eligible |
|---|---:|---|---:|---|---:|---:|---|---:|---:|
| three | 4 | Direct | 39.083 | terrio | 44.740 | 1.1448 | 1.1029–1.1738 | 0 | 10 |
| three | 4 | SKV | 34.015 | terrio | 44.740 | 1.3076 | 1.2728–1.3259 | 0 | 10 |
| three | 4 | Plan | 39.419 | terrio | 44.740 | 1.1329 | 1.0928–1.1556 | 0 | 10 |
| three | 4 | Plan on SKV | 34.615 | terrio | 44.740 | 1.2785 | 1.2356–1.3516 | 0 | 10 |
| thirty | 4 | Direct | 44.628 | terrio | 60.559 | 1.3511 | 1.2905–1.3859 | 0 | 10 |
| thirty | 4 | SKV | 34.931 | terrio | 60.559 | 1.7388 | 1.6762–1.7871 | 0 | 10 |
| thirty | 4 | Plan | 51.833 | terrio | 60.559 | 1.1535 | 1.1143–1.1915 | 0 | 10 |
| thirty | 4 | Plan on SKV | 35.673 | terrio | 60.559 | 1.6862 | 1.6687–1.7316 | 0 | 10 |
| retail | 4 | Direct | 55.087 | terrio | 77.880 | 1.3804 | 1.2896–1.4491 | 0 | 10 |
| retail | 4 | SKV | 46.466 | terrio | 77.880 | 1.6758 | 1.6030–1.7137 | 0 | 10 |
| retail | 4 | Plan | 59.122 | terrio | 77.880 | 1.3336 | 1.2442–1.3697 | 0 | 10 |
| retail | 4 | Plan on SKV | 47.813 | terrio | 77.880 | 1.5838 | 1.4894–1.6803 | 0 | 10 |
