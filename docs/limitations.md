# Supported scope and limitations

- **Supported platforms**: Linux, macOS, and Windows, with GDAL 3.8+ or without
  GDAL. Without GDAL, NetCDF files and
  [some TIFF files](sources-and-caching.md#tiff-files) cannot be read.
- **Coordinate systems**: those of EPSG and Esri and definitions with the usual
  projections, except heights, geocentric systems and
  [a few more](coordinate-systems.md). Without the grids of PROJ, a change of
  datum is right to a few meters.
- **Grid & geometry contract**: Grids are queried without resampling. North-up,
  axis-aligned grids are supported everywhere (including SKV snapshots); rotated,
  sheared, and south-up affine grids are supported on native sources when
  `allow_rotated=true` (and by default in `zonal_stats`). Polygons accept GeoJSON,
  Shapely/GeoPandas objects (Python), or WKB/EWKB and default to strict native-grid
  CRS matching; pass explicit `reproject=true` (with an explicit input CRS) to have
  them moved into the CRS of the raster. Zones whose area is not clear are refused,
  not repaired. See [Polygons](polygons.md).
- **Reader envelope**: [TIFF files](sources-and-caching.md#tiff-files) on disk or
  over HTTP, Zarr stores, SKV v0 snapshots, and the selected CF scientific-grid
  envelope are explicit reader contracts, not every format GDAL can open. See the
  [capability manifest](capability-manifest.json).
- **[Zarr](sources-and-caching.md#zarr-stores)** takes two or three dimensions
  with rows and columns last. The raster data types are 8-, 16- and 32-bit
  integers and 32- and 64-bit floats. The only v2 filter is `shuffle`.
- **SKV v0 snapshots**: Optional self-contained lossless snapshots for the
  declared typed TIFF/COG contract. Preserves raw sample/mask bits and exposed
  metadata, with up to 64 stored bands and 128 GiB per object (131,072 leaf
  records for independent payloads, or 16,777,216 for ordered grouped payloads).
  Does not reconstruct arbitrary TIFF tags. See [SKV](skv.md) for limits and
  versioning.
- **Geometry & numerical limits**: The outline of a zone, rather than its area,
  sets the memory that a query needs: up to 256 MiB for the pixels along it.
  Unweighted multi-band queries adaptively split into memory-bounded band groups.
  One `carve` or `cleave` query takes up to 64 bands, and `zonal_stats` up to
  65,535. Zones that are very small or thin compared with a
  pixel use exact rational arithmetic (`src/precise.rs`); optional `exactextract`
  has its own declared fractional policy and known finite-precision differences.
  Medians and quantiles have [limits of their own](NUMERICS.md#quantiles).
- **Many zones**: `cleave` keeps the geometry of all zones in memory and stops with
  an error if they need more than its budget, which happens at about 30,000 small
  zones. [`zonal_stats`](zonal-stats.md) takes any number. Its
  statistics of classes, such as `class_area`, give columns for up to 1,000 distinct
  values, and `weighted_majority` takes up to 8,388,608 of them in a zone.
- **Memory & cancellation**: Tracked cache/window/output budgets do not bound
  every GDAL/GEOS/allocator allocation. Embedded execution is cooperative,
  without a hard kill guarantee.
- **Optional backend scope**: Optional `exactextract` combinations are finite;
  unsupported statistics, policies or execution envelopes fail explicitly.
  Integer counts and spherical semantics cannot be inferred from fractional
  support.
- **Concurrency**: Ordinary native jobs run serially per session. A query of a raster on a
  server sends up to 64 requests at the same time ([`http.max_concurrency`](sources-and-caching.md#rasters-on-a-server)).
  For concurrent application requests, run bounded separate `Skarve` sessions
  under an application scheduler. See [source-window limits](source-windows.md).

The native direct path stays available without preparation or `exactextract`.
[SUPPORT.md](SUPPORT.md) describes deployment and identity boundaries;
[COMPATIBILITY.md](COMPATIBILITY.md) describes versioned contracts.
