# Changelog

## 0.6.0

### 1. Reusable compiled polygon stencils (`prepare_zones` / `ZonalPlan` / `SKZP` v2)
- **Grid-bound coverage stencils (`src/zonal/plan.rs`)**: Compiles any polygon set once into a reusable `ZonalPlan` bound to a reference pixel grid, amortizing geometry parsing, validation, and exact fractional coverage across repeated rasters, time steps, or layers (`prepare_zones`, `ZonalPlan.zonal_stats`, `ZonalPlan.save`, `load_zones_plan` in Rust, Python, and Node.js).
- **Checksummed `SKZP` v2 persistence & exact 64-bit feature identity**: Persists included columns and feature IDs (including wide 64-bit signed/unsigned integers via `BigInt` in Node.js and exact integers in Python/Rust) with BLAKE3 verification, strict grid-compatibility guards, and explicit `max_bytes` resource budgets.

### 2. Zero-RTT remote cold opens (`SKHD` v1 header cache) & opt-in 1-RTT immutable transport
- **Checksummed, credential-free remote metadata header cache (`src/header_cache.rs`)**: `Source.export_header()` / `source.exportHeader()` exports a compact BLAKE3-verified zlib-compressed `SKHD` v1 snapshot (TIFF IFD/GeoKeys/tile tables or SKV bootstrap + directory pages) with credentials, queries, and fragments stripped from the canonical cache key so rotating presigned URLs hit the same cached header. Passing `http.header_cache` (`header_cache_base64` / `header_cache_path`) opens remote GeoTIFF/COG and `.skv` files in **0 HTTP round trips** while keeping strong `ETag` + `If-Match` on every payload `GET` and post-query verification by default.
- **Strictly opt-in `http.assume_immutable` (default `false`)**: For immutable, version-pinned remote URLs, allows skipping trailing `HEAD` / `bytes=0-0` probes on ordinary queries while still requiring a strong `ETag` and sending `If-Match` on every uncached payload `GET` (failing closed on HTTP 412 if mutated). Paired with `header_cache`, cold remote queries execute in a single parallel tile round trip.

### 3. Faster native TIFF/GeoPackage/SKV execution & evidence-driven SKV defaults
- **Smarter automatic SKV `chunk_edge` default (`src/skv.rs`)**: `chunk_edge` now defaults to `"auto"`, selecting `128` for multi-band (≥ 2 bands) multi-byte (≥ 2 bytes/sample) rasters larger than 512×512 pixels and `256` for 1-byte, single-band, or smaller rasters — preserving 100% SKV v0 compatibility and all explicit `64`/`128`/`256` overrides.
- **Multi-zone scheduling, strided SIMD, 106-bit scanline & lock-free local SKV reads (`src/zonal/measure.rs`, `src/zonal/pixels.rs`, `src/typed_reduce.rs`, `src/coverage.rs`, `src/skv.rs`, `src/skv_deflate.rs`)**: Eliminated redundant per-band-group polygon re-scans on local multi-zone queries, avoided unnecessary block splitting of complex compact border-straddling zones while preserving full-row cache hits on shared tiles, added dedicated strided `u8` and AVX2/portable `f32` span reducers for pixel-interleaved rasters, accelerated exact 106-bit double-double scanline coverage (`DWDivDW2`, FMA edge construction, row-to-row active-edge caching, closed-form boundary piece integration, and zero-allocation row sorting while preserving bit-exact quadrant symmetry and 4-ULP contracts), cached bounded thread-local SKV `libdeflate` decompressors without redundant buffer zero-fills, recycled warm SKV band/directory-page buffers and bounded per-thread zonal worker scratch (`PerProcess` / thread-local) to eliminate glibc arena-trim minor page-fault churn across repeated queries, removed 64-bit integer divisions from power-of-two tile scatter, and moved local SKV `pread` + metadata stamp checks off the global mutex / SHA-256 hot path while preserving fail-closed local mutation detection on every tile visit.
- **Native TIFF & vector fast paths**: Fast pure-Rust table-based TIFF LZW decoder with early-stop partial-strip decoding, single-flight concurrent chunk decode deduplication (`src/shared_chunks.rs`), zero-overlap HTTP range coalescing, and streamlined GeoPackage/polygon validation fast paths (`src/shape_check.rs`, `src/features/geopackage.rs`).

### 4. Exact coverage & numerical hardening
- **Monotone sub-ULP boundary coverage & exact tie symmetry (`src/coverage.rs`, `src/precise.rs`)**: Fixed non-monotone coverage drops on tiny boundary overlaps at large projected coordinates, distant horizontal steps, raster-padding/NoData extensions, and 1-ULP quadrant asymmetry breaking exact rank/median/majority ties.

### 5. Optional native GeoParquet 2.0 / 1.x engine & standalone vector queries (`--features geoparquet`)
- **Direct GeoParquet 2.0 & 1.x zonal statistics (`src/geoparquet.rs`, `src/geoparquet_io.rs`)**: Reads local or remote HTTP(S) GeoParquet 2.0 (native Parquet `GEOMETRY` + `GeospatialStatistics`, with or without `geo` metadata) and 1.x (`covering.bbox`) directly into Skarve's zero-JSON WKB exact coverage path (`compile_for_batch_wkb`), with strong `ETag`/`If-Match` coalesced HTTP range reads, session footer caching, row-group + Parquet Page Index bbox pruning, budget-aware `Auto` planning (`SharedScan` vs bounded `Streaming` with `TileCache` reuse and recursive budget-split fallback), direct Apache Arrow C Data Interface export (`geoarrow.wkb` metadata preserved), and spec-conformant GeoParquet 2.0 writing (`geoparquet-validator` verified).
- **Standalone raster-independent spatial vector engine (`src/vector_query.rs`)**: `query_geoparquet` (`skarve query-geoparquet` CLI, Rust, C ABI `re_query_geoparquet`, Python `skarve.query_geoparquet`, Node `queryGeoParquet`) extracts Points, Lines, and Polygons with bbox and exact planar `geo::Intersects` polygon filtering, attribute projection, explicit opt-in CRS reprojection across Skarve's pure-Rust CRS engine, and Arrow or GeoParquet 2.0 output.
- **Included in zero-GDAL prebuilt wheels & standalone CLI (`scripts/package_wheel.py`)**: Prebuilt zero-GDAL wheels, npm packages, and standalone CLI archives now include both `fast-codecs` and `geoparquet` by default (`--no-geoparquet` opt-out), with 100% permissive licenses and zero GDAL/PROJ/GEOS/GPL/LGPL linkage; source builds opt in via `--features geoparquet` / `SKARVE_GEOPARQUET=1`.

### 6. DuckDB 1.5+ / 2.0+ native `GEOMETRY` & GeoArrow interoperability
- **Zero-copy Arrow `BinaryView` (`"vz"`) & `Utf8View` (`"vu"`) C ABI support (`src/arrow_abi.rs`, `src/zonal/input.rs`)**: `re_zonal_stats`, `re_prepare_zones`, and `re_cleave_arrow_wkb` natively borrow Arrow `binary`, `large_binary`, and `binary_view` WKB arrays and discover `ARROW:extension:name = geoarrow.wkb` / `ogc.wkb` columns without copying.
- **Hardened Arrow/GeoArrow metadata & direct DuckDB round-trips (`bindings/python/skarve/zones.py`, `outputs.py`, `engine.py`, `docs/duckdb-interop.md`, `examples/duckdb_workflow.py`)**: Direct `DuckDBPyRelation` / `RecordBatch` / `RecordBatchReader` / `Table` ingestion (with or without `LOAD spatial`), preserved `geoarrow.wkb` + CRS field metadata on `output="arrow"` back into DuckDB, support for registered PyArrow `ExtensionType`s, priority for GeoArrow columns over unrelated `BLOB` columns, single-pass multi-chunk concatenation, and fail-closed rejection of conflicting table/field CRS definitions or non-planar (`spherical`) edge semantics.

## 0.5.0

**Distributed Scale, Universal Formats, Unbounded Order Statistics, Arrow Zero-Copy & Zero-Compiler Prebuilt Wheels Release** — closes every architectural and ecosystem gap across distributed Map-Reduce, rotated/Zarr/in-memory rasters, remote COG coalescing, multi-core SIMD SKV compilation, unbounded exact medians/quantiles with SKV order-statistic pruning, 1M-zone Apache Arrow columnar batching, and zero-C-dependency pure-Rust prebuilt packages.

### 1. Distributed & multi-file cluster scale (`src/mosaic_source.rs`, `src/partial.rs`)
- **Seamless virtual native-grid mosaics (`format: "mosaic"`, `locations: [...]`)**: Queries collections of phase-aligned GeoTIFF/COG, SKV, or Zarr shards as a single virtual `WindowSource` (`1..=4,096` shards) with 2D tile-bin indexing, deterministic first-shard-wins overlap priority, zero-I/O sparse NoData gap synthesis, and parallel multi-shard `reduce_native_tiles` (`0.00e+00` parity vs merged single-file raster).
- **Distributed partial Map-Reduce (`carve_partial` + `merge_partials`)**: Workers compute checksummed partial accumulators (`skarve_partial_carve_v2`) over independent files or sub-windows (`shard_window`), packing compacted quantile samples into bounded DEFLATE+base64 binary buffers and exact rational central moments (`ExactMoments`), then merge in canonical spatial order, so the result does not depend on arrival order.

### 2. Universal grid & format support (`src/coverage.rs`, `src/hierarchy.rs`, `src/precise.rs`, `src/zarr_native.rs`, `src/memory_source.rs`)
- **Opt-in analytical 2D affine pullback for rotated, sheared & south-up rasters (`allow_rotated: true`)**: Pulls world polygons into fractional pixel space via exact $2\times 2$ inverse affine transforms $A^{-1}(P)$ (with exact `BigRational` $2\times 2$ inversion in `src/precise.rs` for thin/subpixel polygons) — zero resampling, while preserving strict fail-closed rejection by default (`allow_rotated: false`).
- **Pure-Rust native Zarr v2 & v3 reader (`src/zarr_native.rs`)**: Local filesystem and remote HTTP/HTTPS/S3/R2 Zarr v2 (`.zarray`/`.zattrs`/consolidated `.zmetadata`) and Zarr v3 (`zarr.json` + `sharding_indexed` inner chunk byte-range coalescing), pure-Rust Blosc v1 (`lz4`, `zlib`, `zstd`, `blosclz` + byte/bit-unshuffle), `crc32c`, CF-1.8 / GeoZarr / `rioxarray` CRS & affine discovery, and direct `typed_reduce` execution.
- **Zero-copy & owned in-memory rasters (`src/memory_source.rs`, `include/skarve_v05.h`)**: Query NumPy arrays (`infuse_array`, `copy=False` pinned zero-copy with BLAKE3 immutability guard), `xarray.DataArray` (`infuse_xarray`), Node `TypedArray`/`Buffer` (`infuseBuffer`), Rust slices (`infuse_memory`), and C buffers (`re_register_memory_source`) without temporary files.

### 3. Remote HTTP/S3/R2 latency & multi-core SIMD SKV compilation (`src/geotiff_native.rs`, `src/skv.rs`, `src/skv_group.rs`)
- **Opt-in bounded COG/Zarr tile gap-bridging (`http.coalesce_gap_bytes`, `0..=256 KiB`) & coalesced IFD tag array prefetch**: Bridges small unselected tile gaps into fewer HTTP `Range` GETs on remote COGs/Zarrs while strictly forbidding non-zero `coalesce_gap_bytes` on SKV sources and preserving mandatory post-query `HEAD` strong-`ETag` verification under `fused_open`.
- **Multi-core SIMD macro-window SKV `compile` & `verify_skv`**: Parallelizes leaf encoding/verification across `parallel::pool()` for both `"band"` and `"row_group_v1"` layouts with macro-window tile batching, thread-local `flate2::Compress`/`Decompress` reuse, vectorized forward `byte_delta` + `summarize_leaf_bytes`, in-memory `RecordStore`, and `1 MiB` buffered output writes.

### 4. Unbounded exact order statistics, SKV quantile pruning & 1M-zone Arrow ABI (`src/stored_summary.rs`, `src/streaming.rs`, `src/reducers.rs`, `src/arrow_abi.rs`, `src/batch.rs`)
- **Spatial Interval Order-Statistic Summary Pruning (`measure_order_stats`)**: Uses SKV hierarchical quadtree `(valid_count, min, max)` bounds as an interval order-statistic tree to prune non-straddling and constant interior tiles in $O(1)$ on unweighted `median` and `quantiles`.
- **Unbounded-pixel exact `median` & `quantiles` (`quantile_max_samples: None`)**: Combines 4-way 256-bin histograms for `u8`/`i8`, duplicate integer-mass compaction, and a selection that narrows an interval around each quantile with 16-bit histograms until the remaining values fit in memory, whatever the size of the zone (explicit `quantile_max_samples: Some(limit)` continues to fail closed).
- **Zero-dependency Apache Arrow C Data Interface (`src/arrow_abi.rs`) & `1,000,000`-zone batch scale**: Exports `cleave` results directly as Arrow `RecordBatch` structs (`re_cleave_arrow`, Python `cleave_arrow` / `cleave_dataframe` / `cleave_columns`, Node `cleaveColumns`), imports GeoArrow WKB (`re_cleave_arrow_wkb`) without JSON serialization, and raises the batch zone limit from `4,096` to `1,000,000`.

### 5. Zero-C-dependency pure-Rust mode & prebuilt wheel packaging (`Cargo.toml`, `scripts/package_wheel.py`)
- **Optional `gdal` Cargo feature (on by default)**: `--no-default-features` builds a 100% pure-Rust, zero-C-dependency, zero-GPL/LGPL binary supporting GeoTIFF/BigTIFF/COG (including TIFF overviews & GeoKeys), SKV, Zarr v2/v3, Mosaic, Memory rasters, and polygon reprojection between [all coordinate systems](#18-coordinate-systems-without-gdal-or-proj).
- **Cross-platform prebuilt wheel, Node prebuilt & standalone CLI builder (`scripts/package_wheel.py`, `.github/workflows/build-wheels.yml`)**: Builds and dynamically audits zero-GDAL wheels (`py3-none-*`), Node prebuilts, and standalone CLI archives across Linux glibc (`x86_64`, `arm64`), Alpine musl (`x86_64`, `arm64`), macOS (`arm64`, `x86_64`), and Windows (`x86_64`), alongside `SKARVE_PURE_RUST=1` zero-GDAL source builds in `setup.py` and `install.mjs`.
- **Verified SOTA benchmark results (`benchmarks/sota/results/`, Run #51380520138, before the fixes in section 6)**: 0 Class 1 median losses across all 40 workloads (`0.00e+00` numerical oracle error, up to **93.78×** 1-core SKV / **43.24×** 1-core plain COG / **214.1×** 4-core SKV / **129.2×** 4-core plain COG on 10 m WorldCover, **8.47×** 1-core / **25.0×** 4-core on 1,000 H3 hex batches, and **2.05×** faster 1.30B-pixel WorldCover SKV compilation `26.15 s` → `12.77 s` cutting break-even $N^*$ from `181` → `75` queries); archived `v0.4.0` (`51301916462`) verbatim under `benchmarks/sota/results/v0.4.0_51301916462/`.

### 6. Fixes from the review of 0.5.0 ([issue 10](https://github.com/FlorentCf/skarve/issues/10))

These returned wrong results without an error:

- **Medians and quantiles** were wrong on some zones above two million pixels and on some SKV snapshots. Both now use the same new code (`src/quantile_select.rs`), which is also faster: on one thread, the median of 4,096 × 4,096 pixels of noise in an SKV snapshot takes 0.9 s instead of 7.3 s.
- **NoData** in Float32 GeoTIFF files and NumPy arrays was counted as data if Float32 can only approximate the declared value, as with `-9999.9` or `-3.4028235e+38`.
- **Zarr** stores were read without the NoData value that xarray and GDAL keep in `fill_value`. Stores that xarray had sliced, flipped or coarsened were measured in the wrong place. Rewritten chunks could go unnoticed. See [Zarr stores](docs/sources-and-caching.md#zarr-stores).
- **`merge_partials`** accepted parts of different zones or rasters. It also didn't say when a part was missing, which the new field `complete` does. To merge parts measured on copies of one raster, give them the same `dataset_id`. See [One zone, several workers](docs/batch.md#one-zone-several-workers).
- **`cleave_columns`, `cleave_arrow` and `cleave_dataframe`** left out statistics that have no column, returned a sum of 0.0 if only a median was requested, and gave partly covered zones the status `ok`. Zones in a GeoDataFrame were used without a look at their CRS.

Other fixes:

- `infuse_array(copy=False)` could read freed memory if the program dropped the source, or closed it during a query.
- Zarr v3 stores that xarray wrote with a NoData value for floats could not be opened.
- The unit of a GeoTIFF band was lost if the band had no scale or offset, also in SKV snapshots of the file.
- When a parallel worker fails, the error now names the cause.
- Forked processes, such as those of Python's `multiprocessing` on Linux, waited forever if the first process had used several threads before. They work now, and may also use rasters that the first process had opened, in files or over HTTP.
- Windows wheels can be built again.

What to do after updating:

- **SKV snapshots** with such a Float32 NoData value were compiled with wrong summaries. They are refused, so compile them again. To get a missing band unit back, compile the snapshot again too.
- **Saved indexes** of Zarr stores, and of GeoTIFF files with such a NoData value or a band unit, are refused. Build them again.
- **Partial results** in the earlier format are refused. Measure them again.

### 7. Real-world polygons

Zones had to have at most 10,000 corners, 128 parts and 128 holes, cover at most 500 million pixels, and pass a validity check that refused harmless flaws. Coastlines, archipelagos and countries at 10 m failed. These limits are gone:

- **Any outline**: 5,000 islands take 0.04 s and 200,000 corners 0.1 s. Z and M values are ignored, and polygons are taken out of a `GeometryCollection`.
- **Any size**: 710 million pixels of a 10 m raster take 0.1 s on 4 cores. The memory depends on the length of the outline, no longer on the area.
- **Harmless flaws are accepted**: parts that share an edge, outlines that touch themselves, spikes, and overlaps as small as rounding errors. If the area really is unclear, the error says why and where: `two parts overlap near (500750, 5999250)`. See [Polygons](docs/polygons.md).
- **Aligned zones stay aligned**: a zone made of whole pixels no longer touches a billionth of its neighbors because of rounding, which could change its minimum, maximum and count.
- **Latitudes up to ±90°** are accepted on EPSG:4326 rasters.

The same new code (`src/shape.rs`, `src/shape_check.rs`, `src/coverage.rs`, `src/precise.rs`) serves all queries. Tests compare it with exact arithmetic on random zones.

### 8. Statistics of many zones in one call

`zonal_stats(zones, raster, stats)` in Python takes a GeoDataFrame, vector file, Arrow table or list of geometries, and a file, URL, rasterio dataset, xarray DataArray or NumPy array. It returns a table with one row for each zone. See [Statistics of many zones](docs/zonal-stats.md).

A new engine works behind it (`src/zonal.rs`):

- **Any number of zones**: a million small zones on a raster of 10,000 × 10,000 pixels take 2.3 s on 4 cores, starting from a GeoDataFrame. See [How fast Skarve is](docs/performance.md). `cleave` stopped with an error above about 20,000 zones.
- **Bounded memory**: the engine reads one group of blocks after the other, whatever the size of the raster. Large zones are divided between the cores.
- **The same digits every time**: neither the number of threads nor the other zones change a result.
- **Fast medians**: those of 500 zones with about 130,000 pixels each take 0.42 s on 4 cores, and 25 s with exactextract. Skarve does not sort the pixels, but looks closer at the few that can be a percentile. It also keeps them in a third of the memory, and `carve` and `cleave` read very large zones two times instead of three for this.
- **More statistics**: `coverage`, `range`, `cv`, `majority`, `minority`, `variety`, `frac` and any percentile, with the names that rasterstats and exactextract use. In all queries, a fraction such as `0.1` now counts as exactly a tenth and not as the nearest binary number, which could give the next higher value.
- **Many bands**: up to 65,535 instead of 64, in files with any order of the bands.
- **Any layout**: TIFF files with compressed strips or blocks up to 1 GiB instead of 64 MB.
- **More missing values**: `nodata` names values that the file does not.

Coordinate systems, for all queries:

- GeoTIFF files with a CRS without an EPSG code, such as the sinusoidal one of MODIS, use the fast reader. A file without a CRS can be opened with `crs` in the source specification.
- Rasters in NAD83, ETRS89 and other geographic systems besides EPSG:4326 are accepted.
- Two definitions of one CRS count as equal, also if one is a code and the other a text.

Limits for reading over HTTP can be raised up to what a whole raster needs. The defaults are unchanged.

### 9. TIFF files of any kind without GDAL

The built-in reader now also handles what it had left to GDAL, so that builds without GDAL, such as the prebuilt packages, read almost any TIFF file, and all builds read these files faster. See [TIFF files](docs/sources-and-caching.md#tiff-files).

- **Numbers**: scale and offset, 64-bit integers, 16-bit floats and integers of 1 to 15 bits.
- **Missing pixels**: masks inside the file or in a file `.msk`, alpha bands, and a NoData value for each band.
- **Files next to the raster**: `.aux.xml` files of GDAL and QGIS, and world files.
- **Overviews**, also in builds with GDAL. If a raster has a mask but the chosen overview has none, opening it fails, because all of its pixels would count.
- **Coordinate systems without an EPSG code**, such as the sinusoidal grid of MODIS or the Albers projection of US land cover.

A test writes random files with GDAL and compares both readers: numbers, masks, metadata and results. The pixels that a mask needs are fetched together with the data over HTTP.

Fixed on the way: a raster in a projection that GeoTIFF has no keys for, such as Mollweide, could be taken for one in longitude and latitude, in builds with GDAL as well. And without GDAL, a coordinate system in WKT counted as WGS 84, a UTM zone or Web Mercator by its name alone, even if its numbers said something else.

### 10. Rasters that Python reads

`zonal_stats` works with whatever other Python packages can open. It asks them for the blocks that touch a zone, one after the other, and never needs the whole raster in memory.

- **Files in other formats**, such as JPEG 2000, NetCDF, GRIB, VRT or TIFF with LERC compression, by their path, if rasterio is installed. Several threads read different blocks at the same time.
- **xarray and dask**: a DataArray whose values are still in a file, or are computed when they are needed, does not have to be loaded before. Skarve reads GeoTIFF files that rioxarray opened itself: 10,000 small zones on 100 million pixels take 0.25 s instead of 1.6 s.
- **NumPy arrays** are used where they are, instead of being copied and hashed: 0.08 s instead of 0.46 s for the same zones.
- **Errors** while reading are raised as rasterio, xarray or dask raised them, and Ctrl-C stops the query.
- **C interface**: `re_register_reader` takes a function that reads a block, for programs with rasters of their own.

### 11. Anywhere on the globe

- **Longitudes from 0 to 360**, as in most climate data, work with zones from -180 to 180, and the other way round. Such zones silently had no data before.
- **Zones that cross the edge of a global raster**, such as the United Kingdom at 0° or Fiji at 180°, get their pixels from both ends. This holds for all queries and all coordinate systems in degrees.
- **`reproject` is right everywhere**, and not only for zones close to the raster:
  - **Edges keep their course.** Only the corners were moved before, so that a box of 5° at 60° N was up to 2.6 km off on a map in UTM. Now no point of an outline is off by more than about 1/10,000 of a pixel. Results of zones with long edges change.
  - **Zones much larger than the raster work.** Russia on a map of Moscow, or any country on a map in UTM, was refused, lost or had a wrong shape if one of its corners could not be moved.
  - **Zones may contain a pole or cross the edge of a map**, such as Antarctica in a polar projection, or Fiji in Web Mercator. Some had no data before, and Greenland had 75,373 pixels too many on one map.
  - **Grids of climate models with their own north pole** (`rotated_pole`, as in CORDEX) work with zones in any CRS.
- **`re_set_projection`** in the C interface lets a program move points between coordinate systems that the engine does not know itself. Python uses it to ask `pyproj`.
- **Projections made of several parts**, such as Goode's Homolosine of SoilGrids or a rotated pole, could crash the program. PROJ, which GDAL uses, writes into the memory of threads that have ended. Skarve now makes all transformations in one thread that does not end.
- **`carve_partial` measures the same zone in every shard** if it is reprojected, and says so if workers got it with different corners or in different coordinate systems.
- **xarray rasters named `rlon` and `rlat`**, or described by the CF conventions, are understood without help. An error says so if the variable with the CRS is missing.
- **`raster_crs` in `zonal_stats`** names the CRS of a raster that does not say it itself, such as a NumPy array.

### 12. Areas on the ground

`zonal_stats` knows how large each pixel is on the ground, for rasters in degrees and on any map. A plain mean counts a pixel at 60° N as much as one at the equator, although it covers half as much in degrees, and a quarter in Web Mercator.

- **`weights="area"`** weighs each pixel by its area, for `weighted_mean` and all other weighted statistics.
- **`area`** gives square meters with data, and **`class_area`** those of each class, such as each kind of land cover. `class_count` does the same in pixels.
- **On the ellipsoid of the raster's CRS**, and not on a sphere: areas of pixels differ from geodesic ones by PROJ by less than 1 part in 5,000,000. On equal-area maps all pixels have exactly the same area.
- **Classes by weight**: `weighted_majority`, `weighted_minority` and `weighted_frac`, for weights of any kind.

See [Areas on the ground](docs/zonal-stats.md#areas-on-the-ground).

### 13. Faster decompression
- **DEFLATE and ZSTD decompress 2 to 5 times as fast** on every system, in TIFF files, Zarr stores and SKV snapshots. libdeflate and zstd are now part of each build, where Linux builds used to look for libdeflate on the system and all others had only decoders in Rust. The Cargo feature `fast-codecs` turns this off. Means of 10,000 zones of 13 pixels on a DEFLATE raster of 100 million pixels take 0.22 s on 4 cores with the wheel, and took 0.41 s.
- **Blosc chunks**, the default of Zarr, decompress 1.5 to 1.8 times as fast with LZ4, and 7 to 46 times as fast if their bits are shuffled. A query of 26 million pixels on one core, before and after, in seconds:

  | Chunks of `float32` | Before | After |
  |---|---|---|
  | Blosc, LZ4 | 0.150 | 0.130 |
  | Blosc, LZ4 with shuffled bits | 1.954 | 0.082 |
  | Blosc, ZSTD | 0.696 | 0.142 |
  | Blosc, ZLIB | 0.340 | 0.176 |
  | ZSTD | 0.677 | 0.157 |
  | ZLIB | 0.477 | 0.210 |
  | GZIP | 0.398 | 0.178 |

- **BloscLZ** chunks can be read, and small chunks that C-Blosc writes as one stream. Both used to fail.
- **A wrong checksum of ZSTD data is an error.** It used to be read and ignored.

### 14. Installed without a compiler
- **Python wheels** for Linux with glibc 2.17 or later, Alpine Linux, macOS and Windows, on x86-64 and (except Windows) ARM. They need no GDAL, no compiler and no other package. Wheels built before said that they fit any Linux, although they needed the glibc of the machine that built them, and Windows needed the runtime library of Visual C++.
- **npm packages with a finished library** for the same systems. `npm install @skarve/engine` gets the one that fits, and used to need Rust and a C compiler. No script has to run, so it also works with pnpm, Yarn and Bun, which run none unless they are told to.
- Each wheel and each npm package is installed on its system in CI and has to pass tests as installed, and [the workflow that publishes to PyPI](docs/REGISTRY_PACKAGES.md#publishing-workflow-maintainers) now includes the wheels.
- **`pip` and `npm` build without GDAL if there is none**, instead of stopping. `SKARVE_GDAL=1` insists on GDAL, and `SKARVE_GDAL=0` leaves it out.
- `pip install "skarve-engine[geo]"` also installs GeoPandas, PyArrow and rasterio, for zones and rasters in all formats of GDAL. An error that a package is missing says so.
- The pages of the packages on PyPI, npm and crates.io say what Skarve does and how to begin.

### 15. Files in buckets and on any server
- **Buckets** of Amazon S3, Google Cloud Storage and Azure, and of services that work like S3, such as Cloudflare R2: `"s3://bucket/dem.tif"`, `"gs://…"` and `"az://…"` name rasters and files with zones in every language, and `"s3://bucket/tiles/*.tif"` many files as one raster. Public buckets need no settings. For private ones, Skarve finds the keys where the programs of each cloud and GDAL do, such as in `AWS_PROFILE`, from `aws sso login`, a file of Google, `az login` or the role of the machine, and replaces them before they end. This needs neither GDAL nor another package. See [Files in buckets](docs/sources-and-caching.md#files-in-buckets).
- **Many parts at the same time.** `zonal_stats` downloads up to 16 parts of a raster at the same time, and computes meanwhile. 100 zones that cover a COG of 10,980 × 10,980 pixels take 0.6 seconds on a server that needs 50 ms for each answer, instead of 3.8 seconds with one request after the other. For a single zone, three requests are enough, one of them to open the file. This works for Zarr, SKV and mosaics as well, and `http.max_concurrency` allows up to 64 requests.
- **Limits for requests and downloads are for a query**, not for as long as a raster is open. Before, a program that keeps a raster open could not read it any more after 4,096 requests or 128 MiB, whatever it had asked for. The message names the option that allows more.
- **A lost connection does not end a query.** Skarve tries again if a server is busy, does not answer or breaks off, and goes on where a download stopped. Before, the first failure ended the query, and the source could not be used any more. `http.retries` sets the number of tries, see [Rasters on a server](docs/sources-and-caching.md#rasters-on-a-server).
- **Proxies** from `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY` and `NO_PROXY` are used, and **certificates** of the operating system and of `SSL_CERT_FILE`, `CURL_CA_BUNDLE` and `REQUESTS_CA_BUNDLE` are trusted. Before, no raster on a server could be read in a network that needs them.
- **Servers without a strong `ETag`** can be used with `http.require_strong_etag: false`, and redirects with `http.redirects`. `zonal_stats` allows both, and also `http://` addresses that the caller passes to it. Servers that do not answer `HEAD` requests work as well.
- Messages say what went wrong, such as "the server has no such file (HTTP 404)" or "the certificate of the server is not trusted", and never contain the address.
- An SKV file on a server accepts the same `http` options as other rasters. Before, it had smaller limits for the cache and for a request, and could not be read any more after 65,536 reads.
- Two remote Zarr arrays with the same metadata file had the same identity, so a saved index of one was accepted for the other.

### 16. Many files, several rasters, and weights from another raster

- **Files side by side are one raster**: `"tiles/*.tif"` or `mosaic([...])`. A query is about as fast as on one file: means and largest values of 100 zones that cover 120 million pixels in 36 files take 0.23 s on 4 cores, and took 1.2 s. 4,096 files open in 0.1 s, and only those that zones touch are read. Where files overlap, a missing pixel of the first file is looked up in the others. Files may have different NoData values, types and scales. See [Files side by side](docs/zonal-stats.md#files-side-by-side).
- **Several rasters in one call**, in a list, a dictionary with names or an `xarray.Dataset`, give one table. They may have pixels of different sizes and different coordinate systems. Those with the same pixels are read together. See [Several rasters](docs/zonal-stats.md#several-rasters).
- **Weights from another raster**, such as numbers of people, also if its pixels are larger, smaller or begin elsewhere, as long as both consist of whole cells of a common finer grid. No raster is resampled. See [Weights](docs/zonal-stats.md#weights).
- **More statistics**: `weighted_cv`, `class_weight` for the weight of each class, and the place of the smallest and the largest value, `min_center_x` to `max_center_y`.
- **Results as files**: CSV, JSON, Parquet, GeoJSON, GeoPackage, FlatGeobuf and Shapefile in Python, the first two and GeoJSON everywhere else, and `output="geojson"`.
- **Warnings** if something is probably not meant that way, such as zones that do not touch the raster.
- A zone that covers less than a millionth of a pixel had no pixel at all in some places, and now has it everywhere. The same is true for parts of very thin zones.

### 17. The same call everywhere

- **On the command line**: `skarve zonal-stats counties.geojson elevation.tif`. It needs neither Python nor GDAL, and comes with all packages: `npx skarve` works as well, `python -m skarve` too, and `cargo install skarve` installs it by this name. For 200,000 zones on a raster of 100 million pixels, reading the files, measuring and writing the table take 0.9 s on 4 cores if the zones are GeoJSON, and 0.5 s if they are a GeoPackage, a shapefile or a FlatGeobuf file. See [CLI](docs/cli.md#statistics-of-zones).
- **In Node.js**: `zonalStats(zones, raster, stats, options)`, with types for TypeScript. It runs in native threads, can be cancelled, and any number of calls can run at the same time. See [Node](docs/node.md#statistics-of-many-zones).
- **In Rust**: `ZonalStats`. See [Rust](docs/rust.md#statistics-of-many-zones).
- **Files with zones are read by the engine** in all of them: GeoPackage, Shapefile, FlatGeobuf, GeoParquet, GeoJSON and WKB, also in a ZIP file or on a server. This needs neither GDAL nor another package. In Python, those 200,000 zones take 0.9 s from the GeoJSON file (122 MB) to a DataFrame with all properties, and `geopandas.read_file` needs 2.8 s only to read them. In Node.js, it does not block the event loop. See [Files with zones](docs/zonal-stats.md#files-with-zones).
- **GeoParquet files** need no other package either. Skarve reads the outlines of a million zones in 0.11 s on 4 cores, where `geopandas.read_parquet` takes 1.0 s for the file. It reads all versions of GeoParquet, files with Parquet's own type for outlines or with WKB, and lists and structures as in the files of Overture Maps, whose members have names such as `names.primary`. Of a file on a server or in a bucket, it only gets the parts that it needs.
- Shapefiles may have texts in any encoding that their `.cpg` or `.dbf` file names, and a GeoPackage may be open in another program that has not written everything into the file yet. `NaN` in the properties of GeoJSON, which Python writes, is a missing value. GeoJSON may name its CRS once, as GDAL writes it, or in each geometry, as PostGIS does.
- A file that is damaged is an error that says what is wrong with it, and never takes much memory or time. This was tried with more than 140,000 files that were damaged at random.
- All of them have the same statistics, checks, warnings and names of columns.
- Errors of the command line are one line that says what is wrong, for all commands. It is no error if the program that reads its output stops early, as `head` does.
- The command is a part of the library (`re_main` in C), so wheels are a quarter smaller. `import skarve` takes 15 ms, and took 40.

### 18. Coordinate systems without GDAL or PROJ

Skarve now knows more than 11,500 coordinate systems of EPSG and Esri itself, in every language and every build. Before, builds without GDAL only knew WGS 84, its UTM zones and Web Mercator, and Python needed `pyproj` for all others. See [Coordinate systems](docs/coordinate-systems.md).

- **Any definition**: codes, WKT of all versions, PROJJSON, PROJ strings and the keys of GeoTIFF, with more than 60 projections and any parameters. Two definitions of the same system are recognized as such.
- **Climate and weather data** lie where the CF conventions say, in Zarr stores and xarray: rotated poles, geostationary satellites, coordinates in kilometers or radians, and longitudes and latitudes that name no CRS. Units that do not fit the CRS are an error.
- **As exact as PROJ**: within 0.03 mm on nearly all maps. The tests compare it with PROJ in more than 600 places, and with the worked examples of IOGP, which maintains the EPSG dataset. Between old datums it uses the best published parameters for the place, as PROJ does without grids, and leaves this to PROJ if that has grids.
- **Right where PROJ is not**: entries of the public tables for Kosovo, Thailand and San Francisco are wrong, and PROJ reads one for Belgium in a wrong way, by 190 meters to 1.6 kilometers and more. Skarve does not have these errors.
- **`infuse_xarray`** takes arrays with their dimensions in any order, such as `(x, y)`.

### 19. Other improvements

- `cleave` finds medians and quantiles of zones above 262,144 pixels in bounded memory, too, with exactly the same results.
- `cleave_dataframe()` no longer runs the whole query twice if `pyarrow` is not installed.
- The hash that protects rasters in memory from changes is computed on all cores, and only once.
- `EngineError` for a wrong request is also a `ValueError` in Python (`RequestError`).

## 0.4.0

**Zero-Loss Clean Sweep (40/40 Workloads) & Full-Stack SIMD / Remote SKV Release** — eliminates the last remaining Class 1 median loss across the entire 40-workload SOTA benchmark suite (**34/34** single-core plain GeoTIFF/COG wins/ties, **32/32** single-core SKV wins with **0 losses**, and **6/6** multi-core Category I wins up to **129.8×** on plain COGs and **202.0×** on SKV, with `0` errors and `0.00e+00` numerical error vs Shapely float64 oracle and across thread counts).

### Remote HTTP/S3 & SKV WAN latency
- **Bounded sliding-window HTTP worker pool (`src/io.rs`)**: Replaced lock-step concurrent HTTP range batches in `RangeSource::prefetch_exact_ranges` with a dynamic atomic-cursor `thread::scope` pool (`prefetch_parallel_sliding`) within the existing scratch cap, eliminating head-of-line tail blocking and repeated worker spawns while preserving canonical cache insertion order.
- **Single-request `fused_open` & parallel coalesced directory/boundary prefetch for remote SKV (`src/source.rs`, `src/skv.rs`, `src/skv_prefetch.rs`, `src/stored_summary.rs`)**:
  - Enabled opt-in `http.fused_open: true` on remote SKV sources (eliminating duplicate open/start-of-query `HEAD`s while retaining conditional `If-Match` and mandatory post-query strong `ETag` verification).
  - Combined `Inside` summary nodes and `Boundary` leaf directory pages into a single parallel coalesced `prefetch_directory_for_records` burst, and expanded boundary prefetch waves up to 256 leaves with strictly touching run merging (zero unselected gap bytes, zero interior fetches).
  - Turned `catG_http35ms_dem_large` `skarve-skv-http` from `0.47×` (`2.05 s`) to **`1.21×` faster than GDAL (`767.4 ms` vs `927.1 ms`)** while keeping **9.3× less bandwidth** (`2.39 MiB` vs `22.2 MiB`), and cut 20-band `skarve-skv-rowgroup-http` over 35 ms WAN RTT to **`244.5 ms` (`3.58×` faster than GDAL, 7 total HTTP requests)**.

### Native GeoTIFF/COG, batch `cleave` & SIMD SKV engine speedups
- **AVX2 256-bit byte-plane unshuffle, row-range Predictor skipping & zero-thrash `TileCache` (`src/geotiff_native.rs`)**: Added AVX2 `unshuffle_4_planes` + SSE2 `unshuffle_2_planes`, restricted TIFF Predictor 2/3 & endian decoding to touched row ranges (`undo_predictor_and_endian_rows`), and bypassed guaranteed-evicted `TileCache` insertions on large single-pass local queries.
- **Batch compilation, X-pruned scanline windows & parallel `rebucket_geometry` (`src/coverage.rs`, `src/batch.rs`)**: Removed redundant GeoJSON normalization before zero-DOM WKB parsing in `compile_with_budget`, added `compile_for_batch` + X-bounds pruning in `PreparedScanline::compile_window_parts`, switched `compile_one_zone` to `O(1)` dense bounding-box tile slots, buffered BLAKE3 layout digest hashing, and parallelized `rebucket_geometry` across target tiles (lifting 4-core `catI_mt_wc_batch_hex_1000` to **`215.6 ms` = `22.3×` vs `exactextract` / `16.1×` vs GDAL MT**).
- **AVX2 masked Float32 reduction & zero-alloc SIMD SKV (`src/typed_reduce.rs`, `src/skv.rs`, `src/skv_deflate.rs`, `src/skv_group.rs`)**:
  - Added AVX2 4-lane masked Float32 Knuth TwoSum (`reduce_f32_avx2_masked`) with zero-mask fast skip and SWAR `all_mask_nonzero` unmasked SIMD bypass.
  - Vectorized SKV inverse `byte_delta` with shared SIMD prefix-sum + AVX2/SSE2 unshuffle and thread-local scratch, added reusable-buffer `decode_zlib_into` and zero-alloc direct local SKV reductions (both 1-core and multi-core), and added cache-linear multi-member `restore_group_windows_bulk` for `row_group_v1` (lifting single-core SKV speedups to **`4.89×`** 20-band interactive, **`11.67×`** single-band interactive, **`3.59×`** batch, and **`92.70×`** on 48 km WorldCover 10 m).
- **Verified SOTA benchmark results (`benchmarks/sota/results/`, Run #51301916462)**: Archived `v0.3.0` (`51243002369`) under `benchmarks/sota/results/v0.3.0_51243002369/` while retaining immutable `baseline_b4cc97f/` and `v0.2.0_50930714621/`.

## 0.3.0

**Hyper-Native GeoTIFF/COG Engine & Deterministic Multi-Core Release** — makes Skarve the fastest exact fractional-coverage zonal statistics engine directly on **plain, untouched GeoTIFF/COGs** (34/34 single-core workloads faster than or tied with the fastest Class 1 competitor including metered WAN HTTP and live AWS S3, plus 6/6 multi-core Category I wins up to **127.8×** on plain COGs and **168.1×** on SKV, with `0` errors and `0.00e+00` numerical error vs Shapely oracle and across thread counts).

### Pure-Rust GeoTIFF/COG engine, SIMD kernels & deterministic parallelism
- **Pure-Rust zero-copy GeoTIFF/BigTIFF/COG reader (`src/geotiff_native.rs`)**: Reads local and remote tiled/stripped GeoTIFF/COGs directly in Rust without GDAL per-tile normalization copies. Supports DEFLATE (`libdeflate` on Linux + pure-Rust SIMD `zlib-rs` everywhere else), LZW (`weezl`), ZSTD (`ruzstd`), PackBits, and SSE2/SSSE3 vectorized TIFF Predictors 2 & 3 (`u8`/`u16`/`u32`/`f32` byte-plane unshuffle), with compact LRU decoded tile caching and recycled decode scratch.
- **Direct typed AVX2 + portable SIMD reductions (`src/typed_reduce.rs`)**: Reduces raw `u8`/`i8`/`u16`/`i16`/`u32`/`i32`/`f32`/`f64` tiles directly into accumulators with exact `i128` integer accumulation and 4-lane branchless Knuth TwoSum compensated binary64 summation (`0.00e+00` error vs scalar oracle), powering both native GeoTIFF/COGs and SKV tiles (`src/skv.rs`, `src/stored_summary.rs`).
- **Deterministic multi-core execution (`src/parallel.rs`, `SKARVE_THREADS`)**: Bounded worker pool respecting `SKARVE_THREADS` → `OMP_NUM_THREADS` → `GDAL_NUM_THREADS` → available CPUs with canonical tile merge ordering for bit-exact (`0.00e+00`) single-thread vs multi-thread parity.
- **Geometry, scanline & batch throughput (`src/coverage.rs`, `src/hierarchy.rs`, `src/geometry.rs`, `src/batch.rs`)**:
  - `IndexedRing` 32-vertex block-skipping scanlines, `O(log E)` `EdgeBox` quadtree pruning, and `O(1)` dense tile partitioning.
  - Direct zero-DOM 2D WKB parser accepting both `{"type":"WKB","hex":...}` and compact `{"type":"WKB","base64":...}` envelopes (33% smaller wire payload across Python/Node bindings) with lazy rational fallback (`src/precise.rs`).
  - Zero-recompile `rebucket_geometry` on `window_policy: "source_layout"` promotions, physical-tile-grouped multi-core batch reduction, and exact-capacity typed `ReadyRow::Numeric` buffering (`1,000 × 20` bands in a single slice inside `32 MiB`).
- **Remote HTTP/S3 cold-start & multi-wave coalescing (`src/source.rs`, `src/source_adapter.rs`, `src/geotiff_native.rs`)**:
  - Opt-in single-request `http.fused_open: true` fusing open metadata probe + prefix seed and skipping duplicate start-of-query `HEAD` while preserving `If-Match` strong `ETag` pinning and mandatory post-query `HEAD` verification.
  - Expanded remote GeoTIFF `max_range_bytes` up to `8 MiB`, clipped overlapping COG leader/trailer edges for reliable 2-tile range coalescing, and switched multi-wave remote streaming to physical-offset-sorted cache-bounded prefetch-then-decode waves.
- **Verified SOTA benchmark results (`benchmarks/sota/results/`, Run #51243002369)**: Archived `v0.2.0` under `benchmarks/sota/results/v0.2.0_50930714621/` (keeping `baseline_b4cc97f/` immutable) and added Category I multi-core scaling benchmarks + `C1-MT` dashboard filter.

## 0.2.0

First cross-platform public release (**Linux, macOS, and Windows** with GDAL 3.8+) across **Rust**, **Python (`skarve-engine`)**, **Node.js / TypeScript (`@skarve/engine`)**, **CLI (`skarve` / `raster-engine`)**, and the **C ABI**.

### Cross-platform & standalone ergonomics
- Full Linux (`x86_64`), macOS (`arm64`), and Windows (`x64`) source-build and CI coverage, with automatic pure-Rust `miniz_oxide` deflate fallback whenever Linux `libdeflate` is unavailable.
- Automatic GDAL 3.13+ ABI clamp (`GDAL_VERSION=3.12.0`) in `bindings/python/setup.py` and `bindings/node/install.mjs` for zero-config Homebrew builds.
- Direct 2D WKB/EWKB geometry support across Rust, Python (including Shapely/GeoPandas `.wkb` / `.__geo_interface__`), Node.js (`Uint8Array`/`Buffer`), and CLI (`.wkb`).
- Explicit opt-in polygon CRS reprojection (`reproject=True` / `reproject: true` / `--reproject`) via GDAL/PROJ while preserving fail-closed strict native-grid CRS matching by default.
- Removed project-specific compatibility shims; verified 0 findings under `scripts/audit_publication.py`.

### Performance & correctness fixes (verified on free GitHub Actions SOTA suite)
- **IEEE-754 interval-certified exact quantiles & median (`src/reducers.rs`)**: Uses Knuth TwoSum + FMA interval enclosures to prove bit-exact equivalence to `BigRational` with automatic rational fallback on near-ties, subnormals, or overflow — turning `catH_adv_median_quantile` from `0.22×` (`733 ms`) to **2.81× faster than `exactextract`** (`57.8 ms`).
- **Accurate stored-summary work budgets (`src/stored_summary.rs`, `src/hierarchy.rs`, `src/coverage.rs`) & `MAX_CELLS = 500_000_000` (`src/model.rs`)**: Replaced the overly conservative upfront `total_records * vertices <= 100M` and `width * height * vertices <= 100M` caps with actual quadtree traversal and row×vertex work budgets. Unlocks SKV hierarchical summaries on 10 m ESA WorldCover up to 48 km radius (`112.2 ms` vs `2.95 s` GDAL 3.13 = **26.25×**, empirical scaling exponent $\alpha_{\text{skv}} = 0.21$) and complex 1,000–6,000-vertex polygons.
- **Adaptive band-group splitting for all unweighted band counts (`src/streaming.rs`, `src/batch.rs`, `src/stored_summary.rs`)**: Removed the `> 20`-band gate so 16–20 band `256×256` GeoTIFFs/COGs split cleanly under `TILE_BYTES` locally and over HTTP (weighted queries retain strict co-resident admission).
- **Remote COG cold-start & SKV wave boundary prefetch (`src/io.rs`, `src/source_adapter.rs`, `src/skv_prefetch.rs`, `src/stored_summary.rs`)**: Expanded per-source HTTP `max_concurrency` up to 8, added opt-in `metadata_prefetch_bytes` + `small_read_page_bytes` (cutting live AWS S3 WorldCover cold start **2.91×**), and generalized remote SKV boundary prefetch from 2 horizontally adjacent leaves to bounded multi-leaf concurrent waves (zero gap bytes, cutting 20-band WAN HTTP latency to **427.8 ms / 11 reqs = 2.05× vs GDAL**, and cutting 64px single-band DEM SKV WAN latency **4.65×** while preserving **9.3×** less egress).
- **Reproducible SOTA benchmark suite & documentation**: Added `benchmarks/sota/` + `.github/workflows/benchmark-sota.yml` (`workflow_dispatch`, free `ubuntu-24.04` runners) with verified baseline (`b4cc97f`) and post-fix (`0.2.0`) reports and interactive HTML dashboard, plus `AGENTS.md` and refreshed cross-platform docs.

## 0.1.1-alpha.1 (private launch candidate)

Adds a safe Rust consumer facade and packaged external examples alongside Python, Node.js/TypeScript and CLI. Curates an independent source history, brand assets, dependency/distribution checklist, public synthetic reproduction commands and the final native benchmark report. Closes test-helper, virtualenv, crate-membership and CI prerequisite integration gaps. No numerical kernel, reader, SKV format/writer or optional exactextract kernel changed in this launch pass.

The benchmark remains the frozen d15 runtime, not a timing claim about this rebuilt interface candidate. Apache-2.0 source release, branding and binary/registry distribution remain separate owner gates.

## 0.1.1-alpha.0 (frozen private milestone)

Adds the self-contained lossless SKV v0 serving format and installed conversion/query workflows. Retains direct TIFF/COG sources, optional preparation and explicit backend/numerical policies. Includes the accepted native-window, bounded boundary-coalescing, shared-mask and narrow median-reuse work. The finite native comparison and all losses are preserved under evaluation 741e528; this milestone is not overwritten by alpha.1.

## 0.1.0-beta.2

Adds the optional pinned exactextract 0.3.0 C++ backend through ordinary source
queries and finite many-zone/many-slice jobs. Explicit selection declares its
fractional calculation policy and Skarve-normalized source interpretation;
native strict remains the default. Embedded execution retains bounded source
windows, typed output ownership, cooperative cancellation and explicit errors
for unsupported isolation/statistics/index combinations.

Adds `Skarve`, `infuse`, `carve`, `ward` and `cleave` product names while retaining
existing API/CLI aliases. Python asynchronous source requests now drain repeated
cancellation and cannot cancel another request before acquiring native ownership.
Node continues using bounded asynchronous native execution. Includes focused
backend examples, declarations, contract tests, installation and source notices.

The beta.1 artifacts remain immutable. This candidate has a separate identity;
its benchmark report distinguishes native, delegated and caller-interface costs.

## 0.1.0-beta.1

First standalone release candidate: native-grid polygon statistics; local and
bounded remote source readers; retained source sessions and byte-bounded decoded
cache; optional persistent summaries with original-source boundaries; shared
multi-polygon/multi-slice jobs with bounded output pages; CLI, Python and Node
interfaces; version 1 typed-buffer ABI with strict and explicit ordered policies.

Includes thin-geometry and cancellation safeguards, source/index identity
validation, generated standalone examples, dependency notices and reproducible
comparative evidence. Linux x86-64 on the documented Ubuntu/GDAL runtime is the
initial binary qualification. The release report records the source-path
regression disposition and workloads where existing engines remain faster.

The implementation combines independently authored systems engineering with
established geometric and aggregation methods.
