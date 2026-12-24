# Support and execution limits

Skarve builds and runs on Linux, macOS, and Windows, with GDAL 3.8+ or without
GDAL. Release artifact manifests record the actual linked runtime and hashes.
Python uses ctypes; Node uses Koffi. Linux builds optionally accelerate deflate
via `libdeflate` and fall back cleanly to pure-Rust SIMD `zlib-rs` (`flate2`)
elsewhere.

| Area | Supported contract | Explicit boundary |
|---|---|---|
| Geometry | Straight-edge Polygon/MultiPolygon (GeoJSON or WKB/EWKB) with any number of parts and holes. See [Polygons](polygons.md) | North-up affine with positive X and negative Y resolution; strict matching CRS by default, with explicit opt-in polygon CRS reprojection (`reproject=true`); no geometry repair, grid rotation or resampling unless asked for |
| Longitudes and latitudes | The whole globe. Rasters and zones may use longitudes from −180 to 180 or from 0 to 360, see [Zones in degrees](polygons.md#zones-in-degrees) | An edge of more than 180° is refused. The spherical policy takes latitudes −85…85 only |
| Coordinates | Finite, bounded native-cell coordinates | Absolute native-cell coordinate limit 10⁹ |
| Source values | Integers of 1–64 bits and floats of 16–64 bits; masks, raw NoData, scale/offset | 64-bit integers must be exact in a 64-bit float; complex values rejected; valid normalized values must be finite |
| Readers | Source-format-independent `WindowSource`; [TIFF files](sources-and-caching.md#tiff-files), Zarr, SKV and arrays without GDAL; bounded HTTP range access | NetCDF and some TIFF compressions need a build with GDAL; not every GDAL driver/codec is qualified |
| Preparation | Optional original-source summaries and explicit normalized value representation | No universal conversion; original source supplies boundary values; insufficient summaries fall back to raw data |
| Batch | Shared tile-driven many-polygon/many-slice execution, lazy compatible readers, bounded result pages | Aligned grids and explicit budgets; one internal worker; no unbounded dense geometry matrix |
| Optional exactextract | Pinned C++ fractional backend over Skarve-normalized source windows | Exactly equal source grids/CRS; five common statistics; finite complete-job typed staging before pages; no resume/derived expressions/native index |
| Cache | Explicit byte-bounded encoded/decoded caches, eviction and source checks | A warm decoded cache can still issue metadata validation; compressed bytes are not resident decoded pixels |
| Lifetime | Retained readers/index handles, explicit close, cooperative cancellation | One active call per engine; no hidden unbounded request queue; cancellation observes bounded operation boundaries |
| Identity | Local stat/sidecar snapshots, declared content identity, remote stable-object/ETag contracts | Stat is not a cryptographic guarantee; provider validators and caller-supplied identities retain their trust boundaries |
| Presentation | Full results or explicitly versioned numeric batch pages | Native six-statistic and delegated five-statistic descriptors differ; preserve provenance; timing subspans can overlap |
| Typed values | Up to 64 bands, 4,096 windows, 128 MiB combined payload/control per call | 268,435,456 contributions; bindings reserve at most 512 MiB aggregate snapshots per process; caller/native/cache memory is additional |

The session's 2 GiB limit accounts for tracked native allocations and reservations.
Decoded caches are explicitly configured, at most 128 MiB per session. Host-language
objects, codec/GDAL caches, allocator overhead and other processes also consume
memory. Deploy with a separate process/container ceiling and timeout appropriate
to your workload. A request-level bound is not a complete RSS guarantee.

Direct original-source execution is the ordinary path when no index is supplied.
Fixed-window batch execution is the conservative default. `window_policy:
source_layout`, compact/shared geometry layouts, cumulative fields, hierarchy and
joint range planning remain explicit expert options with workload-dependent
costs. Building summaries for one small query, decoding sparse encoded windows,
or overflowing a cache can be slower than competent existing implementations.
The release retains measured losses rather than claiming an optimal dispatcher.

The optional embedded exactextract backend serializes calls across Skarve
sessions because the pinned upstream feature implementation shares a GEOS
context. Cancellation checks cover admission, reads and progress boundaries;
an active geometry/reduction phase may finish before the call drains. It offers
no hard termination deadline or process-isolation guarantee. See
[Backends](backends.md) for the declared calculation and execution envelope.

Callers must enforce application URL allowlists, authentication and filesystem
permissions. Remote examples use local generated data and placeholder-only
authorization. Never pass an arbitrary unauthenticated web request's URL or
native-library path directly to an engine with privileged access.
