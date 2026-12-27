# Competitive landscape for zonal statistics

Survey **26 December 2026**, upstream recheck **27 December** · [Structured records](data/research/catalog.json) · [Search log](data/research/searches.json) · [Benchmark protocol](BENCHMARK_METHODOLOGY.md) · [Correctness audit](AUDIT.md)

## Where to look first

For a polygon that cuts through a pixel, the user must decide what that pixel contributes. A person allocating a population count, a forester asking which classes touch a parcel and a climate researcher estimating a population-weighted temperature can legitimately want three different answers. Only the first application normally calls for summing an extensive raster times **native-grid fractional overlap**. Here “exact” means geometric overlap rather than sampling. It does not imply exact floating-point arithmetic, physical area or correct NoData handling.

| Decision | High-priority alternatives | What can change the answer |
|---|---|---|
| One zone on an ordinary file | Terrio, exactextract, GDAL, Cogzilla | Reader startup, strip layout, strategy, maximum full-resolution request and summary bundle |
| Thousands of distinct zones | GDAL strategies, Terrio, exactextract parallel CLI, GeoTrellis fractional visitor, sparse Rust burns | Decoding one window per zone versus one scan per chunk, skew, geometry work and output conversion |
| Repeat zones over changing images | GeoHalo, extractrs, burn tables, pixtract, xagg for physical means | Reuse a sparse operator only while both the geometry and grid stay fixed |
| Change polygons over a fixed raster | SKV, row prefixes, PostGIS tiles, summed-area tables for rectangles | Rebuild when values change. Constant-time rectangle sums do not generalize to coastlines |
| Binary membership or labeled areas | SedonaDB, Rasters.jl, QGIS, rasterstats, GRASS, Whitebox, NumPy and flox | A single zone ID cannot preserve multiple assignments at overlaps. Price the initial burn |
| Cheapest acceptable estimate | Sampled coverage from regionmask, rio-tiler or terra | Small slivers, holes, geography and the permitted error in the actual statistic |
| Already on a cluster, GPU or warehouse | Sedona, Raptor, Ray, cuRaster, vibeSpatial, Earth Engine or database-native functions | Price transfers, service concurrency, source resolution, provisioning and any grid conversion. No universal cross-hardware ranking |

## Scope and evidence

<!-- survey footprint -->
**114 records** cover 6 primary projects, 46 supplemental studies or components and 62 related, distinct or untested options. The log contains 133 distinct GitHub repository searches. 119 tool searches returned 1,200 distinct names on their first pages, including unrelated results. Discovery also included 13 issue or review searches and 97 PyPI project records. 330 distinct repository snapshots include sources of data, dependencies and documentation.
<!-- end footprint -->

Searches cover multiple languages and spellings, programming ecosystems, remote and indexed execution, raster-vector joins, coverage operators and accelerators. Selection favors a documented operation, usable implementation, a distinct algorithm or a plausible adoption path. Libraries, integrations, algorithms and services are all labeled. The two NumPy controls are implementations for this study. They do not represent separate commercial products. Projects using the same rasterizer can offer different end-to-end costs. They do not constitute independent confirmations of that rasterizer.

The search is a dated, purposive survey. It includes known projects found outside the returned pages. Pages are capped at 60 results and change over time. Keyword collisions, non-public tools, new releases, repositories without searchable descriptions and unsupported registries can all escape it. Package names alone are weak evidence. For example, the Python project named exactcover is unrelated to the Rust rasterizer, and the Python package named terra is not the R package. Neither the number of records nor the number of queries is a count of engines defeated.

Direct access to several publisher, hosted documentation, research-index and cloud endpoints was unavailable from the study host. Use the linked official source trees, API models, release metadata, source papers and reproducible examples for the scope of each claim. No license, binary availability, support agreement or pricing should be inferred from an SDK's open repository. The ArcGIS help link is a reference for a licensed rerun. No current service behavior was independently verified there. Device absence, authorization requirements and unavailable dependencies are recorded as unknowns. No external service was purchased.

### Release and development recheck

The [second pass](data/research/upstream.json) made 260 observations. It checked the default branch and the tags and releases of all 109 unique source repositories, the current versions of 31 PyPI packages, eight CRAN mirror descriptions and the published versions and checksums of the three Rust coverage crates. The original source links preserve the code examined during discovery. Additional branch changes appear below. This check covered public distribution records and repository heads. It could not verify the software deployed inside a hosted product.

For each GitHub project the check retained up to 100 tag names and the first public release among the first 20 entries that the project did not flag as a prerelease. Projects can tag a beta as public, distribute a later stable build elsewhere or use several unrelated version schemes. Check the version links for the basis of each selection. The wider search confirmed [PCRaster 4.4.3 in packaging](https://github.com/conda-forge/pcraster-feedstock/blob/a5b0ce371f8c2c55530b8a9b5d9fa88e11754d2e/recipe/meta.yaml) and found [Orfeo ToolBox 10.0.0](https://github.com/orfeotoolbox/OTB/tree/0225f03677ba67f64fb42f6997d3c406bb37dd8e) below old release candidates in a mirror. The latter is a lower bound on availability because the canonical server was inaccessible.

The three Rust crate checksums match the [newer comparison lock](coverage_current/Cargo.lock). For controlledburn-rs, GitHub's formal releases stopped at 0.3.2 while [0.3.3](https://crates.io/crates/controlledburn/0.3.3) was already published and tagged. Keep both versions and compare the two in the same process environment using identical wrapper code. No PyPI or CRAN version in the recheck differed from the catalog. Tag lists alone can be misleading. For example, an old tag prefixed with a letter may sort ahead of multiple newer releases.

| Default branch movement since discovery | What changed and how to interpret it |
|---|---|
| [terra](https://github.com/rspatial/terra/compare/fb7bc86cde848b45387218c946ffadca8786888c...845f4c65caa0b1a7caf1fccd0487ff141e29786d) | Development 1.9-69 includes extraction by geometry-specific layer, rasterization, masking and zonal edits. The current CRAN comparison remains 1.9-67. No result here times 1.9-69. |
| [Terrio](https://github.com/opengeos/terrio/compare/82e420c4b2a4a0c9c2f8be501002b6f2ab7d8dd8...c25f0a14ef48047b2506b7a8d7823d922dc75969) | Changes include warping near slivers and JavaScript data access. We pin 0.15.0. All measured zonal inputs are on predefined grids. |
| [PostGIS](https://github.com/postgis/postgis/compare/6698954109b6f4efe7a260087f143bd2841438fd...3196d1119c55eb67e3b1ade79a5cc9ad256f7ada) | Changes in topology snapping. Retain the tested raster package. |
| [GRASS](https://github.com/OSGeo/grass/compare/fbabd346aa742838b1ff6a642184fdeb325c2bb1...4d41d902dfe02dce7c09c08fb355eaef66e8677f) | Translation changes and a fix involving an empty vector category list. The result refers to the tested build. |
| [RustGIS](https://github.com/opengeos/RustGIS/compare/bda04cc922ad7fe1ad0a573b4baae38a28531c17...e27ed7b9d23686736c455e7a9fb2f19fc3d41780) | Numerous command, data and engine changes. No comparative timing inferred. |
| [Open Data Cube](https://github.com/opendatacube/datacube-core/compare/b3e87ce8c1ea770a6c00daa35889b84818b0ea1c...5a3d40e456bba2c2c6f18fd2c5fb04d5d0049319) | Development dependencies and Dockerfile. No deployed service tested. |

For another dated check, run [refresh_sources.py](refresh_sources.py) with Python 3.12 and an authenticated GitHub CLI. Pass `--scratch` a new directory outside the repository and `--output` a new JSON path. Reusing the scratch directory resumes the same collection. The latest published version can differ from a compatible binary for a specific operating system.

### Reading the entries

<!-- classes -->
| Class | Meaning | Records |
|---|---|---:|
| A | Analytical fractional coverage or a supporting exact primitive | 40 |
| B | Approximate fractional coverage | 8 |
| C | Center, all touched, binary labels or a stated hybrid | 84 |
| D | Precomputed, indexed or reusable representation | 46 |
| E | GPU or distributed execution | 31 |
| F | Proprietary or hosted processing | 11 |
<!-- end classes -->

Classes can overlap. **A** includes exact geometry primitives, specialized algorithms and methods using a different area metric. It is not a certificate of numerical agreement. **C** includes discrete zone IDs as well as hybrid algorithms. **D** distinguishes reusable plans, including geometry-dependent ones, from an ordinary warm OS cache. **E** and **F** describe execution, not pixel inclusion. When the rule is unknown the entry does not guess it from an operation name.

* **Primary** means a registered comparison path. **Study** identifies a supplemental adapter, subcomponent or control. Both labels describe scope. A failed operation is still recorded, and speed eligibility is decided per measurement.
* **Related** identifies an integration, building block or existing backend. **Distinct** marks a materially different calculation or output. **Untested** identifies an unresolved comparison. None of these three labels means slower.
* “Release” gives the latest stable version identified through the cited package channel or source, with explicit qualifiers where only a source version, installed build or hosted client could be verified. The dated revision links to the development snapshot, which can differ from the installed build. **Activity** is the last observed default-branch commit, not a judgment of project quality. A mirror, API or examples repository only dates that source. Installation and format notes describe a practical route, not every supported driver.
* For computation on a CPU, a missing accelerator claim means no such capability was established for that operation. A reader's support for a URL does not imply efficient range requests, a pinned object version or native storage credentials.

## Research and prior measurements

1. [Dusella et al., SIGMOD Companion 2024](https://doi.org/10.1145/3626246.3654730) and the [RaVeN research project](https://github.com/polydbms/RaVeN) expose the same family of requests to multiple execution backends. Its architecture makes backend selection an experimental variable. This review used the project and its citation, without importing timing claims from a paywalled paper. The similarly named [Java Raven thesis implementation](https://github.com/bitknox/Raven) instead combines spatial trees, compressed raster indexing and a join. It also provides a non-Spark implementation of the [RaptorJoin algorithm](https://doi.org/10.1145/3474717.3483971). The [Raptor 0.10.1 source artifact](https://repo.maven.apache.org/maven2/edu/ucr/cs/bdlab/raptor/0.10.1/raptor-0.10.1-sources.jar) uses scanlines through row centers in Intersections.java. A count of join matches does not establish a fractional sum.
2. [Schwarzwald and Geil, JOSS 2024](https://doi.org/10.21105/joss.07239) use a climate and population example to separate overlap weighting from secondary population weights. [Full text reviewed](https://github.com/openjournals/joss-papers/blob/6119c904c1fbce4d014994e759a884ad840bcd75/joss.07239/10.21105.joss.07239.pdf). The distinction affects both the units and whether a sparse map can be reused. [Graesser et al., JOSS 2026](https://doi.org/10.21105/joss.10812) describe GeoWombat's Dask graphs and remote-sensing pipelines. [Full text reviewed](https://github.com/openjournals/joss-papers/blob/6119c904c1fbce4d014994e759a884ad840bcd75/joss.10812/10.21105.joss.10812.pdf). A lazy graph needs an explicit materialization step in any timed comparison.
3. [Exactextract's performance study](https://github.com/isciences/exactextract/blob/c41ab0f4741c25c5aa12676c8963242e0079f4c6/python/doc/performance.rst) varies watershed granularity and GPW resolution. It links block rereads to feature order and active state to traversal direction. [Upstream parallel processor](https://github.com/isciences/exactextract/pull/161) motivates a separate C++ TBB comparison. [Coverage precision work](https://github.com/isciences/exactextract/pull/201) is a reason to identify development revisions separately from releases.
4. [Exactcover's six-country comparison](https://github.com/moradology/exactcover/tree/933830ab8d88288363e89501ec29e8b6dbf7f38a/benchmarks/coverage) includes GEOS per-cell validation and supersampling. Geometry is already parsed, timing is single threaded and uses the best of five to seven trials. Its [accumulator study](https://github.com/moradology/exactcover/tree/933830ab8d88288363e89501ec29e8b6dbf7f38a/benchmarks/zonal) also varies reduction precision. Neither experiment measures the path from an arbitrary compressed file through a per-zone table. This review tests both the Rust component and an integrated reader.
5. The [Sedona technical article](https://github.com/apache/sedona/blob/aca62a9419861639e2322be4e7388782ed985d75/docs/blog/posts/zonal-statistics.md) reports a first uncached 56 seconds for 26 cantons and 7,006,027 summarized pixels. This mixes remote reads, tiles and distributed computation. No multiplication or division by that number can yield a matched speedup for our hosts. [Upstream issue 3594](https://github.com/apache/sedona/issues/3594) also illustrates why a tile boundary is a correctness concern.
6. [Eider's grid comparison](https://github.com/dnf0/eider/blob/a930f34c3da2566dd1a45a685eb7e3c29739c7d2/docs/docs/engineering/zonal_stats.mdx) times centroid, touched and areal SQL. Its 100,000-asset example has different maxima under different rules. Arithmetic point lookup assumes a different measurement model again. The lesson for SQL is to count rows and compare values before diagnosing a slow spatial join. [RaQuet's published comparison](https://github.com/CartoDB/duckdb-raquet/blob/94b9dbca2e7d761b85195fdc78435c88060483d7/benchmark/README.md) involves an M3 Max, a BigQuery UDF and multiresolution tiles. Its [other study](https://github.com/CartoDB/duckdb-raquet/blob/94b9dbca2e7d761b85195fdc78435c88060483d7/docs/PERFORMANCE_COMPARISON.md) includes tile summaries and point lookup. Those costs cannot substitute for arbitrary weighted polygons.
7. [The R and Python raster benchmarks](https://github.com/kadyb/raster-benchmark/tree/5f3ca296a9358a0756ab37afa49bdf3bf246ffa0) use straightforward user calls. The [multilanguage benchmark project](https://github.com/a2rk313/benchmark-thesis/tree/22e409ce9382899b6acd7b9b7a60d6136e2d1e4d) reports different R and Python orderings in headless and GUI summaries. The [raster extraction comparison](https://github.com/thiagosfsilva/raster_extract_benchmarks/tree/0b29ac5c566061787867f450eddd7856ea3d7c6e) explicitly identifies work in progress. These inform user-facing costs and choice of languages. They do not settle equal-output rankings.
8. [Cogsieve](https://github.com/ahotimski00/cogsieve/tree/3b9b48286dc202487ed81a3a796d1410390716b1) reports a large parcel-screening advantage on a single pass and also reports different pass counts. Its benchmark changes inclusion semantics and reads through the network. [Sustainscapes](https://github.com/Sustainscapes/Fractional-Raster-Vector-Clipping-Operator-for-Multiscale-Spatial-Analysis/tree/086f066738d78bb2f4b12ac974213b2978b67af6) publishes boundary-bias examples with the SQL. Both strengthen the case for preserving disagreements in the evidence.
9. [Microsoft's notebook](https://github.com/microsoft/PlanetaryComputerExamples/blob/43fa6ade9b82136891f1346727db511fd8281ae5/tutorials/zonal_statistics.ipynb) uses xarray-spatial. [Wherobots' script](https://github.com/wherobots/geospatial-data-engineering-associate/blob/443aeeaf4102e2ac53af56b63f654e2c0806c19d/week-3/scripts/week-3-raster-zonal-stats.py) uses a Sedona SQL operation. [Google's example](https://github.com/google/earthengine-community/blob/3269a1c77506758736068a4f54cd94490d34a685/examples/google-cloud-next-2025/bigquery-integrated-earth-data/02_ST_RegionStats.ipynb) supplies a WorldCover scale of 1,000 metres. These are concrete integration patterns. They are not trials of the same pixels under an equal resource envelope.

## Inventory

<!-- generated inventory -->

* [Direct fractional methods](#direct-fractional-methods)
* [Reusable coverage and specialized kernels](#reusable-coverage-and-specialized-kernels)
* [Interfaces, delegates and approximation](#interfaces-delegates-and-approximation)
* [Raster masks and array reductions](#raster-masks-and-array-reductions)
* [Desktop GIS, Julia and Rust alternatives](#desktop-gis-julia-and-rust-alternatives)
* [Spatial SQL, indexed joins and distributed computing](#spatial-sql-indexed-joins-and-distributed-computing)
* [GPU, cloud platforms and hosted services](#gpu-cloud-platforms-and-hosted-services)
* [Additional integrations and research software](#additional-integrations-and-research-software)

## Direct fractional methods

### [exactextract Python](https://github.com/isciences/exactextract) · A · Primary

[Source](https://github.com/isciences/exactextract/tree/c41ab0f4741c25c5aa12676c8963242e0079f4c6) · [development c41ab0f47](https://github.com/isciences/exactextract/tree/c41ab0f4741c25c5aa12676c8963242e0079f4c6) · 2026-12-19 · Activity in 2026

**Release** [0.3.0](https://pypi.org/project/exactextract/0.3.0/) · **License** Apache-2.0 · **Implementation** C++ and Python

* **Statistics** Count, sum, mean, extrema, moments, quantiles, classes, second raster weights and callbacks
* **Pixels and fractions** Analytical planar fractions. Weighted quantiles interpolate.
* **Preparation** No mandatory index
* **Parallelism** Feature sequential or raster sequential. Reader and outer jobs can parallelize.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL, Rasterio, xarray and arrays, OGR and GeoPandas · **Remote** Depends on reader, including VSI
* **Install** Python wheel plus geospatial readers
* **Comparison** Both traversal strategies on the same files. Main branch reports 0.3.1-dev. Compare common summaries. Interpolation gets its own test, with no speed credit for inverted CDF.

### [exactextract CLI and library](https://github.com/isciences/exactextract) · A · Study

[Source](https://github.com/isciences/exactextract/tree/c41ab0f4741c25c5aa12676c8963242e0079f4c6) · [development c41ab0f47](https://github.com/isciences/exactextract/tree/c41ab0f4741c25c5aa12676c8963242e0079f4c6) · 2026-12-19 · Activity in 2026

**Release** [v0.3.0](https://github.com/isciences/exactextract/releases/tag/v0.3.0) · **License** Apache-2.0 · **Implementation** C++

* **Statistics** Native named reducers including weighted means, distributional statistics and raw coverage
* **Pixels and fractions** Analytical polygon grid intersection
* **Preparation** No mandatory index
* **Parallelism** Sequential feature and raster. TBB build also has raster parallel.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL rasters, OGR layers, CSV and GDAL outputs · **Remote** VSI via GDAL
* **Install** CMake, GEOS, GDAL, CLI11 and optional oneTBB
* **Comparison** Include launch, input and CSV costs on both sides. Test the parallel executable with two chunk caps. Python bindings need their own evidence.

### [exactextractr](https://github.com/isciences/exactextractr) · A · Primary

[Source](https://github.com/isciences/exactextractr/blob/6e0226c30d6ba99755ceb536e796559b0667abd7/DESCRIPTION) · [development 6e0226c30](https://github.com/isciences/exactextractr/tree/6e0226c30d6ba99755ceb536e796559b0667abd7) · 2026-12-17 · Activity in 2026

**Release** [0.10.1](https://github.com/cran/exactextractr/blob/5a0ad3c6e913378d99cb6ac3e10fd4a9e6034d4b/DESCRIPTION) · **License** Apache-2.0 · **Implementation** R and C++

* **Statistics** Named weighted summaries, quantiles, categories, extracted pixels or R functions
* **Pixels and fractions** Planar fractions by default, alternative area weights available
* **Preparation** No mandatory index
* **Parallelism** Native summaries, caller task parallelism
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** SpatRaster or Raster objects, sf polygons · **Remote** Depends on underlying reader
* **Install** R, GEOS, sf, terra and exactextractr
* **Comparison** Use compiled summaries with IDs appended. Separate release line from Python. Development DESCRIPTION says 0.11.0.

### [GDAL raster zonal-stats](https://github.com/OSGeo/gdal) · A C · Primary

[Source](https://github.com/OSGeo/gdal/blob/4fa84be0af2fa200b497b3084f7c554043bb47d7/doc/source/programs/gdal_raster_zonal_stats.rst) · [development 4fa84be0a](https://github.com/OSGeo/gdal/tree/4fa84be0af2fa200b497b3084f7c554043bb47d7) · 2026-12-26 · Activity in 2026

**Release** [3.13.4](https://pypi.org/project/GDAL/3.13.4/) · **License** MIT-style core, drivers vary · **Implementation** C++ with CLI and API bindings

* **Statistics** Count, sum, mean, range, extrema, moments, weighted and categorical stats. Median restricted.
* **Pixels and fractions** Default binary, all touched or opt-in fractional via GEOS
* **Preparation** No mandatory index
* **Parallelism** Feature traversal default. Raster traversal with chunk budget. Driver threading varies.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL rasters, OGR or zone rasters · **Remote** VSI, HTTP and cloud backends
* **Install** GDAL 3.12+ command with recent GEOS for fractional. Verify build at runtime.
* **Comparison** Both traversal strategies, plus separate native CLI. The synthetic NaN exception and unsupported ranks do not eliminate ordinary sums.

### [terra](https://github.com/rspatial/terra) · A B C · Primary

[Source](https://github.com/rspatial/terra/blob/fb7bc86cde848b45387218c946ffadca8786888c/DESCRIPTION) · [development fb7bc86cd](https://github.com/rspatial/terra/tree/fb7bc86cde848b45387218c946ffadca8786888c) · 2026-12-26 · Activity in 2026

**Release** [1.9-67](https://github.com/cran/terra/blob/3159f59b80074889b3b3bbe388db7db510cd3d9e/DESCRIPTION) · **License** GPL-3.0-or-later · **Implementation** R and C++

* **Statistics** Extraction, count, sum, mean, extrema, tables and user reducers subject to selected method
* **Pixels and fractions** Center, touches, approximate weights or exact coverage. Geographic exact area can use a different metric.
* **Preparation** No mandatory index
* **Parallelism** Compiled block processing. TBB build does not guarantee threaded extraction.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** SpatRaster, SpatVector and GDAL-supported sources · **Remote** GDAL VSI where supported
* **Install** R binary or Rcpp, GDAL, GEOS, PROJ and system libraries
* **Comparison** Standard 1.9-50 with its native definition. Isolate recent 1.9-67 and explicit planar variants as secondary. Development 1.9-68.

### [Terrio](https://github.com/opengeos/terrio) · A C · Primary

[Source](https://github.com/opengeos/terrio/blob/82e420c4b2a4a0c9c2f8be501002b6f2ab7d8dd8/crates/terrio/src/ops/zonal.rs) · [development 82e420c4b](https://github.com/opengeos/terrio/tree/82e420c4b2a4a0c9c2f8be501002b6f2ab7d8dd8) · 2026-12-26 · Activity in 2026

**Release** [0.15.0](https://pypi.org/project/terrio/0.15.0/) · **License** MIT plus third-party notices · **Implementation** Rust, Python and CLI

* **Statistics** Coverage count, sum, mean, extrema, moments, median and weights
* **Pixels and fractions** Binary membership or analytical fractional, interpolating weighted median
* **Preparation** No mandatory index
* **Parallelism** Parallel Rust execution and strip reads, one grid plan for matching bands
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Native TIFF, raster stacks and vector files including GeoPackage · **Remote** HTTP and cloud readers depend on format
* **Install** Python terrio wheel or Cargo
* **Comparison** Explicit fractional statistics and actual requested bands. Particularly relevant when there is no prior index.

### [Cogzilla](https://github.com/moradology/cogzilla) · A C · Primary

[Source](https://github.com/moradology/cogzilla/blob/cb9955497ca4d1e70656db05845aee361d5ea7ef/crates/cogzilla-zonal/README.md) · [development cb9955497](https://github.com/moradology/cogzilla/tree/cb9955497ca4d1e70656db05845aee361d5ea7ef) · 2026-12-25 · Activity in 2026

**Release** [v0.18.0](https://github.com/moradology/cogzilla/releases/tag/v0.18.0) · **License** MIT · **Implementation** Rust, Python, service and WASM

* **Statistics** Band statistics, coverage, weights, quantiles, histograms and labels
* **Pixels and fractions** Exactcover kernels, optional physical area weights and binary burns. Resolution limits matter.
* **Preparation** No mandatory index
* **Parallelism** Concurrent IO and Rust tiles, mode dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** COG, Zarr and STAC in the stack, GeoJSON polygons · **Remote** HTTP and object stores
* **Install** Build pinned PyO3 module with maturin or use matching distribution
* **Comparison** Request exact coverage, verify the grid and include geometry conversion. The [4,096-cell cap](AUDIT.md) silently changes one large grid. Test an additional [pixel-aligned split](cogzilla_parts.py). A coverage cutoff of one millionth agrees with eight [extra extrema differences](data/definitions/extrema.json) across 6,830 original zones. Skarve also has a [small-overlap defect](AUDIT.md) on constructed cases. Native CPU flags follow the project.

### [Sabre](https://github.com/IndawoMaps/sabre) · A · Study

[Source](https://github.com/IndawoMaps/sabre/tree/11eb154765c25c605fbfde86efff89f6acf0dbc2) · [development 11eb15476](https://github.com/IndawoMaps/sabre/tree/11eb154765c25c605fbfde86efff89f6acf0dbc2) · 2026-10-26 · Activity in 2026

**Release** [v0.1.1](https://github.com/IndawoMaps/sabre/releases/tag/v0.1.1) · **License** Apache-2.0 · **Implementation** Rust service

* **Statistics** Coverage sum and count, distribution, classes and area
* **Pixels and fractions** Analytical pixel fractions and separate physical-area output
* **Preparation** Persistent HTTP process with cache
* **Parallelism** Server request threads and connection reuse
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Tiled GeoTIFF and COG, geometry or provider ID · **Remote** HTTP ranges and local file root
* **Install** Build Rust executable and start the service
* **Comparison** Price the entire client round trip with local files. Keep server sessions separate from imported file APIs.

### [GEOS GridIntersection](https://github.com/libgeos/geos) · A · Study

[Source](https://github.com/libgeos/geos/blob/184d2177a715cb6f601dc8685644749510c4ee08/benchmarks/operation/GridIntersectionPerfTest.cpp) · [development 184d2177a](https://github.com/libgeos/geos/tree/184d2177a715cb6f601dc8685644749510c4ee08) · 2026-12-26 · Activity in 2026

**Release** 3.15.1 installed · **License** LGPL-2.1 · **Implementation** C++ and C

* **Statistics** Intersection weights, caller supplies reduction
* **Pixels and fractions** Direct planar polygon grid intersections
* **Preparation** No mandatory index
* **Parallelism** Independent geometries can use separate contexts
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GEOS geometry and grid bounds · **Remote** Caller supplies data
* **Install** Recent GEOS headers, compiler and a reader
* **Comparison** A custom grid sum checks the cost of the primitive behind other tools. Shares geometry lineage with the oracle. No attribution of our reduction to GDAL.

### [GeoTrellis](https://github.com/locationtech/geotrellis) · A C E · Study

[Source](https://github.com/locationtech/geotrellis/tree/a5501467ab47072e302fd751e64325ecd230452b) · [development a5501467a](https://github.com/locationtech/geotrellis/tree/a5501467ab47072e302fd751e64325ecd230452b) · 2026-12-06 · Activity in 2026

**Release** [v3.8.1](https://github.com/locationtech/geotrellis/releases/tag/v3.8.1) · **License** Apache-2.0 · **Implementation** Scala and JVM

* **Statistics** Visitors, sums, distributions, custom reductions and per-cell weights
* **Pixels and fractions** FractionalRasterizer supplies overlap. Ordinary polygonal visitors have separate sampling rules.
* **Preparation** Local tiles or partitioned layer catalog
* **Parallelism** Tile or layer partitioning
* **GPU or distributed** Spark distributed option. CPU path here.
* **Inputs** GeoTIFF tiles, vector geometry and layer catalogs · **Remote** Range readers and object-store modules
* **Install** JVM, Maven or sbt. Spark optional for local tiles.
* **Comparison** Explicit weighted sum and separate binary rasterizers. A single JVM says nothing about cluster throughput.

### [SAGA GIS](https://github.com/saga-gis/saga-gis) · A C · Study

[Source](https://sourceforge.net/projects/saga-gis/files/) · [development 24b7957d0](https://github.com/saga-gis/saga-gis/tree/24b7957d0edf0689ac531b5ce6752a7a2c6acb41) · 2025-06-12 · No 2026 commit seen

**Release** 9.8.0 tested · **License** GPL core with LGPL API, modules vary · **Implementation** C++

* **Statistics** Polygon grid statistics including sums, count, mean, extrema and distribution measures
* **Pixels and fractions** Cell centers, cell area and area weighted options
* **Preparation** Grid import and polygon conversion
* **Parallelism** OpenMP availability varies by tool
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** SAGA grids, GDAL imports and vector layers · **Remote** Stage locally for tested command
* **Install** SAGA tools and saga_cmd
* **Comparison** Show native and converted weighted paths separately. Polygon grid coordinates, part orientation and holes matter. GitHub mirror lags upstream.

### [PostGIS Raster](https://github.com/postgis/postgis) · A C D · Study

[Source](https://github.com/postgis/postgis/blob/6698954109b6f4efe7a260087f143bd2841438fd/raster/test/regress/rt_intersection_fractions.sql) · [development 669895410](https://github.com/postgis/postgis/tree/6698954109b6f4efe7a260087f143bd2841438fd) · 2026-12-26 · Activity in 2026

**Release** 3.7.1 tested · **License** GPL-2.0-or-later · **Implementation** C, SQL and PostgreSQL

* **Statistics** Summary aggregates, histograms, map algebra and custom sums
* **Pixels and fractions** ST_Clip uses binary rules. ST_IntersectionFractions exposes cell weights for explicit reduction.
* **Preparation** Load and tile raster, spatial index, geometry tables
* **Parallelism** Planner, tile jobs and query-specific parallel safety
* **GPU or distributed** PostgreSQL host, no cluster assumed
* **Inputs** PostGIS Raster and geometry, GDAL imports · **Remote** Server-side GDAL and out-of-db where enabled
* **Install** PostgreSQL, recent PostGIS Raster and load tools
* **Comparison** Benchmark weighted SQL including a separate load price. Test two tile sizes. Mainline 3.8.0dev. Distinguish from the easier ST_Clip summary.

## Reusable coverage and specialized kernels

### [GeoHalo](https://github.com/campiohe/geohalo) · A D · Study

[Source](https://github.com/campiohe/geohalo/tree/3eb04482ea9798ac4c341ef4f06a8b98b7b65c22) · [development 3eb04482e](https://github.com/campiohe/geohalo/tree/3eb04482ea9798ac4c341ef4f06a8b98b7b65c22) · 2026-10-19 · Activity in 2026

**Release** [2.2.0](https://pypi.org/project/geohalo/2.2.0/) · **License** MIT · **Implementation** Python, exactextract and sparse algebra

* **Statistics** Sum and mean with optional weights, multiple values at once
* **Pixels and fractions** Exact fractions with optional spherical correction
* **Preparation** Build grid and polygon stencil, cache in RAM or NPZ
* **Parallelism** Sparse matrix by dense batch. Library threading varies.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Regular longitude and latitude grids, NumPy or xarray · **Remote** Via array loader
* **Install** Python geohalo, geometry and sparse dependencies
* **Comparison** Timed planar runs charge stencil construction and require a fixed grid and zones. On 300 weather means, the optional spherical correction matches planar fractions times whole-cell areas.

### [extractrs](https://github.com/DeepGroundwater/extractrs) · A C D · Study

[Source](https://github.com/DeepGroundwater/extractrs/tree/e0c3f1284f0e7c444533598987e26954839e0a1d) · [development e0c3f1284](https://github.com/DeepGroundwater/extractrs/tree/e0c3f1284f0e7c444533598987e26954839e0a1d) · 2026-07-07 · Activity in 2026

**Release** [0.1.3](https://pypi.org/project/extractrs/0.1.3/) · **License** Apache-2.0 · **Implementation** Rust and Python

* **Statistics** Mean, sum, count, extrema, variance and standard deviation
* **Pixels and fractions** Exact polygon overlap or center test
* **Preparation** Build a coverage cache per grid and zone set
* **Parallelism** Cache reuse across arrays and time steps. Thread use depends on binding.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** WKB, NumPy and xarray, optional rioxarray · **Remote** Loader or pipeline dependent
* **Install** Python extractrs, optional rio extra
* **Comparison** Exact cached and uncached API with a shared window reader. Verify actual IDs and empty geometries.

### [GDAL burn](https://github.com/hypertidy/gdal-burn) · A D · Study

[Source](https://github.com/hypertidy/gdal-burn/tree/49c2f0b22dfa899ef267535f01eee80ffb29f796) · [development 49c2f0b22](https://github.com/hypertidy/gdal-burn/tree/49c2f0b22dfa899ef267535f01eee80ffb29f796) · 2026-12-26 · Activity in 2026

**Release** No tag verified, 0.0.1 source build · **License** Apache-2.0 · **Implementation** C++ GDAL plugin

* **Statistics** Count, weight, sum, mean, standard deviation and extrema
* **Pixels and fractions** Controlledburn analytical fractions
* **Preparation** Build interior spans and boundary cells, optionally save Parquet
* **Parallelism** Block reads and row prefix sums, driver parallelism varies
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL raster and vector layers, burn tables · **Remote** VSI via GDAL
* **Install** Build and load plugin with compatible GDAL, Arrow and Parquet for storage
* **Comparison** Compare fresh and precomputed burns. A plugin has separate installation and capabilities from stock zonal-stats.

### [pixtract](https://github.com/mdsumner/pixtract) · A D · Study

[Source](https://github.com/mdsumner/pixtract/blob/80c3bc8d92062ba9755877a067ebcf0cb9ebd009/pyproject.toml) · [development 80c3bc8d9](https://github.com/mdsumner/pixtract/tree/80c3bc8d92062ba9755877a067ebcf0cb9ebd009) · 2026-11-07 · Activity in 2026

**Release** No stable tag verified, source 0.0.1 · **License** MIT · **Implementation** Python and R

* **Statistics** Point extraction, grouped count, weight, sum, mean and extrema
* **Pixels and fractions** Use controlledburn for fractional spans
* **Preparation** Generate cell to block read plan
* **Parallelism** Python worker pool, R path differs
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL windows, VRT and grouped cells · **Remote** VSI ranges and remote mosaics
* **Install** Source install plus Python GDAL and coverage package
* **Comparison** Charge planning and reads, with the CPU budget as maximum workers. Only the Python execution path here.

### [controlledburn](https://github.com/hypertidy/controlledburn) · A C D · Study

[Source](https://github.com/hypertidy/controlledburn/blob/52cd376647bf2b93b79b9b29c5438f106267af4e/DESCRIPTION) · [development 52cd37664](https://github.com/hypertidy/controlledburn/tree/52cd376647bf2b93b79b9b29c5438f106267af4e) · 2026-11-24 · Activity in 2026

**Release** [0.3.2](https://github.com/cran/controlledburn/blob/9165b40a922c856896fe20ecca0e6d595e9ba0cc/DESCRIPTION) · **License** Apache-2.0 · **Implementation** R and C++

* **Statistics** Sparse rows, spans and boundary weights, reducible to zonal summaries
* **Pixels and fractions** Exactextract-derived analytical fractions or binary approximate mode
* **Preparation** Produce a burn before extracting values
* **Parallelism** Compiled burn and caller reduction
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Polygon coordinates, grid specification and raster supplied separately · **Remote** Caller supplies data
* **Install** R with compiled package
* **Comparison** Compare sum via prefix lookups on span endpoints. Includes raster and geometry reads and R reduction. Mainline DESCRIPTION is 0.3.2.9000.

### [controlledburn-rs](https://github.com/hypertidy/controlledburn-rs) · A D · Study

[Source](https://github.com/hypertidy/controlledburn-rs/tree/0276d3dd408cf7fdd0e3bf437277e036877f6a9a) · [development 0276d3dd4](https://github.com/hypertidy/controlledburn-rs/tree/0276d3dd408cf7fdd0e3bf437277e036877f6a9a) · 2026-12-19 · Activity in 2026

**Release** [0.3.3](https://crates.io/crates/controlledburn/0.3.3) · **License** Apache-2.0 · **Implementation** Rust, bindings

* **Statistics** Sparse runs and weights, caller reduction
* **Pixels and fractions** Analytical fractional boundaries
* **Preparation** Reusable sparse burn
* **Parallelism** Parallel burn entry point
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Geometry and grid, caller sample buffers · **Remote** Caller supplies data
* **Install** Cargo or Python binding
* **Comparison** Both 0.3.2 and 0.3.3 in the same window and sum adapter, plus an R binding using its own 0.3.1 lock. A burn does not itself produce a raster statistic.

### [burnscars](https://github.com/earth-mover/burnscars) · A C D · Study

[Source](https://github.com/earth-mover/burnscars/tree/5861c8dfb5e611dbf5a8b5bc50f0e6f2736b48b5) · [development 5861c8dfb](https://github.com/earth-mover/burnscars/tree/5861c8dfb5e611dbf5a8b5bc50f0e6f2736b48b5) · 2026-12-01 · Activity in 2026

**Release** [v0.2.2](https://github.com/earth-mover/burnscars/releases/tag/v0.2.2) · **License** Apache-2.0 · **Implementation** Rust

* **Statistics** Coverage spans, caller-defined accumulation
* **Pixels and fractions** Fraction, center and touched rules
* **Preparation** Reusable burns
* **Parallelism** Parallel across zones in this adapter
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Geometry, grid and sample arrays · **Remote** Caller supplies data
* **Install** Cargo
* **Comparison** Common file reader, parallel wrapper and weighted sum. Measures an integration, without implying a standalone end-user utility.

### [exactcover](https://github.com/moradology/exactcover) · A D · Study

[Source](https://github.com/moradology/exactcover/blob/933830ab8d88288363e89501ec29e8b6dbf7f38a/benchmarks/zonal/README.md) · [development 933830ab8](https://github.com/moradology/exactcover/tree/933830ab8d88288363e89501ec29e8b6dbf7f38a) · 2026-12-21 · Activity in 2026

**Release** [v0.3.4](https://github.com/moradology/exactcover/releases/tag/v0.3.4) · **License** MIT · **Implementation** Rust

* **Statistics** Coverage, area weighting, band stats, histograms and zonal aggregation
* **Pixels and fractions** Analytical subpixel coverage, optional authalic areas
* **Preparation** Standalone coverage or cached polygon masks
* **Parallelism** Independent zones in the adapter
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Native geometry and array windows · **Remote** Caller supplies data
* **Install** Rust crate, unrelated to the Python package named exactcover
* **Comparison** Planar kernel plus common reader and sum. Compare to the separate end-user Cogzilla integration.

### [gridburn](https://github.com/mdsumner/gridburn) · A D · Study

[Source](https://github.com/mdsumner/gridburn/blob/8582d2341d2989f2676f412b676be168dfd3fb2c/DESCRIPTION) · [development 8582d2341](https://github.com/mdsumner/gridburn/tree/8582d2341d2989f2676f412b676be168dfd3fb2c) · 2026-02-12 · Activity in 2026

**Release** Source 0.1.0, stable status unverified · **License** Apache-2.0-or-later · **Implementation** R and C++

* **Statistics** Sparse coverage weights and interior runs
* **Pixels and fractions** Exactextract-based intersection
* **Preparation** Build burn and apply a reducer
* **Parallelism** Compiled code, caller-level parallelism
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Vector polygons and grid definition · **Remote** Caller supplies data
* **Install** R source and compatible libgeos
* **Comparison** Share a prefix reducer with controlledburn to avoid timing extraction of every pixel through R.

### [cbr](https://github.com/mdsumner/cbr) · A D · Study

[Source](https://github.com/mdsumner/cbr/blob/daacf121dfd84179838229b9bb172c76f14fc972/DESCRIPTION) · [development daacf121d](https://github.com/mdsumner/cbr/tree/daacf121dfd84179838229b9bb172c76f14fc972) · 2026-11-12 · Activity in 2026

**Release** Source 0.1.0, stable status unverified · **License** Apache-2.0-or-later · **Implementation** R and Rust

* **Statistics** Spans, boundary weight and feature IDs
* **Pixels and fractions** Controlledburn Rust exact fractions
* **Preparation** Burn and sample separately
* **Parallelism** Single thread by default. Tested with the one- or four-CPU budget specified.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Geometry, grid metadata · **Remote** Caller supplies data
* **Install** R, extendr build and Rust
* **Comparison** The [R adapter](burn.R) requests exact coverage on a single grid and uses the same reduction as the two other R burn libraries. Seven [standalone gate checks](data/diagnostic/diag-versions) passed. This binding has its own Rust lock.

### [Summed-area table](https://github.com/numpy/numpy) · A D · Study

[Source](https://github.com/numpy/numpy/tree/fdcb378fee5e3fabda5791a37b7dd5cb9859d9d3) · [development fdcb378fe](https://github.com/numpy/numpy/tree/fdcb378fee5e3fabda5791a37b7dd5cb9859d9d3) · 2026-12-26 · Activity in 2026

**Release** [2.5.5](https://pypi.org/project/numpy/2.5.5/) · **License** BSD-3-Clause · **Implementation** Python and NumPy

* **Statistics** Rectangle sums
* **Pixels and fractions** Bilinear interpolation of a continuous cumulative integral, exact for axis-aligned boxes with constant cells
* **Preparation** Two-axis prefix image per raster
* **Parallelism** Vectorized corner lookups
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** One regular band and rectangles · **Remote** Local memory map in study
* **Install** NumPy, Rasterio and vector reader
* **Comparison** Purpose-built storage and query control. No evidence for nonrectangular features. The implementation is in this study, not a NumPy product.

### [Boundary integral](https://github.com/numpy/numpy) · A D · Study

[Source](https://github.com/numpy/numpy/tree/fdcb378fee5e3fabda5791a37b7dd5cb9859d9d3) · [development fdcb378fe](https://github.com/numpy/numpy/tree/fdcb378fee5e3fabda5791a37b7dd5cb9859d9d3) · 2026-12-26 · Activity in 2026

**Release** [2.5.5](https://pypi.org/project/numpy/2.5.5/) · **License** BSD-3-Clause · **Implementation** Python and NumPy

* **Statistics** Weighted sums
* **Pixels and fractions** Piecewise integration of row prefixes along polygon edges
* **Preparation** Build prefixes per call or map a stored array
* **Parallelism** Vectorized segment evaluation on CPU
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Regular grids, straight polygon edges and holes · **Remote** Local memory map in study
* **Install** NumPy, Shapely, Rasterio and vector reader
* **Comparison** Experimental independent sum control, including its own prefix preparation. Check cancellation and complex boundaries before extrapolating.

### [Sustainscapes fractional clipping](https://github.com/Sustainscapes/Fractional-Raster-Vector-Clipping-Operator-for-Multiscale-Spatial-Analysis) · A D · Study

[Source](https://github.com/Sustainscapes/Fractional-Raster-Vector-Clipping-Operator-for-Multiscale-Spatial-Analysis/blob/086f066738d78bb2f4b12ac974213b2978b67af6/Code/fractional_Raster_Vector_clip_Function.sql) · [development 086f06673](https://github.com/Sustainscapes/Fractional-Raster-Vector-Clipping-Operator-for-Multiscale-Spatial-Analysis/tree/086f066738d78bb2f4b12ac974213b2978b67af6) · 2026-06-26 · Activity in 2026

**Release** No stable release verified · **License** License unverified · **Implementation** PL/pgSQL

* **Statistics** Two-band clip and threshold. Caller aggregates.
* **Pixels and fractions** Boundary intersections and interior mask
* **Preparation** PostGIS raster ingestion, clipping and weight band
* **Parallelism** Function declared parallel safe. Execution plan dependent.
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** PostGIS Raster and geometry · **Remote** Database access
* **Install** Load supplied PostgreSQL function
* **Comparison** Tested the published two-band operator on six analytic rectangles. Three lost edge contributions. See the [control](data/definitions/clip.json). Native PostGIS fractions passed all six.

## Interfaces, delegates and approximation

### [QGIS Weighted Zonal Statistics](https://github.com/ffilipponi/QGIS_Weighted_Zonal_Statistics) · A · Related

[Source](https://github.com/ffilipponi/QGIS_Weighted_Zonal_Statistics/tree/72cdde4aa5261f1749cdbe349754798d9bf040ae) · [development 72cdde4aa](https://github.com/ffilipponi/QGIS_Weighted_Zonal_Statistics/tree/72cdde4aa5261f1749cdbe349754798d9bf040ae) · 2025-02-05 · No 2026 commit seen

**Release** No stable release verified · **License** GPL-3.0 · **Implementation** R processing script

* **Statistics** Selected exactextractr summaries
* **Pixels and fractions** Exactextractr coverage
* **Preparation** No mandatory index
* **Parallelism** Backend and job-level
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** QGIS and terra inputs · **Remote** Provider dependent
* **Install** QGIS, Processing R, terra and exactextractr
* **Comparison** Convenience layer. Native R cost is measured, QGIS startup and transfer are untested.

### [QGIS Zonal ExactExtract](https://github.com/JakubCha/exactextract_qgis) · A · Related

[Source](https://github.com/JakubCha/exactextract_qgis/tree/4986a47bebdb57983f8282da8f28f5f7e3079ef5) · [development 4986a47be](https://github.com/JakubCha/exactextract_qgis/tree/4986a47bebdb57983f8282da8f28f5f7e3079ef5) · 2024-10-09 · No 2026 commit seen

**Release** [v0.6](https://github.com/JakubCha/exactextract_qgis/releases/tag/v0.6) · **License** GPL-3.0 · **Implementation** Python plugin

* **Statistics** Selected exactextract summaries
* **Pixels and fractions** Exactextract fractions
* **Preparation** No mandatory index
* **Parallelism** Depends on linked library
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** QGIS raster and vector layers · **Remote** Provider dependent
* **Install** QGIS plugin and exactextract
* **Comparison** Same kernel as Python library. GUI overhead and provider conversions untested.

### [Exact Extract Zonal for QGIS 4](https://github.com/hugopl1991/QGIS_Plugin_ExactExtract) · A · Related

[Source](https://github.com/hugopl1991/QGIS_Plugin_ExactExtract/tree/bf9b598ef8ac4acf5422c480462826a069ffb257) · [development bf9b598ef](https://github.com/hugopl1991/QGIS_Plugin_ExactExtract/tree/bf9b598ef8ac4acf5422c480462826a069ffb257) · 2026-12-23 · Activity in 2026

**Release** [v1.1.1](https://github.com/hugopl1991/QGIS_Plugin_ExactExtract/releases/tag/v1.1.1) · **License** GPL-3.0 · **Implementation** Python plugin

* **Statistics** Raster summaries by polygon
* **Pixels and fractions** Exactextract fractions
* **Preparation** No mandatory index
* **Parallelism** Backend dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** QGIS raster and polygons · **Remote** Provider dependent
* **Install** Compatible QGIS plugin build
* **Comparison** More recent wrapper, separate from the built-in center and fallback algorithm. No measured plugin overhead.

### [cogsieve](https://github.com/ahotimski00/cogsieve) · A · Related

[Source](https://github.com/ahotimski00/cogsieve/blob/3b9b48286dc202487ed81a3a796d1410390716b1/pyproject.toml) · [development 3b9b48286](https://github.com/ahotimski00/cogsieve/tree/3b9b48286dc202487ed81a3a796d1410390716b1) · 2026-12-26 · Activity in 2026

**Release** Source 0.1.0, stable status unverified · **License** MIT · **Implementation** Python

* **Statistics** Class fractions and threshold screening
* **Pixels and fractions** Exactextract class coverage
* **Preparation** No mandatory index
* **Parallelism** Window batching and caller parallelism
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Categorical COG, GeoDataFrame · **Remote** HTTP ranges
* **Install** Python and geospatial wheels
* **Comparison** Category screening is a different result. Its reference implementation delegates coverage to the measured C++ family.

### [raster](https://github.com/cran/raster) · A B C · Study

[Source](https://github.com/cran/raster/tree/3f64977b51a3b7c565f1309a462cb35f66daeafe) · [development 3f64977b5](https://github.com/cran/raster/tree/3f64977b51a3b7c565f1309a462cb35f66daeafe) · 2025-03-28 · No 2026 commit seen

**Release** [3.6-32](https://github.com/cran/raster/blob/3f64977b51a3b7c565f1309a462cb35f66daeafe/DESCRIPTION) · **License** GPL-3.0-or-later · **Implementation** R and compiled dependencies

* **Statistics** Extraction and summary functions with mode-specific weight constraints
* **Pixels and fractions** Binary, subgrid weights or delegated exactextractr
* **Preparation** Optional parallel cluster
* **Parallelism** Cluster dispatch per polygon group
* **GPU or distributed** R cluster option
* **Inputs** RasterLayer, RasterStack and SpatialPolygons · **Remote** Through backing reader
* **Install** R raster, exactextractr for exact path
* **Comparison** Legacy exactextractr path with normalization and the small-polygon fallback disabled. Test raw fractions on decoded rasters for 3 km, 30 km and road zones. CRAN mirror activity only.

### [stars and sf](https://github.com/r-spatial/stars) · A C · Study

[Source](https://github.com/r-spatial/stars/blob/e53f35696841c3730969c5fbdb18ea46e72f1279/R/aggregate.R) · [development e53f35696](https://github.com/r-spatial/stars/tree/e53f35696841c3730969c5fbdb18ea46e72f1279) · 2026-12-10 · Activity in 2026

**Release** [0.7-4](https://github.com/cran/stars/blob/2617f3d5f412e4c36383b434fabefb837391b982/DESCRIPTION) · **License** Apache-2.0 · **Implementation** R with sf, GDAL and GEOS

* **Statistics** User aggregation, extraction and data cubes
* **Pixels and fractions** Rasterization or spatial predicates, exact mode uses exactextractr coverage fractions
* **Preparation** May build a spatial or coverage mapping
* **Parallelism** Proxy reads and caller-level jobs
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL, NetCDF, sf and stars objects · **Remote** GDAL and NetCDF provider dependent
* **Install** R stars and sf, recent GEOS and GDAL
* **Comparison** Development 0.7-5. Use exact aggregation with sum on the decoded 3 km, 30 km and road-zone inputs. The dense pixel-by-zone coverage matrix precludes a full H3 run on this host.

### [zonal for R](https://github.com/mikejohnson51/zonal) · A D · Study

[Source](https://github.com/mikejohnson51/zonal/blob/8d932f3d419489f90e7ab6c6afa085791324dc46/DESCRIPTION) · [development 8d932f3d4](https://github.com/mikejohnson51/zonal/tree/8d932f3d419489f90e7ab6c6afa085791324dc46) · 2024-12-06 · No 2026 commit seen

**Release** Source 0.1.1, stable status unverified · **License** MIT · **Implementation** R

* **Statistics** Means, sums, distributions and weighted functions
* **Pixels and fractions** Delegates to exactextractr
* **Preparation** Optional reusable weighting grids
* **Parallelism** Across files or time by caller
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Gridded time series, polygons and R readers · **Remote** Backing reader dependent
* **Install** R source and geospatial dependencies
* **Comparison** Exercised weight_grid and zone_by_weights on the same four original files, with exactextractr, GeoHalo and Skarve controls. Requires a fixed grid. Missing sums are acceptable only on independently empty support.

### [xvec](https://github.com/xarray-contrib/xvec) · A C · Study

[Source](https://github.com/xarray-contrib/xvec/blob/7bc89b7219e51a496a6695313727e8dbb1162652/xvec/zonal.py) · [development 7bc89b721](https://github.com/xarray-contrib/xvec/tree/7bc89b7219e51a496a6695313727e8dbb1162652) · 2026-12-03 · Activity in 2026

**Release** [0.5.2](https://pypi.org/project/xvec/0.5.2/) · **License** MIT · **Implementation** Python

* **Statistics** Per-vector xr reductions, delegated named statistics
* **Pixels and fractions** Rasterize, iterate or exactextract mode
* **Preparation** Array I/O and alignment
* **Parallelism** Backend or caller parallelism
* **GPU or distributed** Dask use depends on chosen method
* **Inputs** xarray, geometry coordinates, vector cubes · **Remote** Via xarray loaders
* **Install** Python xvec and method-specific extras
* **Comparison** Exactextract method on decoded xarray data, both traversal strategies. Results include conversion to the labeled output. Binary aggregation and distributed execution remain unmeasured.

### [rasterix](https://github.com/xarray-contrib/rasterix) · A C E · Study

[Source](https://github.com/xarray-contrib/rasterix/tree/0af186d0d12dfb13b0012a7f228dec5b307c3a04) · [development 0af186d0d](https://github.com/xarray-contrib/rasterix/tree/0af186d0d12dfb13b0012a7f228dec5b307c3a04) · 2026-10-27 · Activity in 2026

**Release** [0.3.0](https://pypi.org/project/rasterix/0.3.0/) · **License** Apache-2.0 · **Implementation** Python

* **Statistics** Rasterization or mask, then user aggregation
* **Pixels and fractions** Exactextract or rasterization backend including Rasterio and rusterize
* **Preparation** Construct burn or weights
* **Parallelism** Chunked computation
* **GPU or distributed** Dask-aware wrappers
* **Inputs** xarray and vector coordinates · **Remote** Via xarray loaders
* **Install** Python package and selected backend
* **Comparison** Sparse exactextract coverage on decoded xarray data, both traversals, with a timed NumPy weighted sum. Distributed scheduling and cached weights are outside this test.

### [regionmask](https://github.com/regionmask/regionmask) · B C · Study

[Source](https://github.com/regionmask/regionmask/tree/eedf05269e60e788b7c6a4b0aa15e826600904a6) · [development eedf05269](https://github.com/regionmask/regionmask/tree/eedf05269e60e788b7c6a4b0aa15e826600904a6) · 2026-12-14 · Activity in 2026

**Release** [v0.13.0](https://github.com/regionmask/regionmask/releases/tag/v0.13.0) · **License** MIT · **Implementation** Python

* **Statistics** Region masks, then weighted totals or means
* **Pixels and fractions** Center or 10 by 10 subcell fractional approximation on regular latitude and longitude
* **Preparation** Build mask per fixed grid and regions
* **Parallelism** Vectorized masks, extra dimensions via host array libraries
* **GPU or distributed** Compatible with downstream Dask reductions
* **Inputs** NumPy, xarray and region geometry · **Remote** Via xarray loaders
* **Install** Python regionmask, Shapely and Rasterio
* **Comparison** Error versus exact sum for circles. A mask per zone per grid can be costly at high resolution.

### [rio-tiler](https://github.com/cogeotiff/rio-tiler) · B C · Study

[Source](https://github.com/cogeotiff/rio-tiler/blob/2660e5e3d9272afd5a975d8be4c47f57832a0616/rio_tiler/models.py) · [development 2660e5e3d](https://github.com/cogeotiff/rio-tiler/tree/2660e5e3d9272afd5a975d8be4c47f57832a0616) · 2026-12-17 · Activity in 2026

**Release** [9.6.1](https://pypi.org/project/rio-tiler/9.6.1/) · **License** BSD-3-Clause · **Implementation** Python, Rasterio and NumPy

* **Statistics** Feature statistics, percentiles and histograms
* **Pixels and fractions** Mask or coverage rasterized on a finer grid, default scale ten
* **Preparation** Window plus optional supersampling
* **Parallelism** Concurrent readers and CPU array operations
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Rasterio sources, COG and STAC · **Remote** HTTP ranges and object stores
* **Install** Python rio-tiler
* **Comparison** Evaluate coverage estimates at native input resolution. A subpixel count is approximate even when a particular total passes tolerance.

### [TiTiler](https://github.com/developmentseed/titiler) · B C · Related

[Source](https://github.com/developmentseed/titiler/tree/381a120b74cb07c7495b4ae2c53b11d1f67e0619) · [development 381a120b7](https://github.com/developmentseed/titiler/tree/381a120b74cb07c7495b4ae2c53b11d1f67e0619) · 2026-12-21 · Activity in 2026

**Release** [2.5.1](https://github.com/developmentseed/titiler/releases/tag/2.5.1) · **License** MIT · **Implementation** Python and FastAPI

* **Statistics** Raster and feature statistics, distributions
* **Pixels and fractions** rio-tiler mask or sampled coverage depending on endpoint
* **Preparation** Deploy service, optional caching
* **Parallelism** Asynchronous service with worker processes
* **GPU or distributed** External replicas, backend CPU
* **Inputs** COG, STAC and mosaics · **Remote** HTTP and cloud-native access
* **Install** Install application and serve endpoints
* **Comparison** A full-resolution endpoint with matched response contract would be needed. Sampling and default size limits require checks. No independent server timing.

### [xagg](https://github.com/ks905383/xagg) · A D · Study

[Source](https://github.com/ks905383/xagg/tree/e49929d9a3aa77346b7b51f8bedbd7c0eaa19e20) · [development e49929d9a](https://github.com/ks905383/xagg/tree/e49929d9a3aa77346b7b51f8bedbd7c0eaa19e20) · 2025-04-08 · No 2026 commit seen

**Release** [0.3.3.1](https://pypi.org/project/xagg/0.3.3.1/) · **License** GPL-3.0 · **Implementation** Python

* **Statistics** Area-weighted aggregation and auxiliary weights
* **Pixels and fractions** Vector intersections with relative physical overlap areas
* **Preparation** Reusable overlap weight map
* **Parallelism** Backend and array dependent
* **GPU or distributed** Dask support depends on operation
* **Inputs** xarray and GeoPandas · **Remote** Via xarray loaders
* **Install** Install xagg and spatial dependencies
* **Comparison** Checked three reduction modes against 300 independent weather means each. All match the projected-corner area model in EPSG:6931 here. No speed comparison to a planar sum.

### [xESMF SpatialAverager](https://github.com/pangeo-data/xESMF) · A D E · Study

[Source](https://github.com/pangeo-data/xESMF/tree/e79e5ced2d9702fb94540ae10529f2f66be16dc2) · [development e79e5ced2](https://github.com/pangeo-data/xESMF/tree/e79e5ced2d9702fb94540ae10529f2f66be16dc2) · 2026-12-21 · Activity in 2026

**Release** [0.9.2](https://pypi.org/project/xesmf/0.9.2/) · **License** MIT · **Implementation** Python and ESMF

* **Statistics** Conservative regional means and sparse regridding
* **Pixels and fractions** Conservative spherical overlap, subject to cell and polygon representation
* **Preparation** Generate and optionally save sparse weights
* **Parallelism** Apply sparse weights across array dimensions
* **GPU or distributed** Dask and underlying ESMF capabilities vary by call
* **Inputs** xarray bounds, structured grids and polygons · **Remote** Via dataset loader
* **Install** Conda packages with ESMPy and ESMF
* **Comparison** Checked 300 weather means with explicit corners. Results agree within 0.000002 K with a great-circle model on the sphere. No speed comparison to a planar sum.

## Raster masks and array reductions

### [rasterstats](https://github.com/perrygeo/python-rasterstats) · C · Study

[Source](https://github.com/perrygeo/python-rasterstats/tree/18c9f7f483ccaa3753c39f276b8cb777580afbcd) · [development 18c9f7f48](https://github.com/perrygeo/python-rasterstats/tree/18c9f7f483ccaa3753c39f276b8cb777580afbcd) · 2026-12-09 · Activity in 2026

**Release** [0.23.0](https://pypi.org/project/rasterstats/0.23.0/) · **License** BSD-3-Clause · **Implementation** Python

* **Statistics** Sums, ranges, counts, percentiles, categories and custom statistics
* **Pixels and fractions** Pixel center or all touched, binary
* **Preparation** No mandatory index
* **Parallelism** Per-feature loop, embarrassingly parallel across jobs
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Rasterio files or arrays, feature collections · **Remote** Underlying Rasterio reader
* **Install** Python rasterstats and dependencies
* **Comparison** Two binary definitions. Per-feature windowing is valuable for sparse reads, but no partial-cell weights in this API.

### [Rasterio masks](https://github.com/rasterio/rasterio) · C · Study

[Source](https://github.com/rasterio/rasterio/tree/77cdb4a893fe3ced6ea2f3400d371c80ec0e18f2) · [development 77cdb4a89](https://github.com/rasterio/rasterio/tree/77cdb4a893fe3ced6ea2f3400d371c80ec0e18f2) · 2026-12-22 · Activity in 2026

**Release** [1.5.2](https://pypi.org/project/rasterio/1.5.2/) · **License** BSD-3-Clause · **Implementation** Python, Cython and GDAL

* **Statistics** Mask or rasterization followed by any array reducer
* **Pixels and fractions** GDAL center or all touched
* **Preparation** No mandatory index
* **Parallelism** Can schedule windows or use decoder threads
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL rasters, Python shapes and arrays · **Remote** VSI, HTTP, cloud sessions
* **Install** Rasterio wheel and NumPy
* **Comparison** Per-geometry crop and sum, plus a shared rasterized label recipe on center-compatible zones. No universal thread policy.

### [NumPy bincount](https://github.com/numpy/numpy) · C D · Study

[Source](https://github.com/numpy/numpy/tree/fdcb378fee5e3fabda5791a37b7dd5cb9859d9d3) · [development fdcb378fe](https://github.com/numpy/numpy/tree/fdcb378fee5e3fabda5791a37b7dd5cb9859d9d3) · 2026-12-26 · Activity in 2026

**Release** [2.5.5](https://pypi.org/project/numpy/2.5.5/) · **License** BSD-3-Clause · **Implementation** Python and C

* **Statistics** Weighted sums and counts by integer ID
* **Pixels and fractions** One label per cell, rule determined when making labels
* **Preparation** Rasterize IDs or load label raster
* **Parallelism** Vectorized CPU kernels
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Arrays from any caller · **Remote** Caller supplies data
* **Install** NumPy, Rasterio for file study
* **Comparison** Include the burn inside one path. Price a saved label image separately. Single labels lose shared pixels under overlaps.

### [xarray-spatial](https://github.com/xarray-contrib/xarray-spatial) · C D E · Study

[Source](https://github.com/xarray-contrib/xarray-spatial/blob/48b4637ea8ee93e2413af533649f063651750d7e/xrspatial/zonal.py) · [development 48b4637ea](https://github.com/xarray-contrib/xarray-spatial/tree/48b4637ea8ee93e2413af533649f063651750d7e) · 2026-12-08 · Activity in 2026

**Release** [0.10.20](https://pypi.org/project/xarray-spatial/0.10.20/) · **License** MIT · **Implementation** Python, Numba and optional CuPy

* **Statistics** Statistics by zone, categorical summaries and cross tabs
* **Pixels and fractions** Aligned raster zone IDs, no automatic fractional geometry
* **Preparation** Rasterize zones first
* **Parallelism** Backend-dependent JIT or tasks
* **GPU or distributed** CPU, CuPy and Dask support differ by method
* **Inputs** xarray and matching zone grid · **Remote** Via array backend
* **Install** Python xarray-spatial, Numba or appropriate GPU stack
* **Comparison** CPU zonal.stats on validated center labels. Warm-up pays compilation outside measured calls. GPU path untested.

### [xarray GroupBy](https://github.com/pydata/xarray) · C D E · Study

[Source](https://github.com/pydata/xarray/tree/b4210c3c05f832360afe696a587a1d72453e70de) · [development b4210c3c0](https://github.com/pydata/xarray/tree/b4210c3c05f832360afe696a587a1d72453e70de) · 2026-12-24 · Activity in 2026

**Release** [2026.12.0](https://pypi.org/project/xarray/2026.12.0/) · **License** Apache-2.0 · **Implementation** Python

* **Statistics** Labeled reductions and weighted sums or means
* **Pixels and fractions** Labeled zones or user-defined weights
* **Preparation** Prepare labels or weights
* **Parallelism** Chunked reduction or eager NumPy
* **GPU or distributed** Dask and supported array backends
* **Inputs** NetCDF, Zarr, DataArray and Dataset · **Remote** Backend including fsspec
* **Install** Python xarray with selected I/O backend
* **Comparison** Matched labels via flox. User-defined coverage generation has a separate cost.

### [flox](https://github.com/xarray-contrib/flox) · C D E · Study

[Source](https://github.com/xarray-contrib/flox/blob/d2857f323a3f5b7c737b34e8cfc09492cc9ef2bf/docs/source/user-stories/large-zonal-stats.ipynb) · [development d2857f323](https://github.com/xarray-contrib/flox/tree/d2857f323a3f5b7c737b34e8cfc09492cc9ef2bf) · 2026-07-28 · Activity in 2026

**Release** [0.11.2](https://pypi.org/project/flox/0.11.2/) · **License** Apache-2.0 · **Implementation** Python with array kernels

* **Statistics** Grouped sums, moments, extrema and other reductions
* **Pixels and fractions** Group keys supplied as arrays
* **Preparation** Aligned ID array
* **Parallelism** Map reduce, cohorts and blockwise strategies
* **GPU or distributed** Dask, local or distributed
* **Inputs** NumPy, Dask and xarray · **Remote** Through upstream reader
* **Install** Python flox and numerics dependencies
* **Comparison** Eager and local multithreaded Dask on the same labels. Distributed shuffling remains unpriced.

### [Dask Array](https://github.com/dask/dask) · C D E · Study

[Source](https://github.com/dask/dask/tree/b1e40047e49b0153ed2273a0614e5d418879ed50) · [development b1e40047e](https://github.com/dask/dask/tree/b1e40047e49b0153ed2273a0614e5d418879ed50) · 2026-12-12 · Activity in 2026

**Release** [2026.11.0](https://pypi.org/project/dask/2026.11.0/) · **License** BSD-3-Clause · **Implementation** Python

* **Statistics** Task graph for grouped or weighted reductions
* **Pixels and fractions** Entirely defined by mask or coverage upstream
* **Preparation** Build chunk graph and zone representation
* **Parallelism** Local threads or processes
* **GPU or distributed** Distributed scheduler and compatible GPU arrays
* **Inputs** Chunked arrays, Zarr and xarray · **Remote** Object stores via fsspec
* **Install** Dask and backend, distributed environment for a cluster
* **Comparison** Local flox path under the same CPU allocation. A scheduling runtime has no independent polygon rule.

### [rioxarray](https://github.com/vylor/rioxarray) · C · Related

[Source](https://github.com/vylor/rioxarray/tree/8307754a29f1fcc70916ad68ee17c63d37920c3c) · [development 8307754a2](https://github.com/vylor/rioxarray/tree/8307754a29f1fcc70916ad68ee17c63d37920c3c) · 2026-12-23 · Activity in 2026

**Release** [0.25.3](https://pypi.org/project/rioxarray/0.25.3/) · **License** Apache-2.0 · **Implementation** Python

* **Statistics** Clip and reduce through xarray
* **Pixels and fractions** Rasterio mask, center or all touched
* **Preparation** Attach CRS and transform
* **Parallelism** Backend and Dask-dependent
* **GPU or distributed** Dask for supported operations
* **Inputs** GeoTIFF and xarray grids · **Remote** GDAL access via Rasterio
* **Install** Install compatible xarray and Rasterio
* **Comparison** Same masking primitive already tested. Lazy clipping, chunking and CRS handling can change performance.

### [fasterize](https://github.com/hypertidy/fasterize) · C · Related

[Source](https://github.com/hypertidy/fasterize/tree/9fe716ece68eb989317c70f3f46550ee08e1f872) · [development 9fe716ece](https://github.com/hypertidy/fasterize/tree/9fe716ece68eb989317c70f3f46550ee08e1f872) · 2026-12-19 · Activity in 2026

**Release** [2.0.0](https://github.com/cran/fasterize/blob/5e6e1338f3f5f1d312dab1aa97594369411063ba/DESCRIPTION) · **License** MIT · **Implementation** R and C++

* **Statistics** Burn polygon values or IDs, combine overlaps with reducers
* **Pixels and fractions** Binary polygon scan conversion. No fractional weights.
* **Preparation** Burn first, reduce cell groups separately
* **Parallelism** Native scanlines
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** R polygon and raster grid objects · **Remote** Caller supplies data
* **Install** R fasterize
* **Comparison** Alternative label creation. A full workflow needs a separate image reduction. Tested label costs do not measure this implementation.

### [PyGeoprocessing](https://github.com/natcap/pygeoprocessing) · C · Distinct

[Source](https://github.com/natcap/pygeoprocessing/blob/25e6f1eec415eb0f8cb144b6ea03f84971b1d0b4/LICENSE.txt) · [development 25e6f1eec](https://github.com/natcap/pygeoprocessing/tree/25e6f1eec415eb0f8cb144b6ea03f84971b1d0b4) · 2026-12-15 · Activity in 2026

**Release** [2.4.12](https://pypi.org/project/pygeoprocessing/2.4.12/) · **License** BSD-3-Clause terms · **Implementation** Python, Cython and GDAL

* **Statistics** Sum, count, minimum, maximum, NoData counts and optional values
* **Pixels and fractions** Rasterized disjoint sets with a special path for small polygons
* **Preparation** Temporary clipping and labels
* **Parallelism** Can partition nonoverlapping zones
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL rasters and vector files · **Remote** VSI subject to local scratch
* **Install** Python, GDAL and compiled dependencies
* **Comparison** Fallback for polygons without selected cells matters on sparse boxes. Validate independently before comparing with a pure center rule.

### [GeoRasterTools](https://github.com/CNES/georastertools) · C · Untested

[Source](https://github.com/CNES/georastertools/blob/40c0677f423e31999d27faf17e0d60be15f47d09/src/eolab/georastertools/processing/stats.py) · [development 40c0677f4](https://github.com/CNES/georastertools/tree/40c0677f423e31999d27faf17e0d60be15f47d09) · 2026-09-02 · Activity in 2026

**Release** [0.8.0](https://pypi.org/project/georastertools/0.8.0/) · **License** Apache-2.0 · **Implementation** Python

* **Statistics** Multiband radiometric and zonal summaries, valid thresholds
* **Pixels and fractions** Rasterized masks, optional area factor does not produce fractional boundaries
* **Preparation** Block masks and optional output files
* **Parallelism** Parallel block processing
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Rasterio imagery, vector layers · **Remote** Via Rasterio where supported
* **Install** Install georastertools and GIS libraries
* **Comparison** Raster bands and dissolved features have their own reporting contract. No verified full-resolution fractional mode.

### [GeoWombat](https://github.com/jgrss/geowombat) · C E · Related

[Source](https://github.com/jgrss/geowombat/tree/932d9a3559c3fc4898bb31bb2aaa784b9e6e5983) · [development 932d9a355](https://github.com/jgrss/geowombat/tree/932d9a3559c3fc4898bb31bb2aaa784b9e6e5983) · 2026-12-04 · Activity in 2026

**Release** [2.5.4](https://pypi.org/project/geowombat/2.5.4/) · **License** MIT · **Implementation** Python, Cython and xarray

* **Statistics** Image sampling, extraction, time series and reductions
* **Pixels and fractions** Rasterio rasterization including all-touched switch
* **Preparation** Requires mask or sampled records
* **Parallelism** Parallel feature jobs and chunks
* **GPU or distributed** Dask-capable stack
* **Inputs** Rasterio sources, xarray and vectors · **Remote** Cloud imagery through readers
* **Install** Python geowombat plus geospatial stack
* **Comparison** Binary kernel shared with Rasterio. Distributed extraction and downstream grouping untested.

### [zones](https://github.com/jgrss/zones) · C · Related

[Source](https://github.com/jgrss/zones/blob/cb6495ab18e49111f31f7c2951d3b1d4abe2bab4/zones/raster_stats.py) · [development cb6495ab1](https://github.com/jgrss/zones/tree/cb6495ab18e49111f31f7c2951d3b1d4abe2bab4) · 2020-11-16 · No 2026 commit seen

**Release** [0.2.5](https://github.com/jgrss/zones/releases/tag/0.2.5) · **License** MIT · **Implementation** Python and Cython

* **Statistics** Point and polygon reduction, common descriptive and NaN-aware statistics
* **Pixels and fractions** Rasterio center mask per geometry
* **Preparation** No mandatory index
* **Parallelism** Per-zone processing
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoTIFF, vector files and data frames · **Remote** Reader dependent
* **Install** Compiled source install and Rasterio
* **Comparison** Center masks, special NoData defaults. Current Python ABI and matching reducers unverified.

### [Remotior Sensus](https://github.com/semiautomaticgit/remotior_sensus) · C · Untested

[Source](https://github.com/semiautomaticgit/remotior_sensus/blob/58175e138a0a044676123241377fde54b9bfdbf3/src/remotior_sensus/tools/raster_zonal_stats.py) · [development 58175e138](https://github.com/semiautomaticgit/remotior_sensus/tree/58175e138a0a044676123241377fde54b9bfdbf3) · 2026-10-07 · Activity in 2026

**Release** [0.8.0](https://pypi.org/project/remotior-sensus/0.8.0/) · **License** GPL-3.0-or-later · **Implementation** Python and GDAL

* **Statistics** Selectable summaries over vector or raster references
* **Pixels and fractions** Rasterized polygon or zones by label. Precise boundary behavior unverified.
* **Preparation** Session and temporary products
* **Parallelism** Multiprocessing by raster sections
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL files and band sets · **Remote** Input-provider dependent
* **Install** Python package plus GDAL
* **Comparison** Processing pipeline requires an independent check of pixel rule, outputs and process budgets.

### [NC Zonal Statistics Extractor](https://github.com/A6-cloud/nc-zonal-extractor) · C · Related

[Source](https://github.com/A6-cloud/nc-zonal-extractor/blob/6abc386f14ea41eb720f8ec01ddcf82647905301/nc_to_zonal_stats.py) · [development 6abc386f1](https://github.com/A6-cloud/nc-zonal-extractor/tree/6abc386f14ea41eb720f8ec01ddcf82647905301) · 2026-07-29 · Activity in 2026

**Release** No stable release verified · **License** MIT · **Implementation** Python

* **Statistics** Sum, median, mean and land use masking
* **Pixels and fractions** rasterstats binary method
* **Preparation** NetCDF slicing, optional land-use mask
* **Parallelism** Batch jobs, actual concurrency depends on config
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** NetCDF, GeoTIFF and boundaries · **Remote** Local workflow
* **Install** Script with Python geospatial dependencies
* **Comparison** Application using rasterstats. Conversion and CSV generation are additional work.

### [Pixel Driller](https://github.com/cibolabs/pixeldriller) · C · Distinct

[Source](https://github.com/cibolabs/pixeldriller/blob/61be796968ae53a48d66cca463c98023ec93f4b7/pixdrill/drillstats.py) · [development 61be79696](https://github.com/cibolabs/pixeldriller/tree/61be796968ae53a48d66cca463c98023ec93f4b7) · 2023-11-03 · No 2026 commit seen

**Release** [v0.2.1](https://github.com/cibolabs/pixeldriller/releases/tag/v0.2.1) · **License** GPL-3.0-or-later · **Implementation** Python

* **Statistics** Buffered site summaries such as mean by date
* **Pixels and fractions** Masked sampled arrays, exact edge rule unverified
* **Preparation** Spatial and temporal STAC selection
* **Parallelism** Workload dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** STAC assets and buffered points · **Remote** Catalog and remote scenes
* **Install** Python pixeldriller and data access
* **Comparison** Spatiotemporal nearest-scene selection is part of the task. No paired single-grid result.

### [GeoBlaze](https://github.com/GeoTIFF/geoblaze) · C · Untested

[Source](https://github.com/GeoTIFF/geoblaze/tree/8a86b95d2ffe7a50d36c81c831ff85a7b4d3c87e) · [development 8a86b95d2](https://github.com/GeoTIFF/geoblaze/tree/8a86b95d2ffe7a50d36c81c831ff85a7b4d3c87e) · 2024-08-05 · No 2026 commit seen

**Release** [v2.8.0](https://github.com/GeoTIFF/geoblaze/releases/tag/v2.8.0) · **License** MIT · **Implementation** JavaScript

* **Statistics** Sums, descriptive stats and distribution over georaster
* **Pixels and fractions** Scanline inclusion and optional virtual resampling. Exact fractional mode unverified.
* **Preparation** Decode or attach georaster
* **Parallelism** JS runtime, parallelism depends on host
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoRaster, GeoJSON and geometry collections · **Remote** Reader dependent
* **Install** npm geoblaze and georaster
* **Comparison** Browser and Node workflows require validation of the pixel rule, effective resolution and memory before pairing.

## Desktop GIS, Julia and Rust alternatives

### [QGIS QgsZonalStatistics](https://github.com/qgis/QGIS) · C · Study

[Source](https://github.com/qgis/QGIS/blob/5efa25dd9fc906ddb28d8ea76c55f960f1c8505b/src/analysis/vector/qgszonalstatistics.cpp#L362-L374) · [development 5efa25dd9](https://github.com/qgis/QGIS/tree/5efa25dd9fc906ddb28d8ea76c55f960f1c8505b) · 2026-12-24 · Activity in 2026

**Release** [final-4_4_1](https://github.com/qgis/QGIS/releases/tag/final-4_4_1) · **License** GPL-2.0-or-later · **Implementation** C++ and PyQGIS

* **Statistics** Count, sum, mean, median, moments, extrema, majority and variety
* **Pixels and fractions** Center points, switches to precise intersections for at most one valid center. Hybrid.
* **Preparation** No mandatory index
* **Parallelism** Provider and task dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Raster and polygon providers including GDAL and GeoPackage · **Remote** Provider and network stack
* **Install** Install QGIS and matching Python libraries
* **Comparison** Test 3.40.6 and 4.4.1 on a purpose-built hybrid oracle. Do not equate fallback behavior with all-fractional results.

### [Multiband Zonal Stats for QGIS](https://github.com/raymukesh/multiband-zonal-stats) · C D · Untested

[Source](https://github.com/raymukesh/multiband-zonal-stats/blob/3a1d2a3c6c6e088365f4a9796d06117a42aa5a68/engine.py) · [development 3a1d2a3c6](https://github.com/raymukesh/multiband-zonal-stats/tree/3a1d2a3c6c6e088365f4a9796d06117a42aa5a68) · 2026-10-24 · Activity in 2026

**Release** [v0.5.0](https://github.com/raymukesh/multiband-zonal-stats/releases/tag/v0.5.0) · **License** MIT · **Implementation** Python with GDAL and NumPy

* **Statistics** Continuous summaries, class counts and fractions by band
* **Pixels and fractions** Center or all touched, class fractions are pixel frequencies
* **Preparation** Per-window masks, separate passes for overlapping polygons
* **Parallelism** Batch across bands in memory
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** QGIS raster, vector layers and CSV · **Remote** Provider dependent
* **Install** Compatible QGIS processing plugin
* **Comparison** Interesting many-band optimization. Binary masks and tidy long tables differ from the weighted 20-band task. Kernel timings cannot quantify the plugin.

### [GRASS GIS](https://github.com/OSGeo/grass) · C D · Study

[Source](https://github.com/OSGeo/grass/tree/fbabd346aa742838b1ff6a642184fdeb325c2bb1) · [development fbabd346a](https://github.com/OSGeo/grass/tree/fbabd346aa742838b1ff6a642184fdeb325c2bb1) · 2026-12-26 · Activity in 2026

**Release** [8.6.0](https://github.com/OSGeo/grass/releases/tag/8.6.0) · **License** GPL-2.0-or-later · **Implementation** C and Python

* **Statistics** r.univar zonal moments, ranges, sums and optional extended stats. v.rast.stats also available.
* **Pixels and fractions** Category raster, center burn for the study
* **Preparation** Align region, register maps and prepare label raster
* **Parallelism** Module-specific OpenMP and memory modes
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GRASS maps and GDAL import or links · **Remote** Stage or link via GDAL
* **Install** Install GRASS, establish project and region
* **Comparison** Run the command on prepared labels with an explicit execution boundary. An overlapping assignment cannot be represented this way.

### [fasterRaster](https://github.com/cran/fasterRaster) · C D · Related

[Source](https://github.com/cran/fasterRaster/tree/4777e34d78f6f8985440c8f6971135fbd4013820) · [development 4777e34d7](https://github.com/cran/fasterRaster/tree/4777e34d78f6f8985440c8f6971135fbd4013820) · 2026-11-25 · Activity in 2026

**Release** [8.4.1.4](https://github.com/cran/fasterRaster/blob/4777e34d78f6f8985440c8f6971135fbd4013820/DESCRIPTION) · **License** GPL-3.0-or-later · **Implementation** R and GRASS

* **Statistics** Zonal summaries and polygon extraction
* **Pixels and fractions** Backend rasterization or categories with function-specific options
* **Preparation** GRASS session and maps
* **Parallelism** Module-specific
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GRASS-backed objects and imports · **Remote** Through importer
* **Install** R, GRASS and fasterRaster
* **Comparison** GRASS path represented, R wrapper overhead untested. CRAN mirror date only.

### [WhiteboxTools](https://github.com/jblindsay/whitebox-tools) · C D · Study

[Source](https://github.com/jblindsay/whitebox-tools/tree/3d7c73cf562b6c58d2649c37f570e3e9a90322f2) · [development 3d7c73cf5](https://github.com/jblindsay/whitebox-tools/tree/3d7c73cf562b6c58d2649c37f570e3e9a90322f2) · 2026-05-26 · Activity in 2026

**Release** [v2.4.0](https://github.com/jblindsay/whitebox-tools/releases/tag/v2.4.0) · **License** MIT · **Implementation** Rust CLI

* **Statistics** ZonalStatistics including sums, extrema, mean and median
* **Pixels and fractions** Categorical feature grid
* **Preparation** Prepare aligned label raster and compatible image
* **Parallelism** Tool-dependent native workers
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Whitebox and GeoTIFF family, supported encodings vary · **Remote** Local path in this test
* **Install** Compiled core tools or distribution
* **Comparison** Compare label commands. Preserve compressed input problems, lock issue and lossless file variant. No inference for commercial add-ons.

### [Orfeo ToolBox ZonalStatistics](https://github.com/orfeotoolbox/OTB) · C D · Distinct

[Source](https://github.com/orfeotoolbox/OTB/blob/33a93c245f498a06c18ee19c56449e3bc336e115/Modules/Core/Applications/app/otbZonalStatistics.cxx) · [development 33a93c245](https://github.com/orfeotoolbox/OTB/tree/33a93c245f498a06c18ee19c56449e3bc336e115) · 2026-12-14 · Activity in 2026

**Release** [10.0.0 (latest release tag visible in GitHub mirror)](https://github.com/orfeotoolbox/OTB/tree/0225f03677ba67f64fb42f6997d3c406bb37dd8e) · **License** Apache-2.0 · **Implementation** C++ and ITK

* **Statistics** Count, extrema, mean and standard deviation by band
* **Pixels and fractions** Zone label image or rasterized vectors
* **Preparation** Burn labels, optional output vectorization
* **Parallelism** ITK threading and streaming
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Multiband images, vectors and XML or vector results · **Remote** Through image drivers
* **Install** OTB application bundle and compatible ITK
* **Comparison** No requested native weighted sum in reviewed application. Additional area and small-zone rules would need validation.

### [GeoTools ZonalStats](https://github.com/geotools/geotools) · C · Untested

[Source](https://github.com/geotools/geotools/tree/9035060da7251c647150dd6cddba37a441012412) · [development 9035060da](https://github.com/geotools/geotools/tree/9035060da7251c647150dd6cddba37a441012412) · 2026-12-24 · Activity in 2026

**Release** [35.3](https://github.com/geotools/geotools/releases/tag/35.3) · **License** LGPL-2.1 · **Implementation** Java

* **Statistics** Image statistics in polygon regions and classified ranges
* **Pixels and fractions** Raster ROI mask and categories. Edge details depend on implementation.
* **Preparation** Coverage and region preparation
* **Parallelism** Image tiling, JAI and host threads
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GridCoverage2D, vector geometry and image plugins · **Remote** Reader dependent
* **Install** JVM, GeoTools and image modules
* **Comparison** No verified matching fractional mode. ROI semantics and georeferencing must be tested separately from grid intersection libraries.

### [PCRaster](https://github.com/pcraster/pcraster) · C D · Distinct

[Source](https://github.com/pcraster/pcraster/blob/bc57902c2b487c504ca6489653146d8ee8085911/documentation/pcraster_manual/sphinx/op_areatotal.rst) · [development bc57902c2](https://github.com/pcraster/pcraster/tree/bc57902c2b487c504ca6489653146d8ee8085911) · 2026-12-02 · Activity in 2026

**Release** [4.4.3, development 4.5.0](https://github.com/pcraster/pcraster/blob/84f3bdf4df9f4bc63dc5b71f0dada39f0d335f9b/CMakeLists.txt) · **License** GPL-3.0 · **Implementation** C++ and Python

* **Statistics** Area total, average and other local and zonal algebra
* **Pixels and fractions** Categorical area map
* **Preparation** Prepare map and zone labels
* **Parallelism** Operation dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** PCRaster map fields · **Remote** Local workflow
* **Install** PCRaster binary and Python bindings
* **Comparison** Area total returns a field over labels. Extraction of a per-zone table requires more work.

### [Rasters.jl](https://github.com/rafaqz/Rasters.jl) · B C · Study

[Source](https://github.com/rafaqz/Rasters.jl/blob/c7d18731e29d1093d8391153b1855cc4ea03a914/src/methods/coverage.jl) · [development c7d18731e](https://github.com/rafaqz/Rasters.jl/tree/c7d18731e29d1093d8391153b1855cc4ea03a914) · 2026-12-06 · Activity in 2026

**Release** [v0.15.0](https://github.com/rafaqz/Rasters.jl/releases/tag/v0.15.0) · **License** MIT · **Implementation** Julia

* **Statistics** User functions, statistics over zones and coverage arrays
* **Pixels and fractions** Center, touches or inside. Separate coverage operation samples subcells, default scale ten.
* **Preparation** Optional precomputed masks
* **Parallelism** Threaded option and array backend
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoTIFF via ArchGDAL, NetCDF, arrays and GeoInterface geometries · **Remote** Backend dependent
* **Install** Julia, Rasters, ArchGDAL and vector reader
* **Comparison** Julia 1.13.5 public runner with matched binary rules. Its coverage operation is approximate, separate from polygon membership.

### [ArchGDAL.jl](https://github.com/yeesian/ArchGDAL.jl) · C · Related

[Source](https://github.com/yeesian/ArchGDAL.jl/tree/1780ef9427a7927517985c469735b13c44979a27) · [development 1780ef942](https://github.com/yeesian/ArchGDAL.jl/tree/1780ef9427a7927517985c469735b13c44979a27) · 2026-11-06 · Activity in 2026

**Release** [v0.10.12](https://github.com/yeesian/ArchGDAL.jl/releases/tag/v0.10.12) · **License** MIT · **Implementation** Julia bindings and GDAL

* **Statistics** Rasterization, masks, reads and application-specific reducers
* **Pixels and fractions** Driver or calling algorithm determines the weights
* **Preparation** None for reads
* **Parallelism** Depends on GDAL and Julia task model
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL raster and vector · **Remote** VSI
* **Install** Julia package and binary artifacts
* **Comparison** Used for I/O in Rasters.jl. No separate inference for a custom GDAL wrapper.

### [GeometryOps.jl](https://github.com/JuliaGeo/GeometryOps.jl) · A · Related

[Source](https://github.com/JuliaGeo/GeometryOps.jl/tree/bc02c2a18870869e28cc99fec2d840ecd021926c) · [development bc02c2a18](https://github.com/JuliaGeo/GeometryOps.jl/tree/bc02c2a18870869e28cc99fec2d840ecd021926c) · 2026-12-24 · Activity in 2026

**Release** [v0.1.47](https://github.com/JuliaGeo/GeometryOps.jl/releases/tag/v0.1.47) · **License** MIT · **Implementation** Julia

* **Statistics** Polygonal intersection and area, reduction by caller
* **Pixels and fractions** Can construct analytical intersections with cell polygons
* **Preparation** Build cell candidates and reduce
* **Parallelism** Backend and threading option dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoInterface geometries · **Remote** Caller supplies data
* **Install** Julia package with suitable geometry backend
* **Comparison** Potential cell-overlay recipe, no standalone file-to-table zonal call established. Performance unknown.

### [GeoStats.jl](https://github.com/JuliaEarth/GeoStats.jl) · C · Distinct

[Source](https://github.com/JuliaEarth/GeoStats.jl/tree/6888f344223ee6ac8eedc3f3a3dcfa17cbf49903) · [development 6888f3442](https://github.com/JuliaEarth/GeoStats.jl/tree/6888f344223ee6ac8eedc3f3a3dcfa17cbf49903) · 2026-12-17 · Activity in 2026

**Release** [v0.91.3](https://github.com/JuliaEarth/GeoStats.jl/releases/tag/v0.91.3) · **License** MIT · **Implementation** Julia

* **Statistics** Spatial aggregation, transforms and estimation
* **Pixels and fractions** Domain and relation selected by user. No fixed partial-pixel guarantee verified.
* **Preparation** Georeference field and specify domains
* **Parallelism** Depends on transform and arrays
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoTables, meshes and geospatial readers · **Remote** Via reader
* **Install** Julia ecosystem and file providers
* **Comparison** Broader spatial analysis framework. A user-selected reducer and boundary convention are required.

### [SurtGIS](https://github.com/franciscoparrao/surtgis) · C D · Untested

[Source](https://github.com/franciscoparrao/surtgis/blob/6b8c2a15803fca85255de9406aa7988932d20f57/crates/algorithms/src/statistics/zonal.rs) · [development 6b8c2a158](https://github.com/franciscoparrao/surtgis/tree/6b8c2a15803fca85255de9406aa7988932d20f57) · 2026-12-25 · Activity in 2026

**Release** [v1.17.0](https://github.com/franciscoparrao/surtgis/releases/tag/v1.17.0) · **License** Apache-2.0 · **Implementation** Rust

* **Statistics** Per-zone sum, mean, median, variance, range and class tables
* **Pixels and fractions** Paired raster of zone IDs
* **Preparation** Prepare compatible labels
* **Parallelism** Algorithm dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Raster arrays and file readers · **Remote** Reader dependent
* **Install** Rust crates or CLI
* **Comparison** Alternative native grouped reduction, needs matching multiband file and label adapter. No polygon fraction implied.

### [Terrano](https://github.com/GeoLang/terrano) · C D · Untested

[Source](https://github.com/GeoLang/terrano/blob/cabfc8a3ba898105dc8f49cf3ad20449e3ceb2a4/crates/terrano-core/src/zonal.rs) · [development cabfc8a3b](https://github.com/GeoLang/terrano/tree/cabfc8a3ba898105dc8f49cf3ad20449e3ceb2a4) · 2026-12-25 · Activity in 2026

**Release** [v0.2.0](https://github.com/GeoLang/terrano/releases/tag/v0.2.0) · **License** AGPL-3.0 · **Implementation** Rust

* **Statistics** Zonal sum, count, moments, median and extrema
* **Pixels and fractions** Bins by value of another raster
* **Preparation** Prepare label raster
* **Parallelism** Depends on operation
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Raster arrays, GeoTIFF and COG · **Remote** COG access depends on reader
* **Install** Rust or native tools
* **Comparison** Rust label summarizer, no full-resolution polygon fraction call found.

### [GeoLibre tools](https://github.com/opengeos/geolibre-rust) · C D · Distinct

[Source](https://github.com/opengeos/geolibre-rust/blob/947f629febbdf5f03c154c324129f8e614afc98d/crates/geolibre-tools/src/zonal_histogram.rs) · [development 947f629fe](https://github.com/opengeos/geolibre-rust/tree/947f629febbdf5f03c154c324129f8e614afc98d) · 2026-12-26 · Activity in 2026

**Release** [v1.11.0](https://github.com/opengeos/geolibre-rust/releases/tag/v1.11.0) · **License** MIT · **Implementation** Rust and WASI

* **Statistics** Zonal histogram, characterization, geometry and fill
* **Pixels and fractions** Labeled zones
* **Preparation** Rasterize IDs first
* **Parallelism** Host-specific WASM execution
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Raster files and browser buffers · **Remote** Host fetch or local browser files
* **Install** Browser or WASI package
* **Comparison** Browser tools and label histograms. No matching weighted sum established.

### [RustGIS](https://github.com/opengeos/RustGIS) · C · Distinct

[Source](https://github.com/opengeos/RustGIS/tree/bda04cc922ad7fe1ad0a573b4baae38a28531c17) · [development bda04cc92](https://github.com/opengeos/RustGIS/tree/bda04cc922ad7fe1ad0a573b4baae38a28531c17) · 2026-12-26 · Activity in 2026

**Release** [v0.12.0](https://github.com/opengeos/RustGIS/releases/tag/v0.12.0) · **License** Apache-2.0 · **Implementation** Rust

* **Statistics** Per-band means and counts over polygons
* **Pixels and fractions** Explicit cell-center membership, part union
* **Preparation** No mandatory index
* **Parallelism** Piecewise native processing
* **GPU or distributed** Display GPU support is separate from analysis
* **Inputs** Native GeoTIFF, COG, grids and geometry · **Remote** COG reader dependent
* **Install** Desktop, CLI or bindings
* **Comparison** Reviewed center means omit fractional coverage. Validate the public export route before benchmarking.

### [Geo Engine RasterVectorJoin](https://github.com/geo-engine/geoengine) · C · Distinct

[Source](https://github.com/geo-engine/geoengine/tree/44ad8cb9d155d5c347c5a2a55a2e038032214b69) · [development 44ad8cb9d](https://github.com/geo-engine/geoengine/tree/44ad8cb9d155d5c347c5a2a55a2e038032214b69) · 2026-12-22 · Activity in 2026

**Release** [v0.11.0](https://github.com/geo-engine/geoengine/releases/tag/v0.11.0) · **License** Apache-2.0 · **Implementation** Rust service

* **Statistics** First or mean across pixels, temporal aggregation
* **Pixels and fractions** Intersecting pixels subject to workflow and resolution. No verified analytical coverage weights.
* **Preparation** Server datasets and processing graph
* **Parallelism** Parallel streaming tiles
* **GPU or distributed** Deployment dependent
* **Inputs** Raster and vector operators, GDAL sources · **Remote** Server, catalog and provider access
* **Install** Deploy Geo Engine services
* **Comparison** Spatiotemporal workflow, potentially with a user-selected grid. Server provisioning and native-resolution guarantees unverified.

### [Raster Uncertainty Engine](https://github.com/shadiaojumao-hyb/raster-uncertainty-engine) · C D · Distinct

[Source](https://github.com/shadiaojumao-hyb/raster-uncertainty-engine/blob/cedeac6e0a759e312acfbae63b7e233c8d41a11a/crates/uncertain-zonal/src/lib.rs) · [development cedeac6e0](https://github.com/shadiaojumao-hyb/raster-uncertainty-engine/tree/cedeac6e0a759e312acfbae63b7e233c8d41a11a) · 2026-12-04 · Activity in 2026

**Release** [v0.2.1](https://github.com/shadiaojumao-hyb/raster-uncertainty-engine/releases/tag/v0.2.1) · **License** MIT or Apache-2.0 per project · **Implementation** Rust

* **Statistics** Spatially correlated zonal variance and totals
* **Pixels and fractions** u32 label mask
* **Preparation** Supply variance grid, correlation and labels
* **Parallelism** Method specific
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Array and zone buffers · **Remote** Caller supplies data
* **Install** Rust uncertainty crates
* **Comparison** Models cross-pixel covariance. Simple pixel sums are insufficient to reproduce this operation.

## Spatial SQL, indexed joins and distributed computing

### [DuckDB](https://github.com/duckdb/duckdb) · C D · Study

[Source](https://github.com/duckdb/duckdb/tree/0a7e8df597f639b8e9d582962b9ae329a76e38e9) · [development 0a7e8df59](https://github.com/duckdb/duckdb/tree/0a7e8df597f639b8e9d582962b9ae329a76e38e9) · 2026-12-24 · Activity in 2026

**Release** [2.0.1](https://pypi.org/project/duckdb/2.0.1/) · **License** MIT · **Implementation** C++ and SQL

* **Statistics** Grouped sums, moments, quantiles and user expressions
* **Pixels and fractions** User-supplied zone ID or join rule
* **Preparation** Materialize labels or joined rows
* **Parallelism** Parallel scans and aggregates
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Arrow, Parquet, CSV and extensions · **Remote** HTTPFS and cloud extensions
* **Install** Python wheel, CLI or embedded library
* **Comparison** Group identical center labels in SQL, including staging costs where recorded. Other extensions have different inclusion rules.

### [DuckDB Spatial](https://github.com/duckdb/duckdb-spatial) · A C · Study

[Source](https://github.com/duckdb/duckdb-spatial/tree/6a4dac1c154d71e0e6f02f3ac687baf87e808e79) · [development 6a4dac1c1](https://github.com/duckdb/duckdb-spatial/tree/6a4dac1c154d71e0e6f02f3ac687baf87e808e79) · 2026-11-25 · Activity in 2026

**Release** Signed build matched to DuckDB, 2.0.0 local · **License** MIT · **Implementation** C++, GEOS, GDAL and SQL

* **Statistics** Weighted sums and arbitrary expressions
* **Pixels and fractions** Explicit polygon and cell ST_Intersection area, or user-defined predicates
* **Preparation** Enumerate candidate cells and read arrays
* **Parallelism** Parallel SQL operators and geometry functions
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GEOMETRY, GDAL vector and raster values from a reader · **Remote** Via file systems and upstream reader
* **Install** Install matching signed spatial extension
* **Comparison** Independent SQL recipe with bounding-box pruning. Document execution workaround for the dictionary cache. Not a dedicated zonal kernel.

### [DuckDB Raster](https://github.com/ahuarte47/duckdb-raster) · C · Study

[Source](https://github.com/ahuarte47/duckdb-raster/blob/1241ec29910d2b8e42e592081dc2a204bdcdd56c/test/sql/rt_stats_zonal.test) · [development 1241ec299](https://github.com/ahuarte47/duckdb-raster/tree/1241ec29910d2b8e42e592081dc2a204bdcdd56c) · 2026-12-24 · Activity in 2026

**Release** 1.8.2 source, signed build 1.8.1 · **License** MIT · **Implementation** C++ extension

* **Statistics** RT_Stats, cube summaries, histograms and aggregations
* **Pixels and fractions** Intersects pixel quadrilaterals, validated against touched reference
* **Preparation** No mandatory index
* **Parallelism** SQL execution and tile operations
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Rasters, bands and cube tiles · **Remote** Backend dependent
* **Install** Matching DuckDB community raster extension
* **Comparison** Signatures and geometry rule verified on the public runner. Do not equate ST_Intersects with partial weights.

### [DuckDB GeoTIFF](https://github.com/babaknaimi/duckdb-geotiff) · C · Related

[Source](https://github.com/babaknaimi/duckdb-geotiff/tree/3fa51dbe85cb890dea8416c07c90f30147b9d6a4) · [development 3fa51dbe8](https://github.com/babaknaimi/duckdb-geotiff/tree/3fa51dbe85cb890dea8416c07c90f30147b9d6a4) · 2025-08-20 · No 2026 commit seen

**Release** No stable release verified · **License** MIT · **Implementation** DuckDB extension and SQL

* **Statistics** Per-cell values, custom groups and algebra
* **Pixels and fractions** Caller constructs membership, e.g. center point
* **Preparation** Unnest values into rows
* **Parallelism** SQL plan dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoTIFF bands · **Remote** Remote support unverified
* **Install** Compatible extension build
* **Comparison** Reader, not a standalone polygon reduction. Explicit cells and intersection represented by Spatial recipe, with separate input implementation.

### [DuckDB S2Raster](https://github.com/alitrack/duckdb-s2raster) · C D · Distinct

[Source](https://github.com/alitrack/duckdb-s2raster/tree/ccc178fe1f4d925ba222e4358424bc1023d39956) · [development ccc178fe1](https://github.com/alitrack/duckdb-s2raster/tree/ccc178fe1f4d925ba222e4358424bc1023d39956) · 2026-10-10 · Activity in 2026

**Release** [v0.1.2 tag, signed build unverified](https://github.com/alitrack/duckdb-s2raster/blob/80bd487da7cab44f34f2c40fbce380db91f10ed5/description.yml) · **License** MIT per package metadata · **Implementation** Rust and SQL

* **Statistics** GeoTIFF statistics, pixel access, S2 covers and histograms
* **Pixels and fractions** Caller-defined S2 or pixel membership, no verified native fractional sum
* **Preparation** S2 index if desired
* **Parallelism** SQL execution dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoTIFF and WKT · **Remote** Unverified
* **Install** Build and load compatible extension
* **Comparison** S2 covering is spherical and resolution dependent. At this tag the Cargo manifest says 0.1.0 and installation refers to v0.1.1. A matched binary and native-grid polygon rule need verification.

### [RaQuet and DuckDB plugin](https://github.com/CartoDB/duckdb-raquet) · C D · Distinct

[Source](https://github.com/CartoDB/duckdb-raquet/blob/94b9dbca2e7d761b85195fdc78435c88060483d7/src/raster/st_region_stats.cpp#L519-L529) · [development 94b9dbca2](https://github.com/CartoDB/duckdb-raquet/tree/94b9dbca2e7d761b85195fdc78435c88060483d7) · 2026-10-25 · Activity in 2026

**Release** Plugin release unverified, RaQuet implementation v0.2.5 · **License** Apache-2.0 per README · **Implementation** C++ extension and SQL

* **Statistics** ST_RegionStats, pixel operations, summaries and clip
* **Pixels and fractions** Point test at tile pixel center, resolution selection changes support
* **Preparation** Convert and tile as QUADBIN-indexed Parquet
* **Parallelism** SQL file scans and pruning
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** RaQuet Parquet, GDAL import · **Remote** Parquet object stores when configured
* **Install** DuckDB plugin and RaQuet loader
* **Comparison** Conversion, projection and pyramid level change the grid. A fixed-level binary benchmark with priced ingestion would be valid.

### [CARTO raster-loader](https://github.com/CartoDB/raster-loader) · C D · Related

[Source](https://github.com/CartoDB/raster-loader/blob/7274337f2527be6754ae7cae6fdf59850785f700/LICENSE) · [development 7274337f2](https://github.com/CartoDB/raster-loader/tree/7274337f2527be6754ae7cae6fdf59850785f700) · 2026-10-22 · Activity in 2026

**Release** [v0.11.4](https://github.com/CartoDB/raster-loader/releases/tag/v0.11.4) · **License** BSD-3-Clause · **Implementation** Python

* **Statistics** Loading, optional tile metadata and statistics
* **Pixels and fractions** Query inclusion comes from the target engine
* **Preparation** Convert, tile and upload
* **Parallelism** Batch IO and target database
* **GPU or distributed** Warehouse dependent
* **Inputs** Raster inputs to supported warehouses · **Remote** Cloud warehouse APIs
* **Install** Python loader and authorized account
* **Comparison** Preparation tool, not a second reducer. Include conversion, storage and query costs for a warehouse study.

### [Eider](https://github.com/dnf0/eider) · A C D · Study

[Source](https://github.com/dnf0/eider/blob/a930f34c3da2566dd1a45a685eb7e3c29739c7d2/docs/docs/engineering/zonal_stats.mdx) · [development a930f34c3](https://github.com/dnf0/eider/tree/a930f34c3da2566dd1a45a685eb7e3c29739c7d2) · 2026-06-17 · Activity in 2026

**Release** [v0.34.0](https://github.com/dnf0/eider/releases/tag/v0.34.0) · **License** License unverified · **Implementation** Rust, DuckDB and SQL

* **Statistics** Cell sampling, centroid summaries, touched and weighted area aggregation
* **Pixels and fractions** Explicit intersection or binary variants in the published comparison
* **Preparation** Extension, metadata and chunk pruning
* **Parallelism** DuckDB workers and parallel downloads
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Zarr, COG and STAC · **Remote** S3 and HTTP
* **Install** Pinned extension build and compatible DuckDB
* **Comparison** The pinned extension rejected the three original TIFF layouts. A lossless COG conversion passes all seven sum gates with DuckDB Spatial 1.5.2. Charge this conversion separately.

### [Apache SedonaDB](https://github.com/apache/sedona-db) · C · Study

[Source](https://github.com/apache/sedona-db/blob/309b189a8b82511ae43a48aaa39c2fa3b9343e3f/docs/reference/sql/rs_zonalstats.qmd) · [development 309b189a8](https://github.com/apache/sedona-db/tree/309b189a8b82511ae43a48aaa39c2fa3b9343e3f) · 2026-12-26 · Activity in 2026

**Release** [0.5.0](https://pypi.org/project/sedonadb/0.5.0/) · **License** Apache-2.0 · **Implementation** Rust, DataFusion and SQL

* **Statistics** RS_ZonalStats and All including sum, count, extrema and distribution measures
* **Pixels and fractions** Center or all touched, binary
* **Preparation** No mandatory index
* **Parallelism** Multithreaded query engine
* **GPU or distributed** Single node
* **Inputs** Raster and geometry columns, GeoTIFF reader and spatial SQL · **Remote** Backend and file provider
* **Install** Install sedonadb with raster support
* **Comparison** Matched both binary rules. This independently installed engine is distinct from the Spark extension.

### [Apache Sedona on Spark](https://github.com/apache/sedona) · C E · Study

[Source](https://github.com/apache/sedona/blob/aca62a9419861639e2322be4e7388782ed985d75/docs/api/sql/Raster-Band-Accessors/RS_ZonalStats.md) · [development aca62a941](https://github.com/apache/sedona/tree/aca62a9419861639e2322be4e7388782ed985d75) · 2026-12-25 · Activity in 2026

**Release** [1.9.1](https://pypi.org/project/apache-sedona/1.9.1/) · **License** Apache-2.0 · **Implementation** Java, Scala, SQL and bindings

* **Statistics** RS_ZonalStats, RS_ZonalStatsAll, descriptive and distribution statistics
* **Pixels and fractions** Default binary and allTouched variants
* **Preparation** Load, partition or tile raster and geometry columns
* **Parallelism** Distributed SQL tasks
* **GPU or distributed** Spark cluster or local JVM
* **Inputs** GeoTIFF, ArcGrid and geometry readers · **Remote** Hadoop and cloud filesystems
* **Install** Compatible Spark artifacts, JVM, geospatial dependencies and driver
* **Comparison** Local Spark RDD with the RS_ZonalStats implementation, center and touched sums on two grids. Separate from SedonaDB. No claim about multiple nodes, shuffles at scale or cloud performance.

### [RasterFrames](https://github.com/locationtech/rasterframes) · C D E · Distinct

[Source](https://github.com/locationtech/rasterframes/blob/cb9654f8c7a72b80e7a957f4eba9cdca601f5db2/python/docs/zonal-algebra.pymd) · [development cb9654f8c](https://github.com/locationtech/rasterframes/tree/cb9654f8c7a72b80e7a957f4eba9cdca601f5db2) · 2025-12-30 · No 2026 commit seen

**Release** [0.11.1](https://github.com/locationtech/rasterframes/releases/tag/0.11.1) · **License** Apache-2.0 · **Implementation** Scala, SQL and Python

* **Statistics** Raster algebra and masked tile aggregates
* **Pixels and fractions** Rasterize polygon to zone tile then mask
* **Preparation** Tile partitioning, spatial join and label generation
* **Parallelism** Spark partitions
* **GPU or distributed** Spark and underlying GeoTrellis
* **Inputs** Tiles, GeoTIFF, vector and catalog sources · **Remote** Spark data sources
* **Install** Compatible Spark, Scala, RasterFrames jars and optionally PySpark
* **Comparison** Reference zonal algebra computes masked tile summaries. Cluster and preprocessing costs unpriced.

### [Beast Raptor](https://bitbucket.org/bdlabucr/beast/) · C E · Study

[Source](https://repo.maven.apache.org/maven2/edu/ucr/cs/bdlab/raptor/0.10.1/) · Service or external distribution. No development snapshot verified.

**Release** 0.10.1 Maven Central · **License** Apache-2.0 · **Implementation** Java and Scala

* **Statistics** Raster-vector joins, count, sum and statistics by feature
* **Pixels and fractions** Scanline intersections keyed to pixel centers
* **Preparation** Join ranges and tile partitioning
* **Parallelism** Parallel tiles
* **GPU or distributed** Apache Spark
* **Inputs** GeoTIFF, HDF and vector formats · **Remote** Hadoop file systems
* **Install** Maven, Spark and GeoTools
* **Comparison** Local Java iterator with explicit NoData omission. The original GeoTools distribution was inaccessible. A separate GeoTools wrapper and lossless tiled copies let us check all sums. The cluster path is unmeasured.

### [Raven raster-vector join](https://github.com/bitknox/Raven) · C D · Distinct

[Source](https://github.com/bitknox/Raven/blob/65921200414c260c33669eb45e2ab6d2e5504dcb/raven/README.md) · [development 659212004](https://github.com/bitknox/Raven/tree/65921200414c260c33669eb45e2ab6d2e5504dcb) · 2024-05-23 · No 2026 commit seen

**Release** [v1.6.2](https://github.com/bitknox/Raven/releases/tag/v1.6.2) · **License** Apache-2.0 · **Implementation** Java

* **Statistics** Raster-vector match ranges and optional filters
* **Pixels and fractions** Discrete cell join, edge tie details unverified
* **Preparation** k²-raster hierarchy and spatial tree
* **Parallelism** Parallel stream joins
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GeoTIFF or TIFF and TFW, shapefile · **Remote** Local inputs in project examples
* **Install** JDK, Maven and optional benchmark tools
* **Comparison** Master’s work on joins. A match count or filtered range is not a fractional per-zone aggregate.

### [RaVeN multi-backend framework](https://github.com/polydbms/RaVeN) · C D E · Related

[Source](https://github.com/polydbms/RaVeN/tree/996b3e83fcc3845950b64dd8108f354e5b0da48a) · [development 996b3e83f](https://github.com/polydbms/RaVeN/tree/996b3e83fcc3845950b64dd8108f354e5b0da48a) · 2026-03-21 · Activity in 2026

**Release** No stable release verified · **License** MPL-2.0 · **Implementation** Multi-backend research stack

* **Statistics** Zonal execution and comparison of backends
* **Pixels and fractions** Backend specific. No single inclusion definition.
* **Preparation** Provision systems and stage datasets
* **Parallelism** Backend dependent
* **GPU or distributed** Distributed implementations
* **Inputs** Backend and deployment dependent · **Remote** Hosted or cluster storage
* **Install** Backend setup and external artifact access
* **Comparison** Published experimental framework, not the Java Raven algorithm. External deployment and equivalent semantics were not replicated.

### [Databricks Labs Mosaic](https://github.com/databrickslabs/mosaic) · C D E · Untested

[Source](https://github.com/databrickslabs/mosaic/blob/fc4b776b0c2112c15c646aac79981099b31fcb9a/LICENSE) · [development fc4b776b0](https://github.com/databrickslabs/mosaic/tree/fc4b776b0c2112c15c646aac79981099b31fcb9a) · 2026-04-27 · Archived

**Release** [v_0.4.3](https://github.com/databrickslabs/mosaic/releases/tag/v_0.4.3) · **License** Databricks License · **Implementation** Scala, Spark SQL and Python

* **Statistics** Raster transforms, aggregates and tile algebra
* **Pixels and fractions** Function and pipeline dependent. No verified analytical coverage default.
* **Preparation** Load raster tiles, assign geometry and index
* **Parallelism** Spark tasks
* **GPU or distributed** Distributed Spark runtime
* **Inputs** GDAL sources and Spark columns · **Remote** Cloud storage through runtime
* **Install** Compatible authorized Databricks environment
* **Comparison** Archived project and service-specific license. No provisioned workspace. Distinguish from newer built-in service functions.

## GPU, cloud platforms and hosted services

### [cuRaster](https://github.com/purijs/curaster) · C E · Untested

[Source](https://github.com/purijs/curaster/blob/892900794ad81c07b40066c5a351cbaac0e448dc/src/engine/engine_zonal.cpp) · [development 892900794](https://github.com/purijs/curaster/tree/892900794ad81c07b40066c5a351cbaac0e448dc) · 2026-04-25 · Activity in 2026

**Release** [0.7.0](https://pypi.org/project/curaster/0.7.0/) · **License** PolyForm Noncommercial 1.0.0 · **Implementation** C++, CUDA and Python

* **Statistics** Count, sum, mean, standard deviation and extrema
* **Pixels and fractions** 16-bit zone labels and float accumulators. No fractional weights seen in kernel.
* **Preparation** Rasterize masks, stage GPU buffers
* **Parallelism** CUDA streams and warp reduction
* **GPU or distributed** NVIDIA compute capability 7.5+
* **Inputs** GeoTIFF and GeoJSON · **Remote** S3 and local files
* **Install** Matching Linux or Windows wheel, CUDA-capable device and driver
* **Comparison** No NVIDIA device. Benchmark binary membership, precision and overlap handling before using vendor latencies. Noncommercial license matters for adoption.

### [vibeSpatial Raster](https://github.com/jarmak-personal/vibeSpatial-Raster) · C D E · Untested

[Source](https://github.com/jarmak-personal/vibeSpatial-Raster/blob/b3b65dd2a73982cc63406d47a160238d1f7c2860/src/vibespatial/raster/zonal.py) · [development b3b65dd2a](https://github.com/jarmak-personal/vibeSpatial-Raster/tree/b3b65dd2a73982cc63406d47a160238d1f7c2860) · 2026-04-01 · Activity in 2026

**Release** [0.1.7](https://pypi.org/project/vibespatial-raster/0.1.7/) · **License** Apache-2.0 · **Implementation** Python, CUDA and CCCL

* **Statistics** Count, sum, mean, extrema, standard deviation and median
* **Pixels and fractions** Zone IDs or rasterized geometry
* **Preparation** Label grid, values and host-device transfers
* **Parallelism** Segmented reduce and compiled GPU kernels
* **GPU or distributed** CuPy GPU and CPU fallback
* **Inputs** GeoTIFF or arrays · **Remote** Depends on file reader
* **Install** CUDA toolkit and Python wheels for GPU
* **Comparison** No CUDA device. CPU fallback timings cannot establish GPU performance. Test a resident array and a transfer-inclusive boundary separately.

### [cuSpatial](https://github.com/rapidsai/cuspatial) · C E · Related

[Source](https://github.com/rapidsai/cuspatial/tree/126ef134df17350dd7ac9d700dd35555f575b039) · [development 126ef134d](https://github.com/rapidsai/cuspatial/tree/126ef134df17350dd7ac9d700dd35555f575b039) · 2025-07-28 · Archived

**Release** [v25.04.00](https://github.com/rapidsai/cuspatial/releases/tag/v25.04.00) · **License** Apache-2.0 · **Implementation** CUDA, C++ and Python

* **Statistics** Point-in-polygon and spatial joins, then grouped reductions via cuDF
* **Pixels and fractions** Pixel centers represented as points
* **Preparation** Build point coordinates and optional quadtree
* **Parallelism** Massively parallel point predicates
* **GPU or distributed** RAPIDS on NVIDIA GPU
* **Inputs** Device tables and geometry arrays · **Remote** Caller handles raster access
* **Install** Compatible historical RAPIDS build and GPU
* **Comparison** Archived vector primitive, not a native raster reducer. No compatible device. Do not ignore pixel expansion and transfers.

### [rayzon](https://github.com/ljstrnadiii/rayzon) · C E · Untested

[Source](https://github.com/ljstrnadiii/rayzon/tree/a47fb2dc5a939336238703a5b5dfcb77aea20507) · [development a47fb2dc5](https://github.com/ljstrnadiii/rayzon/tree/a47fb2dc5a939336238703a5b5dfcb77aea20507) · 2026-04-17 · Activity in 2026

**Release** [0.1.0](https://pypi.org/project/rayzon/0.1.0/) · **License** MIT per PyPI · **Implementation** Python, Ray and Arrow

* **Statistics** Count, valid count, sum, mean, standard deviation and extensible reducers
* **Pixels and fractions** Rasterize the local polygon per chunk, all_touched optional
* **Preparation** Feature-to-chunk plan, Zarr source
* **Parallelism** Ray tasks and Arrow group reductions
* **GPU or distributed** Distributed Ray
* **Inputs** Chunked multidimensional Zarr, GeoArrow · **Remote** Zarr object store and filesystem capabilities
* **Install** Python package, compatible Ray and source layout
* **Comparison** Different binary calculation. Cluster scheduling and Zarr conversion would have to be measured with matched deployment.

### [rusterize](https://github.com/ttrotto/rusterize) · C D · Related

[Source](https://github.com/ttrotto/rusterize/tree/6463a392602df9dd3d0a091796a287be02e908d9) · [development 6463a3926](https://github.com/ttrotto/rusterize/tree/6463a392602df9dd3d0a091796a287be02e908d9) · 2026-12-13 · Activity in 2026

**Release** [0.10.0](https://pypi.org/project/rusterize/0.10.0/) · **License** MIT · **Implementation** Rust with Python and R

* **Statistics** Geometry burns with dense or sparse outputs
* **Pixels and fractions** Scanline rasterization. No fractional zonal summary established.
* **Preparation** Create label grid and group with another library
* **Parallelism** Compiled kernels, backend dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Vector coordinates, NumPy, xarray or sparse outputs · **Remote** Via caller
* **Install** Python wheel and optional dataframe packages
* **Comparison** Fast label creation candidate. A burn alone does not provide per-feature statistics.

### [Earth Engine](https://github.com/google/earthengine-api) · B C E F · Distinct

[Source](https://github.com/google/earthengine-api/blob/97c443ace6c736c2c91d872de45331fb39752d3b/python/ee/image.py) · [development 97c443ace](https://github.com/google/earthengine-api/tree/97c443ace6c736c2c91d872de45331fb39752d3b) · 2026-12-24 · Activity in 2026

**Release** Client 1.7.57, server rolling · **License** Proprietary service, Apache-2.0 API · **Implementation** Python or JavaScript API, closed backend

* **Statistics** General reducers, weighted summaries, grouped histograms, percentiles and reduceRegions
* **Pixels and fractions** Weighted masks use approximate pixel coverage. Unweighted reducers use sampled centers. Scale, CRS and mask matter.
* **Preparation** Ingest assets or use catalog, pin projection and scale
* **Parallelism** Server-side tiling and tileScale
* **GPU or distributed** Managed compute
* **Inputs** Image assets, collections and feature collections · **Remote** Hosted assets and exports
* **Install** Approved project, credentials and quotas
* **Comparison** No approved matching job, precision policy or billing. Avoid bestEffort scale changes. API source date only.

### [BigQuery ST_REGIONSTATS](https://github.com/google/earthengine-community) · E F · Untested

[Source](https://github.com/google/earthengine-community/blob/3269a1c77506758736068a4f54cd94490d34a685/examples/google-cloud-next-2025/bigquery-integrated-earth-data/02_ST_RegionStats.ipynb) · [development 3269a1c77](https://github.com/google/earthengine-community/tree/3269a1c77506758736068a4f54cd94490d34a685) · 2026-12-22 · Activity in 2026

**Release** Hosted SQL, no stable binary · **License** Proprietary service, public examples · **Implementation** GoogleSQL and hosted raster execution

* **Statistics** Regional statistics such as mean over selected band or expression
* **Pixels and fractions** Geometry, requested scale and raster service govern inclusion. Exact native fractions unverified.
* **Preparation** Supported raster asset and BigQuery geography
* **Parallelism** Managed server jobs
* **GPU or distributed** Cloud warehouse
* **Inputs** Earth Engine identifiers and supported imagery · **Remote** Managed cloud access
* **Install** Authorized project, permissions and billing
* **Comparison** Official WorldCover example requests 1 km scale. Does not establish exact native 10 m coverage or comparable cost. Example repo date only.

### [AWS SageMaker geospatial](https://github.com/aws/aws-sdk-js-v3) · E F · Untested

[Source](https://github.com/aws/aws-sdk-js-v3/blob/3f670697f99eca3cf2760ef6a872b013f48b153b/clients/client-sagemaker-geospatial/src/models/models_0.ts) · [development 3f670697f](https://github.com/aws/aws-sdk-js-v3/tree/3f670697f99eca3cf2760ef6a872b013f48b153b) · 2026-12-24 · Activity in 2026

**Release** Managed service, SDK 3.1197.0 · **License** AWS service terms, Apache-2.0 SDK · **Implementation** Service API, implementation undisclosed

* **Statistics** ZonalStatistics job includes sum, mean, median, standard deviation and extrema
* **Pixels and fractions** Mask and boundary semantics unresolved for this service
* **Preparation** Stage geometry and imagery or upstream job
* **Parallelism** Managed job
* **GPU or distributed** Managed compute
* **Inputs** Supported Earth observation inputs and zones · **Remote** AWS assets and S3
* **Install** Authorized regional account, verify service availability
* **Comparison** API model confirms named operation only. No account, matching job or billing approval. SDK date only.

### [ArcGIS Pro Spatial Analyst](https://pro.arcgis.com/en/pro-app/latest/tool-reference/spatial-analyst/zonal-statistics-as-table.htm) · C F · Untested

[Source](https://pro.arcgis.com/en/pro-app/latest/tool-reference/spatial-analyst/zonal-statistics-as-table.htm) · Service or external distribution. No development snapshot verified.

**Release** Pro SDK 3.8, product build unverified · **License** Proprietary, Spatial Analyst entitlement · **Implementation** Desktop geoprocessing, ArcPy

* **Statistics** Sum, count, extrema, mean, percentile, majority, variety and other table statistics
* **Pixels and fractions** Zone raster or feature conversion by cell center. Snap raster, extent and cell size matter.
* **Preparation** Create aligned zones or internal conversion
* **Parallelism** Parallel processing factor subject to tool and data
* **GPU or distributed** Desktop CPU, server products separate
* **Inputs** ArcGIS raster, feature class and tables · **Remote** Local and supported image services
* **Install** Licensed Windows GIS and extension
* **Comparison** No licensed Windows seat. Small polygons without centers and cell alignment require explicit checks. Verify current tool help before deployment.

### [ArcGIS Enterprise and Online](https://github.com/Esri/arcgis-python-api) · E F · Untested

[Source](https://github.com/Esri/arcgis-python-api/tree/28d62b3e4f3e434b06ad9210b8f96f939ed4a1f9) · [development 28d62b3e4](https://github.com/Esri/arcgis-python-api/tree/28d62b3e4f3e434b06ad9210b8f96f939ed4a1f9) · 2026-12-08 · Activity in 2026

**Release** Python client 2.4.4.1, service rolling · **License** Service terms and Esri MLA for client distribution · **Implementation** Hosted raster analysis and Python API

* **Statistics** Summarize raster within regions, descriptive and categorical values
* **Pixels and fractions** Server tool and analysis environments control rasterization. Planar weights unverified.
* **Preparation** Stage layers or configure services
* **Parallelism** Server raster analysis jobs
* **GPU or distributed** Managed or enterprise compute
* **Inputs** Image services and feature layers · **Remote** Portal and hosted data
* **Install** Portal permissions and eligible raster analysis deployment
* **Comparison** No matching deployment or credits. Client repository does not establish server version, license or throughput.

### [Wherobots](https://github.com/wherobots/geospatial-data-engineering-associate) · C E F · Untested

[Source](https://github.com/wherobots/geospatial-data-engineering-associate/blob/443aeeaf4102e2ac53af56b63f654e2c0806c19d/week-3/scripts/week-3-raster-zonal-stats.py) · [development 443aeeaf4](https://github.com/wherobots/geospatial-data-engineering-associate/tree/443aeeaf4102e2ac53af56b63f654e2c0806c19d) · 2026-02-17 · Activity in 2026

**Release** Managed service, no stable binary verified · **License** Proprietary service · **Implementation** Sedona SQL and cloud runtime

* **Statistics** RS_ZonalStatsAll including elevation mean, extrema and standard deviation
* **Pixels and fractions** Demo uses buffered polygons and native service defaults. Verify runtime pixel choice.
* **Preparation** Stage imagery and SQL tables
* **Parallelism** Cluster tasks
* **GPU or distributed** Managed distributed platform
* **Inputs** Raster columns, geometry and tables · **Remote** Object storage
* **Install** Workspace and funded compute
* **Comparison** Vendor training example includes setup and table write. Managed execution and image layout differ from SedonaDB. Training repository date only.

### [openEO aggregate_spatial](https://github.com/Open-EO/openeo-processes) · C E F · Distinct

[Source](https://github.com/Open-EO/openeo-processes/blob/98ae0148287b6a59beaa9b00a506fdd6f725c098/aggregate_spatial.json) · [development 98ae01482](https://github.com/Open-EO/openeo-processes/tree/98ae0148287b6a59beaa9b00a506fdd6f725c098) · 2026-01-07 · Activity in 2026

**Release** Process definitions 1.2.0 and 2.0.0-rc.2, Python client 0.55.1 · **License** Apache-2.0 process definitions, provider terms vary · **Implementation** Process graphs with provider backends

* **Statistics** Reducer over each geometry and remaining dimensions
* **Pixels and fractions** Specification includes pixels whose center intersects the polygon
* **Preparation** Select collection, grid and output dimensions
* **Parallelism** Backend specific
* **GPU or distributed** Examples include GeoPySpark and Dask
* **Inputs** Raster data cube, vector cube and GeoJSON · **Remote** Provider catalogs and batch results
* **Install** Client plus provider credentials, or deploy a compatible backend
* **Comparison** Binary center semantics, undefined order and provider variation. No managed run or pooled rank.

### [openEO GeoPySpark backend](https://github.com/Open-EO/openeo-geopyspark-driver) · C E · Untested

[Source](https://github.com/Open-EO/openeo-geopyspark-driver/blob/fcde522ee5f3a6f272d1224590ac17fa43bdf1cf/tests/test_aggregate_spatial_benchmark.py) · [development fcde522ee](https://github.com/Open-EO/openeo-geopyspark-driver/tree/fcde522ee5f3a6f272d1224590ac17fa43bdf1cf) · 2026-12-24 · Activity in 2026

**Release** No stable release verified · **License** Apache-2.0 · **Implementation** Python and JVM

* **Statistics** Spatial aggregation with alternate output materializations
* **Pixels and fractions** Process contract and backend version dependent
* **Preparation** Catalog, runtime, graph and partitioning
* **Parallelism** Spark workers
* **GPU or distributed** Distributed Spark and GeoTrellis
* **Inputs** Geospatial data cubes and geometry · **Remote** Provider storage
* **Install** Provision GeoPySpark and dependencies
* **Comparison** The project isolates CSV, Parquet and in-memory output. We do not infer server timing from local GeoTrellis.

### [openEO Dask backend](https://github.com/Open-EO/openeo-processes-dask) · C E · Related

[Source](https://github.com/Open-EO/openeo-processes-dask/tree/5ae4b685b2f958553d36bbddfff970088e717237) · [development 5ae4b685b](https://github.com/Open-EO/openeo-processes-dask/tree/5ae4b685b2f958553d36bbddfff970088e717237) · 2026-12-21 · Activity in 2026

**Release** [2026.12.1](https://pypi.org/project/openeo-processes-dask/2026.12.1/) · **License** Apache-2.0 · **Implementation** Python

* **Statistics** Data cube process implementations, coverage of individual reducers version dependent
* **Pixels and fractions** Verify provider support for center definition or any alternate rule
* **Preparation** Process graph and data cube
* **Parallelism** Chunked tasks
* **GPU or distributed** Dask
* **Inputs** xarray and data cubes · **Remote** Through loaders
* **Install** Python, compatible Dask and service integration
* **Comparison** A process implementation, not evidence that every provider supports identical spatial reduction. Local Dask label results do not transfer.

### [Sentinel Hub Statistical API](https://github.com/sentinel-hub/sentinelhub-py) · E F · Untested

[Source](https://github.com/sentinel-hub/sentinelhub-py/blob/b466167df34d7010ff228686d962820e81bbb13f/examples/statistical_request.ipynb) · [development b466167df](https://github.com/sentinel-hub/sentinelhub-py/tree/b466167df34d7010ff228686d962820e81bbb13f) · 2026-11-06 · Activity in 2026

**Release** Client 3.12.1, server rolling · **License** Service terms, MIT Python client · **Implementation** Remote API and evalscript

* **Statistics** Interval summaries, histograms and percentiles over outputs
* **Pixels and fractions** Rasterized request geometry, dataMask and selected output resolution. Exact fractions unverified.
* **Preparation** Configure bounds, time interval, grid, collection and script
* **Parallelism** Parallel batch service
* **GPU or distributed** Managed
* **Inputs** Provider imagery, polygons and GeoPackage for batch · **Remote** Hosted scenes and batch S3
* **Install** Account, processing units and credentials
* **Comparison** No authorized matched batch. Charge data access, mosaicking and resolution choices. Client date only.

### [CARTO Analytics Toolbox](https://github.com/CartoDB/analytics-toolbox-core) · D E F · Untested

[Source](https://github.com/CartoDB/analytics-toolbox-core/blob/03b2fccf8d118e6d5ce095333e686c14aafc5c21/LICENSE) · [development 03b2fccf8](https://github.com/CartoDB/analytics-toolbox-core/tree/03b2fccf8d118e6d5ce095333e686c14aafc5c21) · 2026-11-24 · Activity in 2026

**Release** Core 2026-11-23, hosted build unverified · **License** BSD-3-Clause core, managed functions under vendor terms · **Implementation** Warehouse SQL and user functions

* **Statistics** Raster and regional workflows, function availability varies by warehouse
* **Pixels and fractions** Tile membership, resolution and function-specific rule, no verified native fractional default
* **Preparation** Load indexed raster tiles or tables
* **Parallelism** Warehouse partitions
* **GPU or distributed** BigQuery, Snowflake or other supported deployments
* **Inputs** Raster tables and warehouse geometries · **Remote** Cloud warehouse and object storage
* **Install** Supported account, tools and warehouse access
* **Comparison** Public core licensing does not establish availability of commercial functions. No authorized paid job. Native warehouse and DuckDB plugin are separate targets.

### [Global Forest Watch Raster SQL](https://github.com/wri/gfw-raster-analysis-lambda) · E F · Untested

[Source](https://github.com/wri/gfw-raster-analysis-lambda/tree/759433029194091829ce171c228ac6e1b8af88a1) · [development 759433029](https://github.com/wri/gfw-raster-analysis-lambda/tree/759433029194091829ce171c228ac6e1b8af88a1) · 2026-04-24 · Activity in 2026

**Release** v0.1-alpha, stable unverified · **License** License unverified · **Implementation** AWS serverless workflow

* **Statistics** Grouped sums, masks and multilayer extraction
* **Pixels and fractions** Configured layer and mask convention. Exact boundary weights unverified.
* **Preparation** Prepare named layers and query environment
* **Parallelism** Lambda or service jobs
* **GPU or distributed** Serverless compute
* **Inputs** Registered data API layers and GeoJSON · **Remote** AWS and hosted layer catalog
* **Install** Configured GFW data API and Lambda deployment
* **Comparison** Domain workflow, no matched service deployment or independent pixel-rule validation.

### [Microsoft Planetary Computer example](https://github.com/microsoft/PlanetaryComputerExamples) · C D E · Related

[Source](https://github.com/microsoft/PlanetaryComputerExamples/blob/43fa6ade9b82136891f1346727db511fd8281ae5/tutorials/zonal_statistics.ipynb) · [development 43fa6ade9](https://github.com/microsoft/PlanetaryComputerExamples/tree/43fa6ade9b82136891f1346727db511fd8281ae5) · 2026-12-18 · Activity in 2026

**Release** Example, no independent engine version · **License** MIT tutorial, assets subject to terms · **Implementation** Python, xarray-spatial and Dask

* **Statistics** Land-cover class statistics
* **Pixels and fractions** Prepared zone values on raster grid
* **Preparation** STAC asset selection and aligned zone grid
* **Parallelism** Dask tasks
* **GPU or distributed** Dask-capable workflow
* **Inputs** STAC and remotely hosted imagery · **Remote** Azure object storage
* **Install** Authorized asset access and Python stack
* **Comparison** The published workflow invokes xarray-spatial. The catalog is not a separate faster engine.

## Additional integrations and research software

### [Rasteric](https://github.com/tnmthai/rasteric) · C · Related

[Source](https://github.com/tnmthai/rasteric/blob/f173ed45ff6923ca1128754cbee20e266d14f970/rasteric/rasteric/raster.py#L828-L845) · [development f173ed45f](https://github.com/tnmthai/rasteric/tree/f173ed45ff6923ca1128754cbee20e266d14f970) · 2026-06-23 · Activity in 2026

**Release** [v2.2.1](https://github.com/tnmthai/rasteric/releases/tag/v2.2.1) · **License** MIT · **Implementation** Python

* **Statistics** Named summaries supplied to rasterstats
* **Pixels and fractions** Binary rasterstats defaults
* **Preparation** No mandatory index
* **Parallelism** Sequential feature loop
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Raster and vector files · **Remote** Backend dependent
* **Install** Python package and GIS dependencies
* **Comparison** Paper-submission lead. Direct source calls rasterstats with geojson_out. No independent reducer or wrapper speed claim.

### [Raster Zonal Table](https://github.com/junheng-tao/raster-zonal-table) · C · Related

[Source](https://github.com/junheng-tao/raster-zonal-table/tree/27ce5ce1303b73d51546511125af8cfe03636e1e) · [development 27ce5ce13](https://github.com/junheng-tao/raster-zonal-table/tree/27ce5ce1303b73d51546511125af8cfe03636e1e) · 2026-05-11 · Activity in 2026

**Release** Source 0.1.0, stable status unverified · **License** MIT · **Implementation** Python

* **Statistics** Mean, median and selectable statistics to CSV
* **Pixels and fractions** Binary rasterstats by default
* **Preparation** Reproject temporary zone file
* **Parallelism** Parallel across files
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** Rasterio files, boundaries and CSV · **Remote** Reader dependent
* **Install** Python package and GDAL stack
* **Comparison** Author timing covers an entire parallel workflow. Per-file rasterstats implementation represented, reproject and CSV costs unmeasured.

### [Rasdaman stats adapter](https://github.com/Vizzuality/rasdaman-stats) · C · Related

[Source](https://github.com/Vizzuality/rasdaman-stats/blob/bf91ea204837614b5dfb065a81e843d6cac6090d/rasdaman_stats/services/query_service.py) · [development bf91ea204](https://github.com/Vizzuality/rasdaman-stats/tree/bf91ea204837614b5dfb065a81e843d6cac6090d) · 2017-07-31 · No 2026 commit seen

**Release** No stable release verified · **License** MIT · **Implementation** Python and WCPS

* **Statistics** HTTP summaries via rasterstats
* **Pixels and fractions** Fetches a raster subset then uses all touched
* **Preparation** Coverage service, subset and temporary artifacts
* **Parallelism** Backend dependent
* **GPU or distributed** Service plus client reduction
* **Inputs** WCPS raster coverage and vector mask · **Remote** External endpoint
* **Install** Docker and configured service
* **Comparison** Historical adapter. No inference about native array-database execution or current commercial deployments.

### [gdalraster](https://github.com/firelab/gdalraster) · C · Related

[Source](https://github.com/firelab/gdalraster/blob/e3836d80057616c4695a320602f498e655208f81/DESCRIPTION) · [development e3836d800](https://github.com/firelab/gdalraster/tree/e3836d80057616c4695a320602f498e655208f81) · 2026-12-23 · Activity in 2026

**Release** [2.7.0](https://github.com/cran/gdalraster/blob/3cb406f3e98cee935c5108e84252e57ec45370bf/DESCRIPTION) · **License** MIT · **Implementation** R and C++

* **Statistics** Raster I/O and GDAL operations, reductions by caller
* **Pixels and fractions** Selected GDAL algorithm decides inclusion, e.g. rasterized masks
* **Preparation** None for reads
* **Parallelism** GDAL configuration dependent
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GDAL formats · **Remote** VSI
* **Install** R and matching GDAL
* **Comparison** Development 2.7.0.9100. Reader used by some burn workflows. No end-to-end equivalence to a second independent weighted engine established.

### [LibGEOS.jl](https://github.com/JuliaGeo/LibGEOS.jl) · A · Related

[Source](https://github.com/JuliaGeo/LibGEOS.jl/tree/7f62710fc3ad924d863685977e0a81729c581452) · [development 7f62710fc](https://github.com/JuliaGeo/LibGEOS.jl/tree/7f62710fc3ad924d863685977e0a81729c581452) · 2026-11-08 · Activity in 2026

**Release** [v0.9.7](https://github.com/JuliaGeo/LibGEOS.jl/releases/tag/v0.9.7) · **License** MIT · **Implementation** Julia and GEOS

* **Statistics** Geometry predicates, intersections and area
* **Pixels and fractions** Analytical planar intersections when constructed by caller
* **Preparation** Generate cell candidates, then reduce
* **Parallelism** Host tasks with context safety
* **GPU or distributed** CPU path. No accelerator or cluster requirement established.
* **Inputs** GEOS geometry and Julia arrays · **Remote** Caller supplies data
* **Install** Julia and GEOS artifacts
* **Comparison** Possible Julia overlay baseline. Raster I/O and reduction are separate. The native GEOS study has no Julia binding costs.

### [geemap](https://github.com/gee-community/geemap) · B C E F · Related

[Source](https://github.com/gee-community/geemap/tree/4538a59e63170b989a9616bebe73008f3fca2313) · [development 4538a59e6](https://github.com/gee-community/geemap/tree/4538a59e63170b989a9616bebe73008f3fca2313) · 2026-12-17 · Activity in 2026

**Release** [0.39.1](https://pypi.org/project/geemap/0.39.1/) · **License** MIT · **Implementation** Python and Earth Engine API

* **Statistics** Regional and grouped reductions with exports
* **Pixels and fractions** Earth Engine reducer, scale and mask policy
* **Preparation** Configure hosted assets, bounds and project
* **Parallelism** Server execution
* **GPU or distributed** Managed service
* **Inputs** Earth Engine imagery and features · **Remote** Hosted
* **Install** Python client and authorized Earth Engine project
* **Comparison** Higher-level hosted interface. No independent local engine. The client license does not grant cloud processing.

### [Open Data Cube](https://github.com/opendatacube/datacube-core) · C D E · Related

[Source](https://github.com/opendatacube/datacube-core/tree/b3e87ce8c1ea770a6c00daa35889b84818b0ea1c) · [development b3e87ce8c](https://github.com/opendatacube/datacube-core/tree/b3e87ce8c1ea770a6c00daa35889b84818b0ea1c) · 2026-12-23 · Activity in 2026

**Release** [1.9.23](https://github.com/opendatacube/datacube-core/releases/tag/1.9.23) · **License** Apache-2.0 · **Implementation** Python and array libraries

* **Statistics** Dataset search, loading, arbitrary array statistics via user code
* **Pixels and fractions** Rasterized zones, masks or weights specified by application
* **Preparation** Register or index products, select layout
* **Parallelism** Lazy loading and tasks
* **GPU or distributed** Dask-capable
* **Inputs** Earth observation products and xarray · **Remote** Storage drivers and cloud sources
* **Install** Python datacube, product definitions and configured index
* **Comparison** Catalog, load and resampling costs must be reported separately. A mask recipe alone cannot measure an entire deployment.
