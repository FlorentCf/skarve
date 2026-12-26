# Rust consumer guide

Rust is a first-class consumer of the same native engine as Python,
Node.js/TypeScript, and CLI across **Linux, macOS, and Windows**, with GDAL 3.8+
or without GDAL.

## Install

Install the Rust toolchain declared in `rust-toolchain.toml` and a C compiler.
There are two features, and both are on by default:

- `gdal` links GDAL 3.8 or later, whose headers you need to
  [install](INSTALL.md#builds-from-source). See [what it adds](INSTALL.md#what-gdal-adds).
- `fast-codecs` compiles two C libraries in, libdeflate and zstd. They decompress
  2 to 5 times as fast as their Rust counterparts.

```toml
# Your application's Cargo.toml
[dependencies]
skarve = "0.5.0"
serde_json = "1.0"
anyhow = "1.0"
```

Without GDAL, that is
`skarve = { version = "0.5.0", default-features = false, features = ["fast-codecs"] }`.

When developing against a local checkout, use `skarve = { path = "../skarve", version = "0.5.0" }`.

The **package name is `skarve`**. Its **library crate name is `raster_engine`**,
retained for Rust and C ABI compatibility. Import the public branded types as
shown below:

```rust,no_run
use anyhow::Result;
use raster_engine::{CarveOptions, Skarve, skv::CompileOptions};
use serde_json::json;

fn main() -> Result<()> {
    let zone = json!({"type":"Polygon", "coordinates":[
        [[0.0,0.0],[4.0,0.0],[4.0,2.0],[0.0,2.0],[0.0,0.0]]
    ]});
    let mut skarve = Skarve::new();
    let query = CarveOptions {
        metrics: ["sum", "support", "mean", "min", "max"]
            .map(str::to_owned).to_vec(),
        ..Default::default()
    };
    {
        let mut source = skarve.infuse("example.tif")?;
        println!("{}", source.carve(&zone, &query)?);
        source.compile("new-example.skv", &CompileOptions::default())?;
    } // Source closes here. Preparation is optional.
    let mut source = skarve.infuse("new-example.skv")?;
    println!("{}", source.carve(&zone, &query)?);
    Ok(())
}
```

By default, coordinates must already use the source CRS and an explicit
conflicting CRS is rejected; set `CarveOptions { crs: Some("EPSG:4326".into()), reproject: true, .. }`
to have the zone moved into the CRS of the source. Zones may be GeoJSON or WKB
(`skarve::geometry::wkb_to_value(&bytes)`). Bands are zero-based exposed source
bands; omitted bands select all. `carve` preserves the strict
`native_grid_planar_fractional` default, masks/NoData, normalization and existing
summary eligibility. Results retain native field names such as `fractional_sum`
and `covered_cell_equivalents`, as well as policy and source diagnostics.

A fully runnable example generates its own 4×2×2 TIFF through GDAL, queries it,
compiles SKV, deletes only that generated TIFF, then queries the standalone SKV
and consumes a two-zone batch. It needs no Python, private data or credentials:

```sh
cargo run --locked --example rust_skv -- /tmp/skarve-rust-example-new
cargo run --manifest-path examples/rust-consumer/Cargo.toml -- \
  /tmp/skarve-rust-external-example-new
```

Both output directories must be new. The example verifies sums **36** and **72**,
TIFF/SKV result equality and complete batch consumption. Its use of GDAL to
create demonstration data is separate from ordinary consumers, which only pass
source references and polygons to Skarve.

## Statistics of many zones

`ZonalStats` measures the pixels in every zone of a file with one call, as
[`zonal_stats` in Python](zonal-stats.md) does:

```rust,no_run
use raster_engine::{Include, TableFormat, Weights, ZonalStats};
use std::{fs::File, sync::atomic::AtomicBool};

# fn main() -> anyhow::Result<()> {
let table = ZonalStats {
    statistics: vec!["weighted_mean".into(), "weights".into()],
    weights: Some(Weights::Raster("population.tif".into(), None)),
    include: Include::These(vec!["name".into()]),
    ..ZonalStats::new("counties.geojson", ["temperature.tif"])
}
.run(&AtomicBool::new(false))?;
table.write(TableFormat::Csv, &mut File::create("result.csv")?)?;
# Ok(())
# }
```

The zones are the path or address of a GeoPackage, Shapefile, FlatGeobuf, GeoParquet, GeoJSON or WKB
file, also [in a ZIP file](zonal-stats.md#files-with-zones). A raster is a path, an address such as
`https://example.com/dem.tif` or [`s3://bucket/dem.tif`](sources-and-caching.md#files-in-buckets), a
pattern such as `tiles/*.tif` for [files side by side](zonal-stats.md#files-side-by-side), or a
[source specification](sources-and-caching.md) as JSON.

The table has the columns themselves, too: `columns` holds the statistics as numbers, with NaN for
missing ones, and `properties` the properties of the zones as JSON texts. Your program should show its
`warnings`.

## Genuine bounded batch execution

`cleave` returns an iterator of native result pages and borrows the session until
completion or drop. It uses the existing shared tile/geometry execution; it is
not a loop around `carve`.

```rust,no_run
# use anyhow::Result;
# use raster_engine::Skarve;
# use serde_json::json;
# fn main() -> Result<()> {
let mut skarve = Skarve::new();
let polygon = json!({"type":"Polygon", "coordinates":[
    [[0.,0.],[4.,0.],[4.,2.],[0.,2.],[0.,0.]]
]});
let job = json!({
    "zones": [{"id":"zone-1", "version":"1", "geometry":polygon}],
    "slices": [{"id":"snapshot", "spec":{"location":"example.skv"}}],
    "crs":"EPSG:3857",
    "options":{"statistics":["sum","support","mean","min","max"]},
    "budget":{"working_bytes":67108864, "geometry_bytes":8388608,
              "tile_bytes":16777216, "output_bytes":1048576}
});
for page in skarve.cleave(job, 128)? {
    let page = page?;
    println!("{}", page["rows"]); // Consume before requesting the next page.
}
# Ok(())
# }
```

The result is `serde_json::Value` intentionally: all statistics, per-band nulls,
provenance, counters and checkpoints remain available without a second lossy
result schema. JSON carries control/geometry and completed output, never complete
source pixel arrays. Caller-owned geometry and retained output pages remain the
caller's memory responsibility; the session applies the same conservative
request-control reservation and engine resource gates as the installed bindings.

## Ownership, advanced controls and cancellation

- `Source` and `Batch` mutably borrow their `Skarve` session. One operation runs
  at a time; create separately bounded sessions for application concurrency.
- Dropping a source, completed/failed batch or early-exited iterator releases
  its native registration. Explicit `.close()?` reports cleanup errors.
- `skarve.cancellation()` returns a cloneable cooperative signal. Another thread
  may call `.cancel()`. Wait for native execution to return; then call
  `skarve.reset_cancellation()` before another operation. This is not hard thread
  termination or process isolation. A source can still close after cancellation.
- `infuse_spec(json!(...))` supports the existing explicit format, band mapping,
  view, identity and HTTP budget schema. Applications must resolve source
  allowlists; this library is not an unrestricted URL endpoint.
- `source.carve_with_options(zone, json!(...))` supports advanced statistics,
  prepared index options or explicit backend/policy selection. Unknown fields
  and incompatible policies fail; the facade does not silently translate them.
- Optional exactextract requires `--features exactextract`, its separately
  verified upstream source and native build prerequisites. It is opt-in and
  numerically distinct. See the optional backend and third-party documentation.
- `skarve.request(json!(...))` exposes the ordinary protocol for ordered source
  selection, serving profiles, cache limits or other expert operations. The
  branded Rust API uses the normal admitted request boundary. Existing internal
  modules remain public for compatibility, but are not a promise of independent
  stable APIs; in particular `Session::call` is an expert lower-level interface.

## Package qualification and eventual crates.io release

Run `cargo test --locked --test rust_api`, `cargo test --locked --lib` and
`cargo test --locked --doc`. The focused API tests cover standalone SKV serving,
NoData/scaling, query policy/unknown-field rejection, no-overwrite conversion,
paged completion, early drop, error cleanup and sticky cancellation.

`scripts/test-rust-package.py --work <new-directory>` packages the crate without
publishing, extracts it outside the checkout and compiles/runs the example as an
independent Cargo consumer. `--target-dir` may select an existing build cache.
Its receipt records source archive hash, the explicit package members, Cargo/Rust
versions and consumer result. No private lab path is required by the consumer.

Cargo's explicit `include` list bounds publication contents. The optional C++
bridge build scripts and upstream license are included; the upstream downloaded
source/cache and host GDAL libraries are not bundled. Root repository and binary
release audits are additional gates. Keep `publish = false` until the owner
confirms licensing, package-name availability, approved source history and the
chosen distribution scope. No registry token or upload is needed for these tests.
