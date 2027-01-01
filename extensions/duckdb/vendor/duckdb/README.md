# Vendored DuckDB C Extension API Headers

These headers are unmodified copies from the official DuckDB repository (`duckdb/duckdb`) at tag **`v1.5.6`**:

- `duckdb.h` — DuckDB C API header (`src/include/duckdb.h` @ `v1.5.6`)
- `duckdb_extension.h` — DuckDB C Extension API v1 header (`src/include/duckdb_extension.h` @ `v1.5.6`, 546-slot stable `C_STRUCT` ABI)
- `LICENSE` — DuckDB MIT License

## ABI Compatibility

DuckDB `v1.5.6` stabilized the 546-slot `duckdb_ext_api_v1` layout (`DUCKDB_API_VERSION = "v1.5.6"`), including core `DUCKDB_TYPE_GEOMETRY`, `duckdb_geometry_type_get_crs`, scalar function `bind`/`init` state hooks, and Arrow C Data Interface chunk conversion. DuckDB `v2.0.0` and `v2.0.1+` preserve this `v1.5.6` layout as their V1 C API prefix, so an extension built against these headers and stamped `--abi-type C_STRUCT --duckdb-version v1.5.6` loads cleanly into both DuckDB `v1.5.6` and DuckDB `v2.0.x`.
