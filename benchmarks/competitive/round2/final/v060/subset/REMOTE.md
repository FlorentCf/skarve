# HTTP and header cache on 516d5cc

[Decision](README.md) · [Raw records](public/remote-repeat) · [Cold opens](cold.csv) · [All original policies](http.csv) · [Protocol correction](../RECHECK.md)

Run [52729180161](https://github.com/FlorentCf/skarve/actions/runs/52729180161) kept the corrected wire comparison, a worker-local range service and a generated 20-band image. Each response had 12 ms of simulated latency. Times in ms are medians across five fresh opens. Totals use paired open and first query measurements. Caching a header saves the discovery requests. A read of uncached data still needs the file.

| Format | Address | Mode | Open requests | Data GETs | End probe | Repeat requests | Open ms | Open + query ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| COG | plain | plain | 2 | 1 | 1 | 2 | 66.498 | 93.198 |
| COG | plain | cache | 0 | 1 | 1 | 2 | 0.329 | 27.195 |
| COG | plain | immutable | 0 | 1 | 0 | 0 | 0.339 | 14.546 |
| COG | signed | immutable | 0 | 1 | 0 | 0 | 0.320 | 14.602 |
| COG | signed | plain | 2 | 1 | 1 | 2 | 106.892 | 173.828 |
| COG | signed | cache | 0 | 1 | 1 | 2 | 0.316 | 67.943 |
| SKV | plain | immutable | 0 | 5 | 0 | 0 | 0.599 | 28.721 |
| SKV | plain | cache | 0 | 5 | 1 | 2 | 0.588 | 41.047 |
| SKV | plain | plain | 1 | 6 | 1 | 2 | 53.790 | 148.061 |
| SKV | signed | cache | 0 | 5 | 1 | 2 | 0.618 | 81.605 |
| SKV | signed | plain | 1 | 6 | 1 | 2 | 53.855 | 188.109 |
| SKV | signed | immutable | 0 | 5 | 0 | 0 | 0.621 | 28.686 |

## Identity and reuse

`plain` uses no header cache. `cache` uses the saved SKHD header and verifies the object on the first query. `immutable` uses the explicit `http.assume_immutable` option. Only use this option with genuinely immutable objects. A warm, fully cached answer can otherwise be stale. Conditional payload reads and explicit transaction boundaries still check the object. A local range server cannot measure actual cloud latency.

| Format | Invalid cases | Changes | HTTP 412 | Explicit queries | Header bytes | Node |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| geotiff | 33 | 14 | 10 | 4 | 865 | v22.23.5 |
| skv | 32 | 14 | 10 | 4 | 21707 | v22.23.5 |

The verifier checks request methods, ranges, validators, answers, quarantine, malformed or oversized inputs and synthetic query-string markers in snapshots. See [the complete checks](../remote_review.py) and [fixture](../remote060.py). Separate local reader results and the low-level callback difference are in [QUERY.md](QUERY.md).

## Unchanged overlap

All 65 original open-policy profiles matched `c49fa75` including the answer, range digest, request counts and body sizes. The 9 profiles below still fetch some bytes twice. Duplicate bytes are the body total less the union of intervals. These are existing costs.

| Workload | API | Policy | GETs | Total bytes | Duplicate bytes |
| --- | --- | --- | ---: | ---: | ---: |
| landsat | carve | baseline | 13 | 8721509 | 774 |
| landsat | carve | source | 13 | 8721509 | 774 |
| landsat | zonal_stats | source | 13 | 8721509 | 774 |
| fragments | carve | baseline | 154 | 3727653 | 774 |
| fragments | carve | source | 154 | 3727653 | 774 |
| fragments | zonal_stats | source | 153 | 3727653 | 774 |
| stack | carve | baseline | 141 | 60935771 | 742 |
| stack | carve | source | 141 | 60935771 | 742 |
| stack | zonal_stats | source | 128 | 60935771 | 742 |
