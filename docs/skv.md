# Compile and serve an SKV snapshot

SKV v0 is an **optional, self-contained, lossless serving format** for repeated
raster queries. An SKV stores typed source samples, original mask bytes,
interpretation metadata, and optional hierarchical tile summaries in one file.
Querying it needs neither the original TIFF/COG nor a sidecar. The ordinary
direct TIFF/COG path remains valid whenever preprocessing is not worthwhile.

SKV builds and serves across **Linux, macOS, and Windows**. It decodes zlib
packets with `libdeflate`, which is compiled in and has a per-call allocator
capped at 64 KiB inside the 8 MiB reader scratch allowance. Builds without the
Cargo feature `fast-codecs` use the Rust decoder `zlib-rs` instead, with the same
checksums and results. `access_layout.deflate_decoder` names the decoder.
Cancellation is checked before and after each bounded decode (at most 4 MiB
output).

Known remote HTTP/HTTPS SKV sources combine registration and their 16 KiB
bootstrap into one validated range request. A query downloads several parts of the
file at the same time (up to `http.max_concurrency`, at most 64), and parts that follow
each other with one request, without unselected bytes between them. Use an explicit `format: "skv"` when the URL has
a non-SKV suffix. Query-boundary generation checks contact the provider via
conditional `HEAD` (or uncached conditional byte-0 `GET` for query-bearing
signed URLs). Subsequent ranges remain conditional (`If-Match`). Registration
requires a 16 KiB range and download allowance even when the response cache is
disabled. See the exact [format and transport contract](skv-format-v0.md).

## Installed conversion and queries

These commands use the mathematical fixtures from the source archive. Fixture
generation uses NumPy/rasterio as test dependencies; Skarve itself owns conversion,
source access, decoding, geometry and aggregation.

```sh
python examples/generate_fixtures.py example-data
skarve compile example-data/original.tif --output example-data/snapshot.skv \
  --chunk-edge 64 --band-group 4 --codec deflate
skarve verify-skv example-data/snapshot.skv
skarve infuse example-data/snapshot.skv
skarve carve example-data/snapshot.skv example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max
```

The output must be new. Compilation performs complete typed verification before
atomic no-replace finalization. `verify-skv` is an explicit complete-object check;
ordinary serving checks the pinned generation and the pages/payloads it reads.
Full-file verification is not hidden in each cold query.

Run the installed Python and Node examples, each using a fresh output filename:

```sh
python examples/python_skv.py --fixture example-data/fixture.json \
  --output example-data/python.skv
node examples/node_skv.mjs example-data/fixture.json example-data/node.skv
```

Each example closes the original reader, registers the SKV, consumes a complete
`carve` result and a bounded `cleave` batch. Node calls the native engine directly;
it requires no Python worker. All band indices refer to the registered mapping.

The underlying calls are `source.compile(path, **options)` in Python and
`await source.compile(path, options)` in Node. Explicit complete verification is
`engine.verify_skv(path)` / `await engine.verifySkv(path)`. The
[API](api.md), [batch schema](batch.md) and [cancellation contract](backends.md)
apply to SKV as to other readers.

## Optional encoding and summaries

`chunk_edge` accepts `64`, `128`, `256`, or `"auto"` (default). Under `auto`, Skarve selects
`128` for multi-band (≥ 2 bands) multi-byte (≥ 2 bytes/sample) rasters larger than 512×512
pixels (reducing boundary decode work 4× across bands and keeping chunk payloads
L1/L2-cache-friendly), and `256` for 1-byte (`Byte`/`Int8`), single-band, or smaller (≤ 512 px
on either side) rasters. `band_group` accepts 1..64, `codec` `none`/`deflate`, and
`compression_level` 0..9. `predictor` defaults to `auto`, which deterministically
selects `byte_delta_v1` for deflated rasters where every band has scalar width ≥ 2 bytes
(16/32/64-bit integers and floats) and `none` for 1-byte (`Byte`/`Int8`) or uncompressed
(`codec="none"`) rasters. Explicit `--chunk-edge` and `--predictor` overrides are always
respected verbatim. `byte_delta_v1` preserves every sample bit while
applying byte-plane horizontal differencing before compression; the concrete resolved
`predictor`, `chunk_edge`, `payload_layout`, and `band_group` are recorded in both the SKV
header and the compilation receipt.

`payload_layout="band"` remains the default: each band's tile has its own
compressed payload. The optional `row_group_v1` layout places rows from a
bounded group of bands in one payload, retaining the selected predictor and
the exact original masks. It is intended for testing repeated multiband reads.
Use `--payload-layout row_group_v1` in the CLI or the same `payload_layout`
option in Python and Node:

```sh
skarve compile example-data/original.tif --output example-data/grouped.skv \
  --chunk-edge 128 --band-group 40 --predictor byte_delta_v1 \
  --payload-layout row_group_v1
```

`band_group` is a maximum. Groups split at scalar-width changes and the bounded
packet size. A 128×128 tile of 40 Float32 bands fits one group; some other
type/tile combinations split. Selecting one band still fetches and decodes its
whole group. This can substantially increase single-band traffic, including
exactextract's per-band reads. Grouping does not change arithmetic, band order,
validity, source verification, query memory limits or the default backend.
Treat it as an explicit experimental workload choice until the measured serving
profile is qualified. Old independent-band SKV files remain supported; older
readers reject the grouped format's required feature flag.

Summaries are enabled by default. `--no-summaries` or `summaries=False`/`false`
builds the raw control. To query an existing summarized file through the raw path,
register `{"location":"example-data/snapshot.skv","use_summaries":false}`.
For sums and means, `carve` can use a summary wherever the zone covers an
entire block. This includes a block along the outline if every pixel has
coverage 1. A fractional pixel or a hole still requires the raw values.
For a median or quantile, Skarve can also use the range and count to skip
values that cannot change the answer. It reads the remaining blocks again
as needed. Local workers can collect the final candidates in parallel when
their buffers fit. HTTP reads keep their original order.

An unrepresentable aggregate disables summaries for that object with an
explicit reason, while preserving raw samples.

The optional exactextract build can query the same SKV through
`backend="exactextract"` and `numerical_policy="exactextract_fractional_v030"`.
Its processor uses raw normalized values, with its own declared policy; it does
not silently consume native summaries. Feature/raster strategy, memory and
cooperative cancellation are governed by the [backend contract](backends.md).
Native strict remains the ordinary default.

The explicit [band-major recipe](skv-band-major.md) documents R12's measured
`band_group=1` option for raster-sequential exactextract, including CLI, Python
and Node calls, native tradeoffs and the full cost of retaining two layouts.
It does not replace the native or ordered-selection recipe.

The explicit [ordered source-selection interface](ordered-source.md) supports
the ordered nonnegative policy (`ordered_nonnegative_sum_v1`) without summaries. It is distinct from the
fractional polygon API. The same guide describes lossless compilation of an
explicit existing TIFF overview; it is never selected or generated implicitly.

## HTTP and resource limits

SKV uses the existing bounded conditional range reader. A remote object needs a
stable strong ETag and correct Range/If-Match behavior. For a generated small file,
the included loopback helper permits a credential-free serving check:

```python
import json
import sys
sys.path.insert(0, "examples")
from range_server import served
from skarve import Skarve

with open("example-data/polygon.json") as stream:
    polygon = json.load(stream)
with served("example-data/snapshot.skv") as server, Skarve() as sk:
    # The helper uses a fixed TIFF-shaped URL; explicit format identifies SKV.
    with sk.infuse({"location": server.url, "format": "skv",
                    "http": {"allow_http": True}}) as source:
        answer = source.carve(zone=polygon, metrics=["sum", "mean"])
    print(answer["bands"])
    print(server.snapshot())
```

This is a local HTTP check, not an R2/WAN result. No upload is implied. Remote
failures invalidate that reader: close it and register the current object again.
Never accept a partial scientific result after a failed operation.

An SKV reader allows 65,536 logical reads per query, except for full scans
such as `zonal_stats`. The summary path in `carve` has a separate limit of
16,384 raw windows. This counts repeated reads across quantile passes and
band groups. Neither count is a count of physical HTTP requests.

Compiler `working_bytes` ranges from 16 to 256 MiB (default 64 MiB, minimum
working allocation 32 MiB). Some source layouts require an explicit 128 MiB
allowance. Reader, query, HTTP request, byte, cache and batch output limits
remain separate. An SKV
v0 object is limited to 128 GiB and 64 stored bands. Independent payloads
allow at most 131,072 typed leaf records; ordered grouped payloads allow at most
16,777,216. Metadata
has additional limits. Complex/64-bit integer samples, rotated/reprojected grids
and arbitrary TIFF tag reconstruction are outside this lossless contract.

See the [binary specification](skv-format-v0.md) for supported types, raw-bit and
mask semantics, corruption checks, version behavior and complete cost accounting.
Rebuild the snapshot explicitly when the source changes; SKV is not an in-place
mutable raster database. Conversion and retained original-plus-SKV storage are
preparation costs and belong beside cold-query timings.
