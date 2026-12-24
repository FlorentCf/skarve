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

**Position.** The transform comes from the `GeoTransform` or `proj:transform`
attribute (of the array, its `grid_mapping` variable or the root group), and
otherwise from evenly spaced `x`/`y` coordinates. If a store has both, they must
describe the same cells, or opening it fails. This happens when xarray slices,
flips or coarsens a dataset: the coordinates follow, but `GeoTransform` still
describes the original raster and would misplace every polygon. Write the
transform again before saving (`ds.rio.write_transform()` in rioxarray), or
remove the attribute to use the coordinates. Coordinates may name the centers of
the cells or their first corners.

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

Bounded remote access uses a source spec with `http.max_requests`,
`max_range_bytes`, `max_download_bytes`, `cache_bytes`, optional
`metadata_prefetch_bytes` (up to 512 KiB for remote GeoTIFF/COG), optional
`small_read_page_bytes` (4–64 KiB), and optional `max_concurrency` (1–8,
default 1). The server must support ranges and the required stable-validator
contract. When `metadata_prefetch_bytes` fits the configured range, download
and cache budgets on a manifest-pinned (`identity.etag`) or signed query URL,
registration and header prefetch fuse into a single initial bounded `GET`
request. Cache hits can avoid GET bodies while still issuing metadata HEAD or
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
