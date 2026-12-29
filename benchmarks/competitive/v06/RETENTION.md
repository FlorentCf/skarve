# Memory and persistent bytes

[Every measurement in bytes](export/retention.csv) · [Raw observations](public/next-retention) · [First attempts](attempts/README.md) · [Timed paths](TRAJECTORIES.md)

Each method starts a new process for each CPU budget and workload. The diagnostic checks all four answers. It supplies no timings to the main study. Peak RSS includes imports, validation, native libraries and returned results through the fourth call. Private growth compares the first result with the state immediately before operator construction. The before, prepared, first, fourth and released snapshots are in the CSV. Some libraries defer construction into their first call. The released snapshot still contains the outputs and can include allocator state.

## Ranges across fixed and changing inputs

| Engine | Valid | Counter B | CSR B | File B | Sidecar B | Private growth MiB | Peak MiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| plan | 18/18 | 8,617–13,707,604 | — | — | — | 13.18–33.07 | 42.30–84.16 |
| plan-disk | 18/18 | 8,617–13,707,604 | — | 5,387–8,812,929 | 168–41,118 | 17.41–63.74 | 224.45–283.05 |
| terrio-reducer | 18/18 | 0 | — | — | — | 46.57–104.71 | 108.02–170.60 |
| geohalo-ram | 18/18 | — | 42,116–38,148,740 | — | — | 16.98–214.29 | 305.30–602.22 |
| extractrs-ram | 18/18 | — | — | — | — | 8.63–75.49 | 276.26–417.93 |
| geohalo-npz | 18/18 | — | 42,116–38,148,740 | 45,767–38,294,413 | 112–125 | 17.02–199.72 | 305.25–601.89 |

The Skarve counter covers the native plan. It excludes the external ID mapping. Terrio.ZonalReducer reported zero retained bytes after first use on every case. Its process still used memory. GeoHalo exposes the CSR data, indices and row pointers, a lower bound for its whole operator. The extractrs coverage cache exposes feature IDs and basin count without a public byte counter. A dash means the item was absent or unmeasured. Neither this Terrio reducer nor the extractrs cache exposes a native persistence method in the tested interface.

## Largest retained plan by case

Numbers below use the larger of the two CPU budgets for each metric. File and sidecar sizes are from a separate round trip. A disk plan here includes a checked ID sidecar because native SKZP loses identity. Its adapter imports an additional vector reader, which affects resident memory.

| Study | Case | RAM B | Reloaded B | SKZP B | ID sidecar B | CSR B | NPZ B | Grid sidecar B |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| arrivals | grid_admin | 4290705 | 4290705 | 2619810 | 4318 | 35329812 | 35379901 | 118 |
| arrivals | grid_boxes | 13707604 | 13707604 | 8812929 | 41118 | 38148740 | 38294413 | 118 |
| fixed | admin | 646608 | 646608 | 425053 | 4318 | 475020 | 492037 | 112 |
| fixed | boxes | 13707604 | 13707604 | 8812929 | 41118 | 38148740 | 38294413 | 118 |
| fixed | drive | 611957 | 611957 | 387276 | 278 | 595228 | 610677 | 125 |
| fixed | hex | 7195377 | 7195377 | 4622490 | 37022 | 15099516 | 15204685 | 121 |
| fixed | retail | 2051656 | 2051656 | 1306993 | 2718 | 10747880 | 10789473 | 123 |
| fixed | thirty | 77491 | 77491 | 48951 | 168 | 4060976 | 4074019 | 125 |
| fixed | three | 8617 | 8617 | 5387 | 168 | 42116 | 45767 | 123 |
