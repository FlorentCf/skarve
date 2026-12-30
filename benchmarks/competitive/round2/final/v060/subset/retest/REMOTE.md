# HTTP receipts for both tile sizes

[Decision](README.md) · [Correctness](CHECKS.md) · [Original profiles](http.csv) · [Both cold-open series](cold.csv) · [Corrected HTTP method](../../RECHECK.md)

The two loopback panels use a 512 × 512 raster with 20 bands, one COG and one SKV. Each HTTP response has 12 ms of simulated latency. Plain URLs and synthetic signed URLs are tested. Times are medians over five starts. The 256 and 128 panels ran on different machines. They check request behavior and do not provide paired tile-speed comparisons.

All 65 historical profiles agreed with the approved version, including 9 that still read overlapping payloads. Normal queries retain a final identity check. Only use the opt-in immutable setting with objects that will never change. A fully cached answer can otherwise be stale. Changes during physical reads and HTTP 412 refusals were checked separately.

## Revised default · 256 pixels

Run [52787922955](https://github.com/FlorentCf/skarve/actions/runs/52787922955). The tables separate opening with no header, using a saved header and using it with the immutable option.

| Source | File bytes | Header bytes | Charged bytes | Invalid cases | Mutations | HTTP 412 cases | Transactions |
|---|---|---|---|---|---|---|---|
| geotiff | 4717709 | 865 | 1152 | 33 | 14 | 10 | 4 |
| skv | 11487972 | 6337 | 32992 | 32 | 14 | 10 | 4 |

| Source | URL | Policy | Open | Payload GETs | Final probe | Repeat | Open ms | Query ms | Combined ms |
|---|---|---|---|---|---|---|---|---|---|
| geotiff | Plain | plain | 2 | 1 | 1 | 2 | 65.172 | 25.909 | 91.1 |
| geotiff | Plain | cache | 0 | 1 | 1 | 2 | 0.265 | 25.744 | 26.01 |
| geotiff | Plain | immutable | 0 | 1 | 0 | 0 | 0.256 | 13.461 | 13.719 |
| geotiff | Signed | immutable | 0 | 1 | 0 | 0 | 0.265 | 13.469 | 13.734 |
| geotiff | Signed | plain | 2 | 1 | 1 | 2 | 105.973 | 65.966 | 171.912 |
| geotiff | Signed | cache | 0 | 1 | 1 | 2 | 0.251 | 66.645 | 66.899 |
| skv | Plain | immutable | 0 | 5 | 0 | 0 | 0.404 | 33.039 | 33.463 |
| skv | Plain | cache | 0 | 5 | 1 | 2 | 0.363 | 44.658 | 45.021 |
| skv | Plain | plain | 1 | 6 | 1 | 2 | 52.858 | 97.926 | 150.833 |
| skv | Signed | cache | 0 | 5 | 1 | 2 | 0.413 | 85.367 | 85.78 |
| skv | Signed | plain | 1 | 6 | 1 | 2 | 53.054 | 138.103 | 191.656 |
| skv | Signed | immutable | 0 | 5 | 0 | 0 | 0.428 | 32.748 | 33.184 |

## Explicit size · 128 pixels

Run [52787934833](https://github.com/FlorentCf/skarve/actions/runs/52787934833). The tables separate opening with no header, using a saved header and using it with the immutable option.

| Source | File bytes | Header bytes | Charged bytes | Invalid cases | Mutations | HTTP 412 cases | Transactions |
|---|---|---|---|---|---|---|---|
| geotiff | 4717709 | 865 | 1152 | 33 | 14 | 10 | 4 |
| skv | 12023116 | 21709 | 74192 | 32 | 14 | 10 | 4 |

| Source | URL | Policy | Open | Payload GETs | Final probe | Repeat | Open ms | Query ms | Combined ms |
|---|---|---|---|---|---|---|---|---|---|
| geotiff | Plain | plain | 2 | 1 | 1 | 2 | 65.781 | 26.563 | 92.227 |
| geotiff | Plain | cache | 0 | 1 | 1 | 2 | 0.365 | 26.33 | 26.7 |
| geotiff | Plain | immutable | 0 | 1 | 0 | 0 | 0.366 | 13.898 | 14.248 |
| geotiff | Signed | immutable | 0 | 1 | 0 | 0 | 0.413 | 14.012 | 14.425 |
| geotiff | Signed | plain | 2 | 1 | 1 | 2 | 106.409 | 66.88 | 173.285 |
| geotiff | Signed | cache | 0 | 1 | 1 | 2 | 0.418 | 67.385 | 67.798 |
| skv | Plain | immutable | 0 | 5 | 0 | 0 | 0.667 | 28.24 | 28.907 |
| skv | Plain | cache | 0 | 5 | 1 | 2 | 0.636 | 40.605 | 41.241 |
| skv | Plain | plain | 1 | 6 | 1 | 2 | 53.704 | 94.211 | 147.94 |
| skv | Signed | cache | 0 | 5 | 1 | 2 | 0.683 | 81.096 | 81.773 |
| skv | Signed | plain | 1 | 6 | 1 | 2 | 53.795 | 135.009 | 188.798 |
| skv | Signed | immutable | 0 | 5 | 0 | 0 | 0.695 | 28.368 | 29.064 |
