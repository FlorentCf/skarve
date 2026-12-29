# Charging geometry construction

[54 specialist comparisons](export/specialist.csv) · [Setup and persistence](TRAJECTORIES.md) · [Long reuse](LONG.md) · [Retention](RETENTION.md)

The separately declared family compares the in-memory TIFF plan with three RAM operators. The endpoint includes building the operator and applying it four times. Each row has 21 measured rounds if eligible. The simultaneous limits account for all 54 slots.

| Panel | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| arrivals | 12 | 0 | 0 | 0 | 0 | 0 |
| fixed | 41 | 1 | 0 | 0 | 0 | 1 |
| All | 53 | 1 | 0 | 0 | 0 | 1 |

| Rival | Wins | Losses | Equivalent | Uncertain | Excluded | Over 5% slower |
|---|---:|---:|---:|---:|---:|---:|
| extractrs-ram | 17 | 1 | 0 | 0 | 0 | 1 |
| geohalo-ram | 18 | 0 | 0 | 0 | 0 | 0 |
| terrio-reducer | 18 | 0 | 0 | 0 | 0 | 0 |
| All | 53 | 1 | 0 | 0 | 0 | 1 |

## Same source reopened four times

First and sustained give the earliest cheaper cumulative request and the first that stays cheaper through call four. A dash indicates no such observation or an exclusion.

| Workload | CPUs | Rival | Plan ms | Rival ms | Ratio | Limits | Verdict | First | Sustained |
|---|---:|---|---:|---:|---:|---|---|---:|---:|
| admin | 1 | extractrs-ram | 35.6415 | 30.2091 | 0.84662 | 0.8214–0.8760 | loss | — | — |
| admin | 1 | geohalo-ram | 35.6415 | 65.2091 | 1.83300 | 1.8106–1.8485 | win | 1 | 1 |
| admin | 1 | terrio-reducer | 35.6415 | 85.9834 | 2.41495 | 2.3835–2.4364 | win | 1 | 1 |
| admin | 4 | extractrs-ram | 16.9529 | 29.3128 | 1.72217 | 1.5594–1.7930 | win | 1 | 1 |
| admin | 4 | geohalo-ram | 16.9529 | 62.7110 | 3.69986 | 3.4083–3.8208 | win | 1 | 1 |
| admin | 4 | terrio-reducer | 16.9529 | 37.1304 | 2.17284 | 2.0206–2.2352 | win | 1 | 1 |
| boxes | 1 | extractrs-ram | 84.2795 | 294.7742 | 3.48333 | 3.3873–3.5548 | win | 1 | 1 |
| boxes | 1 | geohalo-ram | 84.2795 | 538.7368 | 6.41799 | 6.3395–6.6100 | win | 1 | 1 |
| boxes | 1 | terrio-reducer | 84.2795 | 179.6524 | 2.11431 | 2.0702–2.1451 | win | 1 | 1 |
| boxes | 4 | extractrs-ram | 45.4970 | 217.3197 | 4.70050 | 4.4390–4.8638 | win | 1 | 1 |
| boxes | 4 | geohalo-ram | 45.4970 | 493.0164 | 10.77969 | 10.3889–11.1889 | win | 1 | 1 |
| boxes | 4 | terrio-reducer | 45.4970 | 126.8296 | 2.76392 | 2.6312–2.8768 | win | 1 | 1 |
| drive | 1 | extractrs-ram | 112.4067 | 173.7651 | 1.55772 | 1.5139–1.5800 | win | 1 | 1 |
| drive | 1 | geohalo-ram | 112.4067 | 168.4214 | 1.49178 | 1.4608–1.5195 | win | 1 | 1 |
| drive | 1 | terrio-reducer | 112.4067 | 136.8413 | 1.21707 | 1.2000–1.2343 | win | 1 | 1 |
| drive | 4 | extractrs-ram | 66.5069 | 98.8978 | 1.48663 | 1.4628–1.5057 | win | 1 | 1 |
| drive | 4 | geohalo-ram | 66.5069 | 96.4022 | 1.45054 | 1.4224–1.4636 | win | 1 | 1 |
| drive | 4 | terrio-reducer | 66.5069 | 129.6121 | 1.94285 | 1.9161–1.9698 | win | 1 | 1 |
| hex | 1 | extractrs-ram | 167.9085 | 417.4354 | 2.51118 | 2.4037–2.6624 | win | 1 | 1 |
| hex | 1 | geohalo-ram | 167.9085 | 528.0233 | 3.17905 | 3.0470–3.3619 | win | 1 | 1 |
| hex | 1 | terrio-reducer | 167.9085 | 216.1232 | 1.28990 | 1.2563–1.3602 | win | 1 | 1 |
| hex | 4 | extractrs-ram | 101.5985 | 338.3420 | 3.32547 | 3.1777–3.4738 | win | 1 | 1 |
| hex | 4 | geohalo-ram | 101.5985 | 502.3764 | 4.89774 | 4.8019–5.1378 | win | 1 | 1 |
| hex | 4 | terrio-reducer | 101.5985 | 197.6878 | 1.92001 | 1.7877–2.0199 | win | 1 | 1 |
| retail | 1 | extractrs-ram | 148.0236 | 318.0081 | 2.14433 | 2.1153–2.1737 | win | 1 | 1 |
| retail | 1 | geohalo-ram | 148.0236 | 346.5529 | 2.33338 | 2.2944–2.3857 | win | 1 | 1 |
| retail | 1 | terrio-reducer | 148.0236 | 200.8198 | 1.36170 | 1.3333–1.3762 | win | 1 | 1 |
| retail | 4 | extractrs-ram | 77.0146 | 211.0196 | 2.73309 | 2.4968–2.8799 | win | 1 | 1 |
| retail | 4 | geohalo-ram | 77.0146 | 233.3653 | 3.03014 | 2.8371–3.2221 | win | 1 | 1 |
| retail | 4 | terrio-reducer | 77.0146 | 186.5668 | 2.40501 | 2.2121–2.5186 | win | 1 | 1 |
| thirty | 1 | extractrs-ram | 84.1635 | 149.0813 | 1.76929 | 1.7499–1.8069 | win | 1 | 1 |
| thirty | 1 | geohalo-ram | 84.1635 | 175.9970 | 2.10349 | 2.0804–2.1311 | win | 1 | 1 |
| thirty | 1 | terrio-reducer | 84.1635 | 118.7861 | 1.41683 | 1.3930–1.4341 | win | 1 | 1 |
| thirty | 4 | extractrs-ram | 63.7241 | 99.8282 | 1.57197 | 1.5298–1.6071 | win | 1 | 1 |
| thirty | 4 | geohalo-ram | 63.7241 | 113.3915 | 1.78078 | 1.7537–1.8090 | win | 1 | 1 |
| thirty | 4 | terrio-reducer | 63.7241 | 112.3673 | 1.76461 | 1.7527–1.7857 | win | 1 | 1 |
| three | 1 | extractrs-ram | 21.1327 | 43.9468 | 2.08307 | 2.0538–2.1098 | win | 1 | 1 |
| three | 1 | geohalo-ram | 21.1327 | 48.3179 | 2.28413 | 2.2450–2.3241 | win | 1 | 1 |
| three | 1 | terrio-reducer | 21.1327 | 32.0285 | 1.51605 | 1.4951–1.5368 | win | 1 | 1 |
| three | 4 | extractrs-ram | 21.9743 | 43.2322 | 1.98517 | 1.9345–2.0205 | win | 1 | 1 |
| three | 4 | geohalo-ram | 21.9743 | 47.0990 | 2.15242 | 2.1089–2.2123 | win | 1 | 1 |
| three | 4 | terrio-reducer | 21.9743 | 31.9655 | 1.46619 | 1.4382–1.5045 | win | 1 | 1 |

## Four different rasters in sequence

First and sustained give the earliest cheaper cumulative request and the first that stays cheaper through call four. A dash indicates no such observation or an exclusion.

| Workload | CPUs | Rival | Plan ms | Rival ms | Ratio | Limits | Verdict | First | Sustained |
|---|---:|---|---:|---:|---:|---|---|---:|---:|
| grid_admin | 1 | extractrs-ram | 109.7111 | 437.9084 | 3.97463 | 3.5433–4.1175 | win | 1 | 1 |
| grid_admin | 1 | geohalo-ram | 109.7111 | 510.3718 | 4.60307 | 4.2174–4.7688 | win | 1 | 1 |
| grid_admin | 1 | terrio-reducer | 109.7111 | 257.2929 | 2.33806 | 2.1198–2.3666 | win | 1 | 1 |
| grid_admin | 4 | extractrs-ram | 44.5693 | 353.5613 | 7.93337 | 7.3505–8.1437 | win | 1 | 1 |
| grid_admin | 4 | geohalo-ram | 44.5693 | 466.7302 | 10.46804 | 9.7092–10.6990 | win | 1 | 1 |
| grid_admin | 4 | terrio-reducer | 44.5693 | 112.6144 | 2.53288 | 2.3542–2.6896 | win | 1 | 1 |
| grid_boxes | 1 | extractrs-ram | 102.1049 | 331.2592 | 3.23192 | 3.1582–3.4357 | win | 1 | 1 |
| grid_boxes | 1 | geohalo-ram | 102.1049 | 474.4939 | 4.64778 | 4.5538–4.7834 | win | 1 | 1 |
| grid_boxes | 1 | terrio-reducer | 102.1049 | 163.7274 | 1.58179 | 1.4520–1.6387 | win | 1 | 1 |
| grid_boxes | 4 | extractrs-ram | 44.6802 | 210.0922 | 4.68558 | 4.3933–4.7824 | win | 1 | 1 |
| grid_boxes | 4 | geohalo-ram | 44.6802 | 394.9975 | 8.84586 | 8.4558–9.0596 | win | 1 | 1 |
| grid_boxes | 4 | terrio-reducer | 44.6802 | 96.0121 | 2.13928 | 2.0312–2.2190 | win | 1 | 1 |
