# Remote opens, cached reads and changes to a file

[First study](public/remote060) · [Parser correction](RECHECK.md) · [Corrected study](public/remote-repeat) · [All medians](cold.csv) · [Original HTTP profiles](http.csv)

**Pass on `6f90496`.** Both formats opened from a saved header without making an HTTP request. With ordinary settings a query still verified the current object. Use `assume_immutable` only for genuinely immutable URLs. The opt-in can return the previous answer from a fully populated cache if that promise is broken.

## What crossed the wire

The [fixture](remote060.py) generated one 20-band 512 × 512 Float32 COG with NoData and a verified default SKV from it. Both inputs stayed on a worker-local range server. We used five cold starts per condition, shuffled the three modes and injected 12 ms of delay per response. Each first query asked for six statistics across 20 bands in a small rectangle. A second query used the same handle. The medians below use the corrected study. Each time is a median of open plus first query on the same handle, excluding fixture setup and export.

| Format | Mode | Open requests | First query data GETs | Final probe | Repeat requests | Plain URL ms | Signed URL ms |
|---|---|---:|---:|---:|---:|---:|---:|
| COG | No cache | 2 | 1 | 1 | 2 | 92.420 | 173.592 |
| COG | SKHD | 0 | 1 | 1 | 2 | 26.823 | 67.833 |
| COG | SKHD and immutable | 0 | 1 | 0 | 0 | 14.441 | 14.320 |
| SKV | No cache | 1 | 6 | 1 | 2 | 147.846 | 188.777 |
| SKV | SKHD | 0 | 5 | 1 | 2 | 40.981 | 81.783 |
| SKV | SKHD and immutable | 0 | 5 | 0 | 0 | 28.581 | 28.827 |

The first SKV read without a snapshot includes a directory transfer. Requests can overlap in time. Request counts and round trips need separate interpretation. These timings depend on loopback TCP behavior, response delay, range coalescing, tile organization and the query. They do not predict latency at a cloud provider.

For both formats, the cold cached open took under 1 ms at the median. Ordinary verification used `HEAD` on plain URLs or a conditional `GET bytes=0-0` on URLs with a query. After the first ordinary query, warm queries checked before and after the operation. Explicit transactions verified physically even when the ordinary mode trusted the cached version.

## What the tests established

- **Saved bytes.** We inflated each SKHD v1 snapshot, parsed every field and matched all stored ranges against the original file. We checked the raw and inflated bytes for unique synthetic query keys, values and a request-header marker. All markers were absent. The canonical key retained the scheme, host, nondefault port and path. The separate [Rust caller](consumer.rs) also checked that user information, the query, a fragment and the default HTTPS port disappear from an example key. It checked the path keys for S3, GS and Azure without contacting those services. The corrected parser verified the exact strong ETag. The COG header occupied 865 bytes on disk for 1,024 source bytes. SKV used 21,705 bytes for 74,064 source bytes with the directory, or 16,384 source bytes with only the bootstrap. Cache admission charged 128 bytes per range in addition to the data.
- **Access.** Rotating the signed query parameter kept the same path usable. Bytes, base64 and file paths worked. The exact cache budget succeeded and one byte less failed. A header opened by Node 22 from the Python export produced identical bytes on re-export. Local Direct and SKV sums matched an integer oracle. Remote results matched local results. No public evidence contains live URLs with query strings, authentication headers or snapshots.
- **Refusals.** The 33 COG and 32 SKV invalid cases per run all refused without a request. They include corrupted and truncated files, bad version, damaged checksum, extra bytes, oversize files and inline inputs, missing paths, conflicting representations, wrong location, wrong manifest size or ETag, local usage, weak settings and whole-file verification conflicts. A weak or absent ETag blocked the opt-in through both the source and table APIs. Default one-shot `zonal_stats` still allowed the weaker Last-Modified policy. A weak snapshot could not enable immutable mode.
- **Mutation.** Across both formats and both address types, each run covered 28 changes. In eight mid-query cases the first range returned 206 and a later range returned 412. There were 20 cases with 412 responses in all, including stale opens and no-payload default checks. Eight more cases returned changed validators despite the condition. Every affected query failed. After restoring the original object, reusing the reader for the original or an outside polygon, exporting a header and starting another transaction all failed without network traffic.
- **Explicit transactions.** Four healthy transactions yielded a source-bound proof. Four changed the ETag after provisional results and failed at final verification. The tests use the native session operations `begin_verified_source_query` and `end_verified_source_query`. Applications must withhold provisional results until the latter succeeds.
- **Warm changes.** The corrected run added eight cases. On the four ordinary handles a change between two reads failed immediately. Four opt-in handles returned the cached answer with no contact, then failed on the next uncached read. All eight handles stayed quarantined after the physical failure.

The 65 original open-policy records matched `c49fa75` exactly, including their answer and request-range digests. Nine profiles still fetched overlapping bytes, including six of the 50 calls in the 25 API pair comparisons. The explicit-gap policies had zero overlap. The original band-planar controls retained eight payload GETs on the first call and zero on the repeat.

## How to inspect the trace

[Loopback transport](loopback060.py) · [Node interop](remote060.mjs) · [Offline scorer](remote_review.py)

A request records `[method, first_byte, last_byte, status, If-Match, response_ETag, query_label, test_header_seen]`. A plain HEAD has bounds −1, −1. Validator codes are 0 absent, 1 original, 2 changed, 3 weak. A and B label the two generated query parameters. The dash marks a URL without a query. The server changed its response ETag and underlying object bytes under a lock. All timestamps in the raw call records are elapsed microseconds. The two workers have separate timing tables.

This audit exercises the public reader contract on controlled objects. It does not certify external object stores, the integrity of a provider's ETag implementation or the contents of arbitrary user-provided metadata.
