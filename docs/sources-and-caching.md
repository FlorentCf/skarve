# Sources and caching

`infuse(source)` opens an owned reader from a local path or supported source
specification. The computational engine is independent of COG and preparation.
No universal full-raster conversion or duplication is required. CRS, band
mapping, masks, NoData and scale/offset follow the declared
[numerical/source contracts](NUMERICS.md).

An optional [SKV v0 snapshot](skv.md) can serve through these same interfaces
without the original source. Its own object generation and band mapping govern
cache identity; the original provenance is never followed during serving. Native
summary eligibility and the optional backend's numerical policy remain explicit.
SKV's directory/transport caches are bounded independently of decoded query
caching, and `use_summaries:false` provides the raw control on the same object.

For a native `carve` query, Skarve merges partial tile results in the same
order at every thread count. It works in groups so a histogram of many bands
need not keep every tile's bins in memory. The target for these results is
16 MiB, or up to 64 MiB when retaining quantile samples. One tile can require
more, in which case the group contains just that tile. The estimate in
`streaming.reducer_bound_bytes` includes the group and the combined results.
Geometry, decoded blocks, caches and any extra passes for exact quantiles
have separate costs.

Source registration returns identity, metadata and access-layout diagnostics;
`source.inspect()` refreshes its observed state. A detected mutation invalidates
the operation. Index handles remain tied to their verified source and build ID.
Do not suppress these checks to keep a retained cache warm.

## TIFF files

Skarve reads GeoTIFF, BigTIFF and COG files itself, on disk and over HTTP. It reads

- integers of 1 to 16, 32 and 64 bits and floats of 16, 32 and 64 bits;
- uncompressed files, and Deflate, LZW, ZSTD and PackBits with any predictor;
- tiles or strips, any byte order, and bands stored one after the other or mixed;
- NoData, scale, offset, unit and description of each band;
- the coordinate system, also if it has no EPSG code but only a projection with its
  parameters, as in products of MODIS, land cover of the US and many polar grids;
- masks inside the file, masks in a file `.msk`, and alpha bands;
- overviews inside the file, if the source specification asks for one;
- what GDAL and QGIS keep in a file `.aux.xml` next to the raster, and world files.

Files next to the raster are only used if it is on disk.

Everything else needs a build with GDAL, which then reads such a file more slowly:
JPEG, LERC, WebP and other compressions, complex numbers, positions given by control
points, masks that differ between the bands, and coordinate systems on a rare datum
that only the EPSG dataset describes. A build without GDAL names what it cannot read. In
Python, [`zonal_stats`](zonal-stats.md#rasters) reads such files through `rasterio` if that
is installed. `source.inspect()["diagnostics"]["reader"]` is `skarve_native_geotiff` if
GDAL is not involved, and `sk.call({"op": "backends"})["gdal"]` tells whether a build
has it.

Which pixels are missing is decided as in GDAL, with a few differences:

- A NoData value is compared as the file stores it, also for 16-bit floats and for
  64-bit integers too long for a float.
- 64-bit integers must be exact in a 64-bit float, which holds up to 2⁵³. Others stop
  the query with an error, unless they are missing.
- If the raster has a mask but the chosen overview has none, opening it fails. GDAL
  would take all of its pixels as valid.

## Zarr stores

**Raster arrays.** The native v2 and v3 readers take `[rows, columns]` or
`[bands, rows, columns]`. For a four-dimensional array, select a time or
level first. Pixels can be signed or unsigned 8-, 16- or 32-bit integers,
or 32- or 64-bit floats. This excludes boolean, 16-bit float and 64-bit
integer pixels. These limits apply to the raster values. Coordinate arrays
can also contain 64-bit integers.

In v2, the only supported filter is `shuffle`. Chunks can be uncompressed
or compressed with zlib, gzip, Zstandard or Blosc. In v3, use a regular
chunk grid. The reader understands `bytes`, `transpose`, `gzip`, `zstd`,
`blosc`, `crc32c` and `sharding_indexed`.

**Position.** The transform comes from the `GeoTransform` or `proj:transform`
attribute (of the array, its `grid_mapping` variable or the root group), and
otherwise from evenly spaced `x`/`y` coordinates. If a store has both, they must
describe the same cells, or opening it fails. This happens when xarray slices,
flips or coarsens a dataset: the coordinates follow, but `GeoTransform` still
describes the original raster and would misplace every polygon. Write the
transform again before saving (`ds.rio.write_transform()` in rioxarray), or
remove the attribute to use the coordinates. Coordinates may name the centers of
the cells or their first corners.

When inferring a grid from cell centers, Skarve checks the spacing along
the whole axis. For Float32 coordinates, it allows for rounding of the
centers and endpoints up to one percent of a pixel. If the stored numbers
cannot describe the grid that precisely, use Float64 coordinates or provide
an explicit transform.

For example, opening `west/temperature` looks for its coordinates and grid
mapping in `west` first. The root group can also supply shared variables.
If the axes are reversed, transpose the raster to put rows before columns
before saving it, for example with `data.transpose(..., "latitude", "longitude")`
in xarray.

For a grid without rotation, checking a stored transform reads all chunks
of each readable numeric coordinate axis. Checking only the endpoints can
miss a change in the middle. These reads count toward the HTTP limits. For
remote stores, keeping each axis in one chunk can save many requests without
changing how the raster pixels are chunked.

**Coordinate system.** The array, its `grid_mapping` variable or the root group can
name it as a code, WKT, PROJJSON or PROJ string, in `spatial_ref`, `crs_wkt`, `proj:epsg`,
`_CRS` and other attributes that programs write. Climate and weather data describe it
by the [CF conventions](https://cfconventions.org) instead: rotated poles, geostationary
satellites and all other grid mappings are understood, except `oblique_mercator`. If
nothing names a CRS and the coordinates are longitudes and latitudes, as in global
models, it is WGS 84. The `units` of the coordinates count, such as kilometers, or the
radians in which satellites measure. If they do not fit the CRS, opening the store
fails. See [Coordinate systems](coordinate-systems.md) for what else is understood.

**NoData.** The first of these that applies is used:

1. the `_FillValue`, `missing_value` or `nodata` attribute; if there are several,
   they must agree;
2. a `fill_value` other than zero in the array metadata;
3. a `fill_value` of zero, if GDAL wrote the store, or xarray in Zarr v2. Both
   write `null` when a raster has no NoData value.

Other writers put a zero there by default, so it is not treated as NoData. If zero
means NoData in such a store, set its `_FillValue` attribute.

**Changes.** Opening a local store records the size and times of every file of the
array. A chunk is compared with that record each time its values are used, also
when they come from the decoded cache or a saved index, and a difference stops the
query. Unchanged parts of the array remain usable. An array with more than 65,536
files is not recorded: any chunk with a change time after the opening is refused
instead (on Windows, its modification time). Such a source has a different identity
each time it is opened, so a saved index only works in the session that built it.

For a remote store, only the ETag of its metadata is checked around each query.
Rewriting chunks at the same URLs without changing the metadata goes unnoticed, so
publish a new store instead of updating one in place.

## Files side by side

Many files with parts of one grid are one raster. `locations` names them:

```python
sk.infuse({"locations": ["north.tif", "south.tif"]})
sk.infuse("elevation/*.tif")           # all files that match, sorted by name
sk.infuse(mosaic(paths, crs="EPSG:25832"))  # from skarve import mosaic
```

This works in all queries. [`zonal_stats`](zonal-stats.md#files-side-by-side) also takes many files at
the same time, looks through the missing pixels of the first file, and shares block reads across zones.

- A mosaic can contain up to 65,536 GeoTIFF, Zarr and SKV files in total across all patterns and
  individual paths. No more than 64 are open at the same time.
- The files need the same CRS, the same size of pixels, and corners that are whole pixels apart. A
  thousandth of a pixel is allowed. An error names the file that does not fit.
- Types of numbers, blocks, NoData, scale and offset may differ. The number of bands may not, and neither
  may their units.
- Where files overlap, the first one counts in which the pixel is not missing, separately for each band.
  Places without a file have no data.
- The other fields of the source specification, such as `crs`, `bands` and `http`, hold for all files.
- `"format": "stack"` combines the bands of up to 4,096 files that have the same pixels. All patterns
  and individual paths share this limit.

## Rasters on a server

GeoTIFF, SKV and Zarr rasters can be read from any web server that sends parts of files, such as
nginx, and from [buckets](#files-in-buckets) of Amazon S3, Google Cloud Storage and Azure. Only the
parts that a query needs are downloaded. [`zonal_stats`](zonal-stats.md) takes the address as it is.
Everything else goes into the `http` part of a source specification:

```python
spec = {
    "location": "https://example.com/elevation.tif",
    "http": {"header_env": {"Authorization": "NAME_OF_AN_ENVIRONMENT_VARIABLE"}, "redirects": 5},
}
```

| Option | Default | In `zonal_stats` | Meaning |
|---|---|---|---|
| `headers`, `header_env` | none | none | Headers to send, such as a login or another `User-Agent`. The values in `header_env` are names of environment variables. |
| `retries` | 6 | 6 | How often to try again if [something goes wrong](#if-something-goes-wrong), up to 10 |
| `timeout_seconds` | 30 | 30 | How long to wait for an answer, and then for more of it, up to 30 |
| `redirects` | 0 | 5 | How many redirects to follow, up to 10. Your headers are only sent to the server that you named. |
| `require_strong_etag` | `true` | `false` | Whether to refuse a server that does not mark each version of a file, see [below](#if-the-file-changes) |
| `allow_http` | `false` | `true` if the address begins with `http://` | Whether to allow addresses without encryption |
| `max_concurrency` | 1 | 16 | How many requests to send at the same time, up to 64 |
| `max_requests`, `max_download_bytes` | 4096, 128 MiB | no limit | Limits for each query. The files of a mosaic have them each. |
| `max_range_bytes` | 4 MiB | 8 MiB | Largest part of a file to ask for at once, up to 8 MiB |
| `cache_bytes` | 4 MiB | 16 MiB | Memory for downloaded parts that may be needed again, up to 16 MiB |
| `fused_open` | `false` | `true` | Whether to save the check that a file is still the same between opening it and the first query. It is checked with each download and after the query in any case. |
| `metadata_prefetch_bytes` | 0 | 64 KiB | How much of a GeoTIFF file to get with the first request, up to 512 KiB. Most files have everything there that has to be known about them. |
| `header_cache` (`header_cache_base64`, `header_cache_path`) | none | none | Checksummed, credential-free `SKHD` v1 metadata snapshot exported via `Source.export_header()` / `source.exportHeader()` for zero-RTT cold opens on remote GeoTIFF/COG and `.skv` sources. Presigned query parameters are stripped from the cache key; every payload GET still sends `If-Match` and the first query still verifies the version with a final `HEAD`. |
| `assume_immutable` | `false` | `false` | Strictly opt-in for immutable, version-pinned URLs: skips trailing `HEAD` / `bytes=0-0` probes on ordinary queries while still requiring a strong `ETag` and sending `If-Match` on every uncached payload `GET` (failing closed with HTTP 412 if mutated). Paired with `header_cache`, cold queries take a single network round trip. |

Three things decide how long a query takes: how long the server needs for an answer, how many
requests are sent at the same time, and how fast the connection is. `zonal_stats` knows which tiles
it needs next. It asks for all of them that fit in its memory for downloads, 256 MiB, and computes
while others are on their way. If a server refuses so many requests at the same time, lower
`max_concurrency`. If it is far away and the connection is fast, a higher number helps.

For `carve` on a native GeoTIFF, adjacent tiles can share a request. The reader
fetches groups that fit in the download cache, including the planes needed for
weights. Even a small cache can serve a much larger query this way. Repeating
a query on the same handle can reuse decoded tiles while still checking the
file version. A small `max_requests` can still rule out scattered tiles or
many separate bands.

### Zero-RTT cold opens with header caches (`SKHD` v1)

Serverless workers and short-lived processes often open the same remote GeoTIFF/COG or `.skv`
file on every cold start. Calling `export_header()` once saves a compact, BLAKE3-checksummed,
credential-free `SKHD` v1 snapshot (TIFF IFD/GeoKeys/tile tables, or SKV bootstrap plus directory
pages) that you can keep in memory, KV/Redis, or a `.skhd` file next to the worker:

```python
import skarve

# Once (e.g. at warm-up or deploy time):
with skarve.Skarve() as sk:
    with sk.infuse({"location": "https://example.com/worldpop.tif", "http": {"fused_open": True}}) as src:
        header = src.export_header()          # bytes (or pass a path to write a .skhd file)

# On every cold worker — 0 HTTP requests during open:
rows = skarve.zonal_stats(
    zones,
    {"location": "https://example.com/worldpop.tif", "http": {"header_cache": header}},
    ["sum", "mean"],
)
```

Query parameters and credentials are stripped from the canonical cache key, so rotating presigned
URLs for the same object hit the same cached header without storing secrets. Every uncached
payload `GET` still sends `If-Match` and by default the first query still verifies the remote
object version (`HEAD`, or conditional `GET bytes=0-0` on signed query URLs), failing closed if
the remote file changed. If your remote object URL is version-pinned or content-addressed, you
can additionally opt into `"assume_immutable": True` (requires a strong `ETag`) to omit the
trailing verification probe while keeping `If-Match` enforced on every payload `GET`, reducing a
cold query to a single parallel tile round trip.

### If something goes wrong

A lost connection, a server that does not answer in time, and one that is busy (HTTP 408, 429,
500, 502 to 504, or 520 to 524) do not end a query. Skarve tries again, first after a quarter of a
second and then after longer pauses of up to 8 seconds, or after the time that the server asks
for. A download that was cut off goes on where it stopped. Each try counts as a request. If no
server has answered at all so far, as with a wrong address, there are only two more tries.

Anything else ends the query, and the message says what it was, but never the address, which can
hold a signature. The source cannot be used any more after that.

### Proxies and certificates

`HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY` and `NO_PROXY` name proxies as for other programs. There
is never one for the computer itself.

Skarve trusts the authorities that Mozilla trusts, and those of the operating system. The
variables `SSL_CERT_FILE`, `SSL_CERT_DIR`, `CURL_CA_BUNDLE` and `REQUESTS_CA_BUNDLE` can name
more, such as the one of a company whose proxy looks into connections.

### If the file changes

All parts of a file have to come from the same version of it. Most servers mark each version with
an `ETag`, which is checked with every request. Some only have a weak one, or the time of the last
change. With `require_strong_etag: false` these have to stay the same instead, which may not tell
two changes within a second apart. A server that sends nothing of that kind is refused.

## Files in buckets

Rasters and [files with zones](zonal-stats.md#files-with-zones) can stay in a bucket. This works in
every language, for all queries, and without another package or GDAL:

| Address | Where the file is |
|---|---|
| `s3://bucket/dem.tif` | Amazon S3, or a [service that works like it](#services-that-work-like-s3), such as Cloudflare R2 |
| `gs://bucket/dem.tif` | Google Cloud Storage |
| `az://container/dem.tif` | Azure Blob Storage, in the account that `AZURE_STORAGE_ACCOUNT` names |
| `az://container@account.blob.core.windows.net/dem.tif` | Azure Blob Storage, in any account |

Skarve also knows `s3a://`, `gcs://`, `azure://`, `abfs://`, `abfss://`, `wasb://` and `wasbs://`, which
other programs use. A pattern such as `s3://bucket/tiles/*.tif` stands for
[files side by side](#files-side-by-side). The bucket has to allow its visitors to see the names of
its files then.

**Public buckets** need no settings. Skarve also finds out by itself in which region a bucket is.

**Private buckets** need keys. Skarve looks for them where the programs of each cloud and GDAL do, and
takes the first ones that it finds:

| | Keys that somebody has set | Keys of a computer in the cloud |
|---|---|---|
| Amazon | `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`; a token and `AWS_ROLE_ARN`, as in Kubernetes; the profile in `AWS_PROFILE`, or the default one, also with a role, `aws sso login` or a program that gives keys | The role of a container (ECS, EKS) or of a machine (EC2) |
| Google | `GS_ACCESS_KEY_ID` and `GS_SECRET_ACCESS_KEY`; `GOOGLE_OAUTH_ACCESS_TOKEN`; the file in `GOOGLE_APPLICATION_CREDENTIALS`; `gcloud auth application-default login` | The service account of the machine |
| Azure | `AZURE_STORAGE_KEY` or `AZURE_STORAGE_SAS_TOKEN` with `AZURE_STORAGE_ACCOUNT`; `AZURE_STORAGE_CONNECTION_STRING`; `AZURE_STORAGE_ACCESS_TOKEN`; `AZURE_TENANT_ID` and `AZURE_CLIENT_ID` with a secret or a token | The managed identity of the machine, or `az login` |

Keys that end after some time are replaced before they do. If a server refuses a request, the message
says why, and which keys it was asked with, but never shows them.

- `AWS_NO_SIGN_REQUEST=YES`, `GS_NO_SIGN_REQUEST=YES` and `AZURE_NO_SIGN_REQUEST=YES` ask without keys,
  even if there are some.
- `AWS_REQUEST_PAYER=requester` and `GS_USER_PROJECT` are for buckets whose visitors pay.
- In a name, each character stands for itself, also `%`, `#` and spaces. Only `*` and `?` are parts of
  a pattern.
- The [options for servers](#rasters-on-a-server) work for buckets, too. `headers` can hold an own
  `Authorization`, which is sent instead of a signature.

### Services that work like S3

`AWS_ENDPOINT_URL` or `AWS_ENDPOINT_URL_S3` names the server, or `endpoint_url` in the profile:

```sh
export AWS_ENDPOINT_URL=https://ACCOUNT.r2.cloudflarestorage.com AWS_REGION=auto
skarve zonal-stats s3://zones/counties.gpkg s3://rasters/dem.tif
```

The name of the bucket is a part of the path then, as in `https://host/bucket/dem.tif`. Some services want
it in front of the host. `AWS_VIRTUAL_HOSTING=TRUE` does that, and so does `addressing_style = virtual`
in the `s3` part of the profile. `AWS_S3_ENDPOINT` and `AWS_HTTPS`, which are variables of GDAL, work as
in GDAL.

## Cancellation, caches and remote access

Cancellation during a remote GDAL read can leave that reader in a failed state.
Await cancellation until the call drains, close the reader, then use `infuse`
with the original verified source specification to continue in the same session.
The new reader establishes source identity again; it does not bypass a changed
source or clear an error on the old reader. No partial result is returned as a
successful query. This recovery boundary applies to either calculation backend;
it does not mean every cancelled query invalidates its reader.

Python can configure the existing decoded cache with
`sk.call({'op':'configure_file_cache', 'bytes':1024*1024})`; Node uses
`await sk.configureFileCache(1024*1024)`. Retain sources across different polygons
and size cache budgets explicitly. Warm hits, misses, eviction, metadata checks
and original read counts belong in the returned diagnostics. HTTP encoded
bytes, decoded values, index metadata and output pages are separate stores.

The option `small_read_page_bytes` (4–64 KiB) can save requests for GeoTIFF files that
GDAL reads. When `metadata_prefetch_bytes` fits the configured range, download
and cache budgets with `fused_open`, or on a manifest-pinned (`identity.etag`) or
signed query URL, registration and header prefetch fuse into a single initial bounded
`GET` request. Cache hits can avoid GET bodies while still issuing metadata HEAD or
conditional probes at query boundaries. Adjacent or overlapping remote tile
ranges (including GDAL COG leader/trailer framing) coalesce within existing
range and cache budgets without adding gap bytes, and execute in bounded
parallel waves when `max_concurrency > 1`. There is no automatic unbounded
full download fallback. See [WORKFLOWS.md](WORKFLOWS.md#remote-source-and-bounded-reuse)
for a specification and the local generated range-server example.

An application accepting user-controlled URLs must enforce its host/address
allowlist and outbound credential boundary. Numeric backend policy does not
grant source access. Keep signed URLs and secrets out of logs and examples.
Do not confuse a tracked byte/window budget with a whole-process RSS limit.

For native SKV queries using embedded summaries, remote sources can prepare
exactly adjacent payload ranges for two required boundary leaves before reducing
them. `http.boundary_read_ahead` defaults to `true`; set it to `false` to retain
the eager read path for comparison. This capability requires summaries and an
encoded response cache of at least 4096 bytes. It does not alter the shared batch
scan, local reads, summary-disabled queries or the optional backend.

Preparation reuses the configured response cache and existing decoder. It skips
resident decoded leaves and already cached encoded demand, and admits a pair
only when all required whole responses and bounded scratch fit the existing
limits. Physical reads can occur earlier; cells and summary contributions are
consumed in their original order. Only exact adjacency is merged: no gap bytes
or fully covered interior payloads are added. A skipped pair uses ordinary reads.
Checksums, immutable-source validation, conditional requests and cancellation
remain mandatory. A failed read still invalidates the affected source handle.

Source diagnostics distinguish effective `boundary_read_ahead_enabled` capability
from actual `boundary_prefetch_admissions`. Prefetch metrics report planning,
fetches, encoded bytes and reserved scratch; planned request savings are not a
measurement of complete-query savings. Inspect actual HTTP requests/bytes and
complete consumed latency. The unchanged scratch reservation is a conservative
bound, not an allocation or process-RSS measurement.
