# HTTP receipts for both tile sizes

[Decision](README.md) · [Correctness](CHECKS.md) · [Original profiles](http.csv) · [Both cold-open series](cold.csv) · [Corrected HTTP method](../../../RECHECK.md)

The two loopback panels use a 512 × 512 raster with 20 bands, one COG and one SKV. Each HTTP response has 12 ms of simulated latency. Plain URLs and synthetic signed URLs are tested. Times are medians over five starts. The 256 and 128 panels ran on different machines. They check request behavior and do not provide paired tile-speed comparisons.

All 65 historical profiles agreed with the approved version, including 9 that still read overlapping payloads. Normal queries retain a final identity check. Only use the opt-in immutable setting with objects that will never change. A fully cached answer can otherwise be stale. Changes during physical reads and HTTP 412 refusals were checked separately.

## Revised default · 256 pixels

Run [52808466144](https://github.com/FlorentCf/skarve/actions/runs/52808466144). The tables separate opening with no header, using a saved header and using it with the immutable option.

| Source | File bytes | Header bytes | Charged bytes | Invalid cases | Mutations | HTTP 412 cases | Transactions |
|---|---|---|---|---|---|---|---|
| geotiff | 4717709 | 865 | 1152 | 33 | 14 | 10 | 4 |
| skv | 11487972 | 6337 | 32992 | 32 | 14 | 10 | 4 |

| Source | URL | Policy | Open | Payload GETs | Final probe | Repeat | Open ms | Query ms | Combined ms |
|---|---|---|---|---|---|---|---|---|---|
| geotiff | Plain | plain | 2 | 1 | 1 | 2 | 66.715 | 27.184 | 93.884 |
| geotiff | Plain | cache | 0 | 1 | 1 | 2 | 0.341 | 26.965 | 27.318 |
| geotiff | Plain | immutable | 0 | 1 | 0 | 0 | 0.358 | 14.396 | 14.754 |
| geotiff | Signed | immutable | 0 | 1 | 0 | 0 | 0.411 | 14.386 | 14.714 |
| geotiff | Signed | plain | 2 | 1 | 1 | 2 | 107.529 | 67.964 | 175.597 |
| geotiff | Signed | cache | 0 | 1 | 1 | 2 | 0.367 | 67.919 | 68.261 |
| skv | Plain | immutable | 0 | 5 | 0 | 0 | 0.444 | 34.828 | 35.269 |
| skv | Plain | cache | 0 | 5 | 1 | 2 | 0.453 | 47.189 | 47.651 |
| skv | Plain | plain | 1 | 6 | 1 | 2 | 53.498 | 101.134 | 154.701 |
| skv | Signed | cache | 0 | 5 | 1 | 2 | 0.466 | 87.868 | 88.316 |
| skv | Signed | plain | 1 | 6 | 1 | 2 | 53.692 | 142.042 | 195.642 |
| skv | Signed | immutable | 0 | 5 | 0 | 0 | 0.484 | 35.05 | 35.541 |

## Explicit size · 128 pixels

Run [52808479878](https://github.com/FlorentCf/skarve/actions/runs/52808479878). The tables separate opening with no header, using a saved header and using it with the immutable option.

| Source | File bytes | Header bytes | Charged bytes | Invalid cases | Mutations | HTTP 412 cases | Transactions |
|---|---|---|---|---|---|---|---|
| geotiff | 4717709 | 865 | 1152 | 33 | 14 | 10 | 4 |
| skv | 12023116 | 21713 | 74192 | 32 | 14 | 10 | 4 |

| Source | URL | Policy | Open | Payload GETs | Final probe | Repeat | Open ms | Query ms | Combined ms |
|---|---|---|---|---|---|---|---|---|---|
| geotiff | Plain | plain | 2 | 1 | 1 | 2 | 66.639 | 27.195 | 93.776 |
| geotiff | Plain | cache | 0 | 1 | 1 | 2 | 0.364 | 26.951 | 27.315 |
| geotiff | Plain | immutable | 0 | 1 | 0 | 0 | 0.381 | 14.142 | 14.528 |
| geotiff | Signed | immutable | 0 | 1 | 0 | 0 | 0.433 | 14.433 | 14.866 |
| geotiff | Signed | plain | 2 | 1 | 1 | 2 | 106.809 | 67.975 | 174.813 |
| geotiff | Signed | cache | 0 | 1 | 1 | 2 | 0.449 | 67.439 | 67.882 |
| skv | Plain | immutable | 0 | 5 | 0 | 0 | 0.67 | 28.587 | 29.241 |
| skv | Plain | cache | 0 | 5 | 1 | 2 | 0.652 | 40.573 | 41.225 |
| skv | Plain | plain | 1 | 6 | 1 | 2 | 53.833 | 94.456 | 148.1 |
| skv | Signed | cache | 0 | 5 | 1 | 2 | 0.673 | 80.861 | 81.555 |
| skv | Signed | plain | 1 | 6 | 1 | 2 | 53.342 | 135.144 | 188.903 |
| skv | Signed | immutable | 0 | 5 | 0 | 0 | 0.703 | 28.418 | 29.125 |
