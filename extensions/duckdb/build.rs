fn main() {
    println!("cargo:rerun-if-changed=src/duckdb_bridge.c");
    println!("cargo:rerun-if-changed=vendor/duckdb/duckdb.h");
    println!("cargo:rerun-if-changed=vendor/duckdb/duckdb_extension.h");

    cc::Build::new()
        .file("src/duckdb_bridge.c")
        .include("vendor/duckdb")
        .define("DUCKDB_EXTENSION_API_VERSION_MAJOR", Some("1"))
        .define("DUCKDB_EXTENSION_API_VERSION_MINOR", Some("5"))
        .define("DUCKDB_EXTENSION_API_VERSION_PATCH", Some("6"))
        .warnings(true)
        .compile("duckdb_bridge");
}
