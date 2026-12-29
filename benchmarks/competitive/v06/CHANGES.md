# How the registered decisions changed

[Every matched slot](export/transitions.csv) · [3071aa4](../RECHECK.md) · [d4207ab](REGISTERED.md) · [Same-host times](PRIMARY.md)

Each release has its own public host, eligibility checks and confirmation decision. The rows below count how the registered verdicts changed for the same reader and workload. An earlier loss can become inconclusive. Only a new win supports a win claim. The separate paired study measures version speed differences on the same host.

## Direct against external settings

Rows give the 3071aa4 decision. Columns give the d4207ab decision.

| 3071aa4 / d4207ab | win | loss | equivalent | inconclusive | excluded | All |
|---|---:|---:|---:|---:|---:|---:|
| win | 87 | 0 | 0 | 0 | 0 | 87 |
| loss | 20 | 1 | 0 | 1 | 0 | 22 |
| equivalent | 0 | 0 | 0 | 0 | 0 | 0 |
| inconclusive | 15 | 0 | 0 | 0 | 0 | 15 |
| excluded | 0 | 0 | 0 | 0 | 20 | 20 |
| All | 122 | 1 | 0 | 1 | 20 | 144 |

## SKV against external settings

Rows give the 3071aa4 decision. Columns give the d4207ab decision.

| 3071aa4 / d4207ab | win | loss | equivalent | inconclusive | excluded | All |
|---|---:|---:|---:|---:|---:|---:|
| win | 114 | 0 | 0 | 0 | 0 | 114 |
| loss | 2 | 1 | 0 | 1 | 0 | 4 |
| equivalent | 0 | 0 | 0 | 0 | 0 | 0 |
| inconclusive | 6 | 0 | 0 | 0 | 0 | 6 |
| excluded | 0 | 0 | 0 | 0 | 20 | 20 |
| All | 122 | 1 | 0 | 1 | 20 | 144 |

## Every external loss signal in either run

Each ratio is that run’s own paired median of rival time divided by the target time. A flag means the rival was over 5% faster. It can coexist with uncertainty. Use the simultaneous interval to judge the evidence.

| Case | CPUs | Target | Rival | Prior ratio | Prior result | New ratio | New result | Flag |
|---|---:|---|---|---:|---|---:|---|---|
| three | 1 | Direct | terrio | 0.85254 | loss | 1.47038 | win | prior |
| three | 4 | Direct | terrio | 0.88686 | loss | 1.67415 | win | prior |
| thirty | 1 | Direct | terrio | 0.78931 | loss | 1.31840 | win | prior |
| thirty | 4 | Direct | exact-feature | 0.53077 | loss | 1.90552 | win | prior |
| thirty | 4 | Direct | exact-raster | 0.55377 | loss | 1.93709 | win | prior |
| thirty | 4 | Direct | exactextractr | 0.88336 | inconclusive | 3.09546 | win | prior |
| thirty | 4 | Direct | gdal-feature | 0.51642 | loss | 1.83146 | win | prior |
| thirty | 4 | Direct | terrio | 0.57356 | loss | 1.97575 | win | prior |
| retail | 1 | Direct | terrio | 0.73086 | loss | 1.33017 | win | prior |
| retail | 4 | Direct | terrio | 0.76834 | inconclusive | 1.63254 | win | prior |
| hex | 1 | Direct | terrio | 0.61821 | loss | 1.26094 | win | prior |
| hex | 1 | SKV | terrio | 0.84635 | loss | 1.69719 | win | prior |
| hex | 4 | Direct | terrio | 0.63342 | loss | 1.43956 | win | prior |
| drive | 1 | Direct | exact-feature | 0.70245 | loss | 1.16196 | win | prior |
| drive | 1 | Direct | exact-raster | 0.80296 | inconclusive | 1.31143 | win | prior |
| drive | 1 | Direct | gdal-feature | 0.75186 | loss | 1.13536 | win | prior |
| drive | 1 | Direct | terrio | 0.90021 | loss | 1.50177 | win | prior |
| drive | 4 | Direct | exact-feature | 0.77434 | loss | 2.44079 | win | prior |
| drive | 4 | Direct | exact-raster | 0.51033 | loss | 1.62588 | win | prior |
| drive | 4 | Direct | exactextractr | 0.84213 | inconclusive | 2.81803 | win | prior |
| drive | 4 | Direct | gdal-feature | 0.71983 | loss | 2.16972 | win | prior |
| drive | 4 | Direct | gdal-raster | 0.87928 | loss | 2.91070 | win | prior |
| drive | 4 | Direct | terrio | 0.65867 | loss | 2.12979 | win | prior |
| admin | 1 | Direct | gdal-feature | 0.65055 | loss | 0.96067 | inconclusive | prior |
| admin | 1 | Direct | gdal-raster | 0.65385 | loss | 0.93224 | loss | both |
| admin | 1 | SKV | gdal-feature | 0.64552 | loss | 0.96215 | inconclusive | prior |
| admin | 1 | SKV | gdal-raster | 0.65015 | loss | 0.93240 | loss | both |
| boxes | 1 | Direct | gdal-feature | 0.43498 | loss | 1.84120 | win | prior |
| boxes | 1 | Direct | gdal-raster | 0.87426 | loss | 3.51453 | win | prior |
| boxes | 1 | SKV | gdal-feature | 0.48700 | loss | 1.62484 | win | prior |
