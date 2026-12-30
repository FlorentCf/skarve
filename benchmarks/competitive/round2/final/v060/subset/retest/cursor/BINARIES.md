# Which binaries ran in the first-pass repeats?

[Decision](README.md) · [Reader timings](READERS.md) · [Supplementary receipt validation](diagnostic_receipts.py) · [Both records](stability-runs.json)

**The candidate and reference libraries match across all three workers. The standalone CLI checksum differs.** I retained both repeat studies and the original failure. I did not replace a worker or ask GitHub for a particular CPU.

The [installation step](../../../../../../env/install.sh#L86-L91) builds a library and the `skarve` command from the same frozen source. [SKV construction](../../../../../../band_probe.py#L142-L153) launches [Python](../../../../../../band_worker.py#L34-L56). Queries use [the Python reader](../../../../../../band_worker.py#L17-L28) and [the library selected by the harness](../../../../../../run.py#L139-L147). For each successful timed or warm-up query, [the monitor](../../../../../../v06/pairs.py#L182-L214) reads the live process mappings, requires exactly the expected engine library and records the mapped version. No standalone CLI command is in this clock.

| Study | Candidate library | Reference library | Companion CLI | Verified mappings |
|---|---|---|---|---:|
| [First](public/layout-unseen/receipt.json) | `30b936bc` | `82106c4d` | `33128d01` | 11,904 |
| [Repeat A](stability/a/layout-unseen/receipt.json) | `30b936bc` | `82106c4d` | `5c738aa5` | 11,904 |
| [Repeat B](stability/b/layout-unseen/receipt.json) | `30b936bc` | `82106c4d` | `5c738aa5` | 11,904 |

The [inherited validator](../stability_retest.py#L29-L68) requires all three checksums to match the first worker. **That strict comparison failed twice.** The extra CLI hashes are also present in [the earlier probes](public/probes/receipt.json), and the first worker’s CLI hash appears in [the earlier partitions check](public/partitions/receipt.json). Both records predate the timing work. The archives do not establish why the executable bytes differed or whether the two CLIs are interchangeable.

I added a separate diagnostic replay after observing this difference. It first reproduces both original validation failures. It then pins the three exact measurement and review pairs, both actual CLI hashes and both library hashes. It checks every reported mapping, the harness source, driver history, build options, inputs, orders, outputs and CPU assignments. [The resulting records](stability-runs.json) preserve `same_cli=false` and `same_libraries=true`. These results describe the Python library queries. They do not satisfy the original all-binary identity requirement or reverse the first-pass hold.

The [main repeat](public/fresh-unseen) is a separate, preselected study. Its 21 process pairs and its decision are unchanged. This distinction affects the scope of the supplementary evidence only.
