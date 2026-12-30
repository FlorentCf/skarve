// Standalone downstream consumer linked to the measured release build.
use raster_engine::{header_cache::canonical_cache_key, skv::CompileOptions};
use serde_json::{Value, json};

fn main() {
    let opts = serde_json::to_value(CompileOptions::default()).unwrap();
    let decoded: CompileOptions = serde_json::from_value(opts.clone()).unwrap();
    let trials: Vec<Value> = [json!("auto"), json!(64), json!(128), json!(256),
        json!(0), json!(127), json!(512), json!("128"), json!("AUTO"),
        json!(null), json!(1.25), json!(true), json!(-1)].into_iter().map(|edge| {
            let result = serde_json::from_value::<CompileOptions>(json!({"chunk_edge":edge}));
            json!([edge, result.ok().map(|r| serde_json::to_value(r).unwrap()["chunk_edge"].clone())])
        }).collect();

    // Only the boolean comparison leaves this process.
    let key = canonical_cache_key("https://user:sample@EXAMPLE.invalid:443/grid.tif?key=one#frag").unwrap();
    let bucket = ["s3", "gs", "az"].map(|kind| {
        let path = format!("{kind}://example/grid.skv");
        canonical_cache_key(&format!("{path}?key=two#frag")).unwrap() == path
    });
    println!("{}", json!({
        "default":opts["chunk_edge"], "roundtrip":serde_json::to_value(decoded).unwrap()==opts,
        "trials":trials, "url":key=="https://example.invalid/grid.tif", "bucket":bucket
    }));
}
