//! The command line. The programs `skarve` and `raster-engine` are nothing else, and the commands of
//! the packages for Python and Node call it in the library, as `re_main`.
mod zonal;

use crate::session::{Session, request};
use anyhow::{Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::File,
    io::{self, BufRead, Read, Write},
    sync::atomic::AtomicBool,
};

const LIMIT: u64 = 64 * 1024 * 1024;
// Ordinary CLI commands parse/transform JSON before the native request preflight.
// Bound that additional staging separately; serve/run retain the raw protocol cap.
const COMMAND_LIMIT: u64 = 4 * 1024 * 1024;
const HELP: &str = "Skarve — native-grid planar fractional raster statistics\n\n\
  skarve zonal-stats ZONES RASTER... [--stats count,mean,p90] [--include COLUMNS] [--output FILE]    (more: skarve zonal-stats --help)\n\
  skarve inspect SOURCE [--allow-rotated]\n\
  skarve carve SOURCE GEOMETRY.json|GEOMETRY.wkb --crs EPSG:4326 [--reproject] [--allow-rotated] [--bands 0,1] [--metrics sum,mean,min,max] [--backend native|exactextract|auto]\n\
  skarve carve-partial SOURCE GEOMETRY.json|GEOMETRY.wkb --crs EPSG:4326 [--reproject] [--allow-rotated] [--shard-window x,y,w,h] [--dataset-id NAME] [--bands 0,1] [--metrics sum,mean,min,max]\n\
  skarve merge-partials PARTIAL1.json [PARTIAL2.json ...]\n\
  skarve ward SOURCE INDEX [--tile-edge 64] [--boundary-source original]\n\
  skarve compile SOURCE --output DATA.skv [--chunk-edge 256] [--band-group 4] [--codec deflate] [--predictor auto|none|byte_delta_v1] [--payload-layout band|row_group_v1] [--no-summaries]\n\
  skarve verify-skv SOURCE\n\
  skarve sum-selected SOURCE SELECTIONS.json --numerical-policy ordered_nonnegative_sum_v1\n\
  skarve sum-selected --profile PROFILE.json SELECTIONS.json --view-id VIEW --numerical-policy ordered_nonnegative_sum_v1 [--access-class CLASS]\n\
  skarve cleave JOB.json [--max-rows 128]\n\
  skarve cleave RASTER ZONES.parquet [--id COL] [--geometry-column COL] [--passthrough COL1,COL2] [--stats sum,mean,min,max,count] [--bands 0,1] [--crs CRS] [--reproject] [--allow-rotated] [--strategy auto|shared_scan|streaming|hybrid_spatial] [--batch-size 16384] [--working-bytes N] [--geometry-bytes N] [--no-prune] [--no-page-prune] [--include-geometry] --output OUT.parquet\n\
  skarve inspect-geoparquet ZONES.parquet\n\
  skarve query-geoparquet ZONES.parquet [--bbox xmin,ymin,xmax,ymax] [--polygon POLY.json|POLY.wkb] [--crs CRS] [--filter-crs CRS] [--reproject] [--columns c1,c2] [--geometry-column COL] [--no-geometry] [--limit N] [--batch-size 16384] [--no-prune] [--no-page-prune] [--output OUT.parquet]\n\
  skarve backends\n\
  skarve session [COMMANDS.jsonl]\n\
  skarve --version | smoke | serve | run REQUEST.json\n\n\
SOURCE is a local/HTTPS GeoTIFF/COG/SKV/Zarr path or @SPEC.json. Bands are counted from 1 in\n\
zonal-stats and from 0 in carve/cleave/compile. No implicit reprojection (pass --reproject to\n\
explicitly reproject zones to the raster CRS).";

fn read_json(path: &str) -> Result<Value> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(COMMAND_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= COMMAND_LIMIT,
        "ordinary CLI JSON input exceeds 4 MiB; use the native session API for larger jobs"
    );
    Ok(serde_json::from_slice(&bytes)?)
}
fn native_call(session: &mut Session, value: Value, cancel: &AtomicBool) -> Result<Value> {
    let input = serde_json::to_string(&value)?;
    drop(value);
    let response = request(session, &input, cancel);
    let mut envelope: Value = serde_json::from_str(&response)?;
    ensure!(
        envelope["ok"] == true,
        "{}",
        envelope["error"]
            .as_str()
            .unwrap_or("native request failed")
    );
    Ok(envelope["result"].take())
}
fn emit(value: Value) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &json!({"ok":true,"result":value}))?;
    writeln!(out)?;
    out.flush()?;
    Ok(())
}
fn spec(source: &str) -> Result<Value> {
    if let Some(path) = source.strip_prefix('@') {
        read_json(path)
    } else {
        Ok(json!({"location":source}))
    }
}
fn batch(
    session: &mut Session,
    document: Value,
    max_rows: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    ensure!(
        (1..=4096).contains(&max_rows),
        "max-rows must be between 1 and 4096"
    );
    let mut job = if let Some(job) = document.get("job") {
        if let Some(sources) = document.get("sources") {
            for (id, source) in sources.as_object().ok_or_else(|| {
                anyhow::anyhow!("sources must be an object of source specifications")
            })? {
                native_call(
                    session,
                    json!({"op":"register_source","id":id,"spec":source}),
                    cancel,
                )?;
            }
        }
        job.clone()
    } else {
        document
    };
    if let Some(metrics) = job.as_object_mut().and_then(|j| j.remove("metrics")) {
        ensure!(
            job["options"].get("statistics").is_none(),
            "metrics and options.statistics are mutually exclusive"
        );
        if job.get("options").is_none() {
            job["options"] = json!({});
        }
        job["options"]["statistics"] = metrics;
    }
    native_call(
        session,
        json!({"op":"start_job","id":"cli","job":job}),
        cancel,
    )?;
    let result = (|| -> Result<()> {
        loop {
            let page = native_call(
                session,
                json!({"op":"next_job","id":"cli","max_rows":max_rows,"include_checkpoint":true}),
                cancel,
            )?;
            let complete = page["complete"] == true;
            emit(page)?;
            if complete {
                return Ok(());
            }
        }
    })();
    let closed = native_call(session, json!({"op":"close_job","id":"cli"}), cancel);
    result?;
    closed?;
    Ok(())
}
fn session_lines(
    reader: &mut dyn BufRead,
    session: &mut Session,
    cancel: &AtomicBool,
    aliases: bool,
) -> Result<()> {
    loop {
        let mut line = String::new();
        let size = (&mut *reader).take(LIMIT + 1).read_line(&mut line)?;
        if size == 0 {
            return Ok(());
        }
        ensure!(size as u64 <= LIMIT, "request exceeds 64 MiB");
        if line.trim().is_empty() {
            continue;
        }
        if !aliases {
            let mut out = io::stdout().lock();
            writeln!(out, "{}", request(session, &line, cancel))?;
            out.flush()?;
            continue;
        }
        ensure!(
            size as u64 <= COMMAND_LIMIT,
            "ordinary CLI session command exceeds 4 MiB; use serve for the raw protocol"
        );
        let mut value: Value = serde_json::from_str(&line)?;
        let op = value["op"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("session command requires op"))?;
        if op == "batch" || op == "cleave" {
            let max_rows = value["max_rows"].as_u64().unwrap_or(128) as usize;
            batch(session, value["job"].clone(), max_rows, cancel)?;
            continue;
        }
        let translated = match op {
            "register" | "open" | "infuse" => "register_source",
            "inspect" => "source_info",
            "measure" | "carve" => "measure_source",
            "prepare" | "ward" => "prepare_source",
            "close" => "close_source",
            _ => op,
        }
        .to_owned();
        for (branded, canonical) in [("zone", "geometry"), ("metrics", "statistics")] {
            if let Some(v) = value.as_object_mut().and_then(|v| v.remove(branded)) {
                ensure!(
                    value.get(canonical).is_none(),
                    "conflicting branded and compatibility argument"
                );
                value[canonical] = v;
            }
        }
        value["op"] = translated.into();
        emit(native_call(session, value, cancel)?)?;
    }
}
fn options(args: &[String]) -> Result<(Vec<String>, BTreeMap<String, String>)> {
    let mut positional = Vec::new();
    let mut flags = BTreeMap::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg.starts_with("--") {
            if matches!(
                arg.as_str(),
                "--no-summaries"
                    | "--reproject"
                    | "--allow-rotated"
                    | "--no-prune"
                    | "--no-page-prune"
                    | "--include-geometry"
                    | "--no-geometry"
            ) {
                ensure!(
                    flags.insert(arg.clone(), "true".into()).is_none(),
                    "duplicate option {arg}"
                );
                continue;
            }
            let value = iter
                .next()
                .ok_or_else(|| anyhow::anyhow!("{arg} requires a value"))?;
            ensure!(!value.starts_with("--"), "{arg} requires a value");
            ensure!(
                flags.insert(arg.clone(), value.clone()).is_none(),
                "duplicate option {arg}"
            );
        } else {
            positional.push(arg.clone());
        }
    }
    Ok((positional, flags))
}
/// Run a command, which does not include the name of the program, and return its exit code.
pub fn run(args: impl IntoIterator<Item = OsString>) -> u8 {
    let text = |arg: OsString| {
        let text = arg.into_string();
        text.map_err(|arg| anyhow!("{} is no valid text", arg.display()))
    };
    let args = args.into_iter().map(text).collect::<Result<Vec<String>>>();
    let code = args.and_then(|args| match &args[..] {
        [command, args @ ..] if command == "run" => answer(args),
        args => execute(args).map(|()| 0),
    });
    // The program that called the library does not write what is left at its end.
    let code = code.and_then(|code| Ok(io::stdout().flush().map(|()| code)?));
    match code {
        Ok(code) => code,
        // Another program such as `head` needs no more lines.
        Err(error) if is_closed(&error) => 0,
        Err(error) => {
            // Nobody may be there to read it.
            let _ = writeln!(io::stderr(), "Error: {error:#}");
            1
        }
    }
}

/// Whether the program that reads the output has ended.
fn is_closed(error: &anyhow::Error) -> bool {
    let kind = match error.downcast_ref::<serde_json::Error>() {
        Some(error) => error.io_error_kind(),
        None => error.downcast_ref::<io::Error>().map(io::Error::kind),
    };
    kind == Some(io::ErrorKind::BrokenPipe)
}

/// Write the answer to the request in a file, which may be that it failed, and return the exit code.
fn answer(args: &[String]) -> Result<u8> {
    let [path] = args else {
        bail!("run requires one JSON request file");
    };
    let mut input = String::new();
    File::open(path)?
        .take(LIMIT + 1)
        .read_to_string(&mut input)?;
    ensure!(input.len() as u64 <= LIMIT, "JSON input exceeds 64 MiB");
    let response = request(&mut Session::default(), &input, &AtomicBool::new(false));
    writeln!(io::stdout(), "{response}")?;
    let is_done = serde_json::from_str::<Value>(&response)?["ok"] == true;
    Ok(if is_done { 0 } else { 1 })
}

fn execute(args: &[String]) -> Result<()> {
    let command = match args.first().map(String::as_str).unwrap_or("help") {
        "carve" => "measure",
        "ward" => "prepare",
        "cleave" => "batch",
        "infuse" => "open",
        other => other,
    };
    if matches!(command, "help" | "--help" | "-h") {
        writeln!(io::stdout(), "{HELP}")?;
        return Ok(());
    }
    if matches!(command, "--version" | "version") {
        writeln!(
            io::stdout(),
            "skarve {} (JSON protocol v1; native-grid planar)",
            env!("CARGO_PKG_VERSION")
        )?;
        return Ok(());
    }
    let mut session = Session::default();
    let cancel = AtomicBool::new(false);
    match command {
        "zonal-stats" | "zonal" => {
            zonal::run(&args[1..], &cancel)?;
        }
        "backends" => {
            ensure!(args.len() == 1, "backends accepts no arguments");
            emit(native_call(
                &mut session,
                json!({"op":"backends"}),
                &cancel,
            )?)?;
        }
        "serve" | "session" => {
            ensure!(
                args.len() <= if command == "serve" { 1 } else { 2 },
                "session accepts at most one JSON-lines file"
            );
            if let Some(path) = args.get(1) {
                session_lines(
                    &mut io::BufReader::new(File::open(path)?),
                    &mut session,
                    &cancel,
                    true,
                )?;
            } else {
                session_lines(
                    &mut io::stdin().lock(),
                    &mut session,
                    &cancel,
                    command == "session",
                )?;
            }
        }
        "smoke" => {
            native_call(
                &mut session,
                json!({"op":"open","id":"r","raster":{"grid":{"width":2,"height":2,"transform":[0,1,0,2,0,-1],"crs":"LOCAL"},"bands":[{"values":[1,-2,3,null]}]}}),
                &cancel,
            )?;
            let result = native_call(
                &mut session,
                json!({"op":"measure","source":"r","crs":"LOCAL","geometry":{"type":"Polygon","coordinates":[[[0,0],[2,0],[2,2],[0,2],[0,0]]]}}),
                &cancel,
            )?;
            ensure!(
                result["bands"][0]["fractional_sum"] == 2.,
                "smoke sum differs"
            );
            emit(result)?;
        }
        "sum-selected" => {
            let (positional, mut flags) = options(&args[1..])?;
            let policy = flags.remove("--numerical-policy").ok_or_else(|| {
                anyhow::anyhow!("sum-selected requires explicit --numerical-policy")
            })?;
            ensure!(
                policy == crate::ordered_source::POLICY,
                "sum-selected accepts only the explicit {} policy",
                crate::ordered_source::POLICY
            );
            if let Some(profile_path) = flags.remove("--profile") {
                ensure!(
                    positional.len() == 1,
                    "profile sum-selected requires SELECTIONS.json"
                );
                let view_id = flags.remove("--view-id").ok_or_else(|| {
                    anyhow::anyhow!("profile sum-selected requires explicit --view-id")
                })?;
                let access_class = flags
                    .remove("--access-class")
                    .unwrap_or_else(|| "unknown".into());
                ensure!(flags.is_empty(), "unknown profile sum-selected option");
                let result = native_call(
                    &mut session,
                    json!({
                        "op":"measure_ordered_profile", "profile":read_json(&profile_path)?,
                        "request":read_json(&positional[0])?, "numerical_policy":policy,
                        "view_id":view_id, "access_class":access_class
                    }),
                    &cancel,
                )?;
                emit(result)?;
                return Ok(());
            }
            ensure!(
                positional.len() == 2 && flags.is_empty(),
                "sum-selected requires SOURCE SELECTIONS.json and no unknown options"
            );
            let selections = read_json(&positional[1])?;
            native_call(
                &mut session,
                json!({"op":"register_source","id":"cli","spec":spec(&positional[0])?}),
                &cancel,
            )?;
            let result = native_call(
                &mut session,
                json!({"op":"measure_ordered_source","source":"cli","request":selections,"numerical_policy":policy}),
                &cancel,
            );
            let closed = native_call(
                &mut session,
                json!({"op":"close_source","source":"cli"}),
                &cancel,
            );
            emit(result?)?;
            closed?;
        }
        "compile" | "verify-skv" => {
            let (positional, mut flags) = options(&args[1..])?;
            ensure!(
                positional.len() == 1,
                "{command} requires one source; see skarve --help"
            );
            let mut source_spec = spec(&positional[0])?;
            if command == "verify-skv" {
                ensure!(flags.is_empty(), "unknown verify-skv option");
                if source_spec.get("format").is_none() {
                    source_spec["format"] = "skv".into();
                }
                return emit(native_call(
                    &mut session,
                    json!({"op":"verify_skv","spec":source_spec}),
                    &cancel,
                )?);
            }
            let output = flags
                .remove("--output")
                .ok_or_else(|| anyhow::anyhow!("compile requires --output"))?;
            let mut compile_options = json!({});
            if let Some(value) = flags.remove("--chunk-edge") {
                if value == "auto" {
                    compile_options["chunk_edge"] = "auto".into();
                } else {
                    compile_options["chunk_edge"] = value.parse::<u64>()?.into();
                }
            }
            for (flag, field) in [
                ("--band-group", "band_group"),
                ("--compression-level", "compression_level"),
                ("--working-bytes", "working_bytes"),
                ("--max-output-bytes", "max_output_bytes"),
            ] {
                if let Some(value) = flags.remove(flag) {
                    compile_options[field] = value.parse::<u64>()?.into();
                }
            }
            if let Some(value) = flags.remove("--codec") {
                compile_options["codec"] = value.into();
            }
            if let Some(value) = flags.remove("--predictor") {
                compile_options["predictor"] = value.into();
            }
            if let Some(value) = flags.remove("--payload-layout") {
                compile_options["payload_layout"] = value.into();
            }
            if flags.remove("--no-summaries").is_some() {
                compile_options["summaries"] = false.into();
            }
            if let Some(value) = flags.remove("--bands") {
                ensure!(
                    source_spec.get("bands").is_none(),
                    "--bands conflicts with source specification bands"
                );
                source_spec["bands"] = serde_json::to_value(
                    value
                        .split(',')
                        .map(str::parse::<usize>)
                        .collect::<std::result::Result<Vec<_>, _>>()?,
                )?;
            }
            ensure!(flags.is_empty(), "unknown compile option");
            native_call(
                &mut session,
                json!({"op":"register_source","id":"cli","spec":source_spec}),
                &cancel,
            )?;
            let result = native_call(
                &mut session,
                json!({"op":"compile_source","source":"cli","output":output,"options":compile_options}),
                &cancel,
            );
            let closed = native_call(
                &mut session,
                json!({"op":"close_source","source":"cli"}),
                &cancel,
            );
            emit(result?)?;
            closed?;
        }
        "merge-partials" => {
            let (positional, flags) = options(&args[1..])?;
            ensure!(
                !positional.is_empty() && flags.is_empty(),
                "merge-partials requires one or more PARTIAL.json files and no unknown options"
            );
            let mut partials = Vec::new();
            for path in &positional {
                let doc = read_json(path)?;
                if let Some(arr) = doc.as_array() {
                    partials.extend(arr.iter().cloned());
                } else if doc.get("ok") == Some(&Value::Bool(true)) && doc.get("result").is_some() {
                    partials.push(doc["result"].clone());
                } else {
                    partials.push(doc);
                }
            }
            emit(native_call(
                &mut session,
                json!({"op":"merge_partials","partials":partials}),
                &cancel,
            )?)?;
        }
        "inspect-geoparquet" => {
            let (positional, flags) = options(&args[1..])?;
            ensure!(
                positional.len() == 1 && flags.is_empty(),
                "inspect-geoparquet requires one GeoParquet path/URL and no extra flags"
            );
            #[cfg(feature = "geoparquet")]
            {
                let info = crate::geoparquet::inspect_geoparquet(&positional[0])?;
                emit(serde_json::to_value(info)?)?;
            }
            #[cfg(not(feature = "geoparquet"))]
            {
                bail!(
                    "skarve CLI was built without the 'geoparquet' Cargo feature (rebuild with --features geoparquet)"
                );
            }
        }
        "query-geoparquet" => {
            #[allow(unused_mut)]
            let (positional, mut flags) = options(&args[1..])?;
            ensure!(
                positional.len() == 1,
                "query-geoparquet requires one GeoParquet path/URL; see skarve --help"
            );
            #[cfg(feature = "geoparquet")]
            {
                use crate::vector_query::{VectorQuerySpec, query_geoparquet};
                let mut query = VectorQuerySpec {
                    source: positional[0].clone(),
                    geometry_column: flags.remove("--geometry-column"),
                    include_geometry: flags.remove("--no-geometry").is_none(),
                    crs: flags.remove("--crs"),
                    filter_crs: flags.remove("--filter-crs"),
                    reproject_filter: flags.remove("--reproject").is_some(),
                    output: flags.remove("--output"),
                    prune_row_groups: flags.remove("--no-prune").is_none(),
                    prune_pages: flags.remove("--no-page-prune").is_none(),
                    ..Default::default()
                };
                if let Some(cols) = flags.remove("--columns") {
                    query.columns = Some(
                        cols.split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_owned)
                            .collect(),
                    );
                }
                if let Some(bb_str) = flags.remove("--bbox") {
                    let nums: Vec<f64> = bb_str
                        .split(',')
                        .map(|s| s.trim().parse::<f64>())
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    ensure!(
                        nums.len() == 4,
                        "--bbox requires four comma-separated numbers xmin,ymin,xmax,ymax"
                    );
                    query.bbox = Some([nums[0], nums[1], nums[2], nums[3]]);
                }
                if let Some(poly_path) = flags.remove("--polygon") {
                    if poly_path.to_ascii_lowercase().ends_with(".wkb") {
                        let mut bytes = Vec::new();
                        File::open(&poly_path)?
                            .take(COMMAND_LIMIT + 1)
                            .read_to_end(&mut bytes)?;
                        ensure!(
                            bytes.len() as u64 <= COMMAND_LIMIT,
                            "WKB polygon file exceeds 4 MiB CLI limit"
                        );
                        query.polygon = Some(crate::geometry::wkb_to_value(&bytes));
                    } else {
                        let doc = read_json(&poly_path)?;
                        query.polygon = Some(if doc["type"] == "Feature" {
                            doc["geometry"].clone()
                        } else {
                            doc
                        });
                    }
                }
                if let Some(lim) = flags.remove("--limit") {
                    query.limit = Some(lim.parse()?);
                }
                if let Some(bs) = flags.remove("--batch-size") {
                    query.batch_size = bs.parse()?;
                }
                if let Some(gap) = flags.remove("--coalesce-gap-bytes") {
                    query.coalesce_gap_bytes = gap.parse()?;
                }
                if let Some(lvl) = flags.remove("--zstd-level") {
                    query.zstd_level = lvl.parse()?;
                }
                ensure!(
                    flags.is_empty(),
                    "unknown query-geoparquet option(s): {:?}",
                    flags.keys().collect::<Vec<_>>()
                );
                let res = query_geoparquet(&mut session, &query, &cancel)?;
                return emit(serde_json::to_value(res.metrics)?);
            }
            #[cfg(not(feature = "geoparquet"))]
            {
                let _ = flags;
                bail!(
                    "skarve CLI was built without the 'geoparquet' Cargo feature (rebuild with --features geoparquet)"
                );
            }
        }
        "inspect" | "measure" | "carve-partial" | "prepare" | "batch" | "open" | "register" => {
            let (positional, mut flags) = options(&args[1..])?;
            if command == "batch" {
                if positional.len() == 2 {
                    #[cfg(feature = "geoparquet")]
                    {
                        use crate::geoparquet::{
                            ExecutionStrategy, GeoParquetJob, cleave_geoparquet,
                        };
                        let mut job = GeoParquetJob {
                            raster: positional[0].clone(),
                            zones: positional[1].clone(),
                            geometry_column: flags.remove("--geometry-column"),
                            id_column: flags.remove("--id"),
                            crs: flags.remove("--crs"),
                            reproject: flags.remove("--reproject").is_some(),
                            allow_rotated: flags.remove("--allow-rotated").is_some(),
                            output: flags.remove("--output"),
                            include_geometry: flags.remove("--include-geometry").is_some(),
                            prune_row_groups: flags.remove("--no-prune").is_none(),
                            prune_pages: flags.remove("--no-page-prune").is_none(),
                            ..Default::default()
                        };
                        if let Some(pt) = flags.remove("--passthrough") {
                            job.passthrough_columns = pt
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned)
                                .collect();
                        }
                        if let Some(st) = flags
                            .remove("--stats")
                            .or_else(|| flags.remove("--metrics"))
                            .or_else(|| flags.remove("--statistics"))
                        {
                            job.statistics = st
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned)
                                .collect();
                        }
                        if let Some(b) = flags.remove("--bands") {
                            job.bands = b
                                .split(',')
                                .map(str::parse::<usize>)
                                .collect::<std::result::Result<Vec<_>, _>>()?;
                        }
                        if let Some(bs) = flags.remove("--batch-size") {
                            job.batch_size = bs.parse()?;
                        }
                        if let Some(wb) = flags.remove("--working-bytes") {
                            job.budget.working_bytes = wb.parse()?;
                        }
                        if let Some(gb) = flags.remove("--geometry-bytes") {
                            job.budget.geometry_bytes = gb.parse()?;
                        }
                        if let Some(gap) = flags.remove("--coalesce-gap-bytes") {
                            job.coalesce_gap_bytes = gap.parse()?;
                        }
                        if let Some(lvl) = flags.remove("--zstd-level") {
                            job.zstd_level = lvl.parse()?;
                        }
                        if let Some(strat) = flags.remove("--strategy") {
                            job.strategy = match strat.as_str() {
                                "auto" => ExecutionStrategy::Auto,
                                "shared_scan" | "shared" => ExecutionStrategy::SharedScan,
                                "streaming" | "stream" => ExecutionStrategy::Streaming,
                                "hybrid_spatial" | "hybrid" => ExecutionStrategy::HybridSpatial,
                                other => bail!(
                                    "unknown --strategy '{other}' (expected auto, shared_scan, streaming, or hybrid_spatial)"
                                ),
                            };
                        }
                        ensure!(
                            flags.is_empty(),
                            "unknown cleave GeoParquet option(s): {:?}",
                            flags.keys().collect::<Vec<_>>()
                        );
                        ensure!(
                            job.output.is_some(),
                            "skarve cleave RASTER ZONES.parquet requires --output OUT.parquet"
                        );
                        let res = cleave_geoparquet(&mut session, &job, false, &cancel)?;
                        return emit(serde_json::to_value(res.metrics)?);
                    }
                    #[cfg(not(feature = "geoparquet"))]
                    {
                        bail!(
                            "skarve CLI was built without the 'geoparquet' Cargo feature (rebuild with --features geoparquet)"
                        );
                    }
                }
                ensure!(
                    positional.len() == 1,
                    "cleave requires either JOB.json or RASTER ZONES.parquet --output OUT.parquet"
                );
                let max_rows = flags
                    .remove("--max-rows")
                    .unwrap_or_else(|| "128".into())
                    .parse()?;
                ensure!(flags.is_empty(), "unknown batch option");
                return batch(&mut session, read_json(&positional[0])?, max_rows, &cancel);
            }
            let count = if matches!(command, "measure" | "carve-partial" | "prepare") {
                2
            } else {
                1
            };
            ensure!(
                positional.len() == count,
                "{command} requires {count} positional argument(s); see skarve --help"
            );
            let mut source_spec = spec(&positional[0])?;
            if flags.remove("--allow-rotated").is_some() {
                source_spec["allow_rotated"] = true.into();
            }
            let mut query = json!({"source":"cli"});
            match command {
                "measure" | "carve-partial" => {
                    query["op"] = if command == "carve-partial" {
                        "carve_partial".into()
                    } else {
                        "measure_source".into()
                    };
                    if positional[1].to_ascii_lowercase().ends_with(".wkb") {
                        let mut bytes = Vec::new();
                        File::open(&positional[1])?
                            .take(COMMAND_LIMIT + 1)
                            .read_to_end(&mut bytes)?;
                        ensure!(
                            bytes.len() as u64 <= COMMAND_LIMIT,
                            "WKB geometry file exceeds 4 MiB CLI limit"
                        );
                        query["geometry"] = crate::geometry::wkb_to_value(&bytes);
                    } else {
                        let geometry = read_json(&positional[1])?;
                        query["geometry"] = if geometry["type"] == "Feature" {
                            geometry["geometry"].clone()
                        } else {
                            geometry
                        };
                    }
                    query["crs"] = flags
                        .remove("--crs")
                        .ok_or_else(|| {
                            anyhow::anyhow!(
                                "{command} requires --crs; CRS is never inferred (pass --reproject to explicitly reproject)"
                            )
                        })?
                        .into();
                    if flags.remove("--reproject").is_some() {
                        query["reproject"] = true.into();
                    }
                    if command == "carve-partial"
                        && let Some(win) = flags.remove("--shard-window")
                    {
                        let nums = win
                            .split(',')
                            .map(str::parse::<usize>)
                            .collect::<std::result::Result<Vec<_>, _>>()?;
                        ensure!(
                            nums.len() == 4,
                            "--shard-window requires four comma-separated integers x,y,w,h"
                        );
                        query["shard_window"] = json!([nums[0], nums[1], nums[2], nums[3]]);
                    }
                    if command == "carve-partial"
                        && let Some(id) = flags.remove("--dataset-id")
                    {
                        query["dataset_id"] = id.into();
                    }
                    if let Some(metrics) = flags.remove("--metrics") {
                        ensure!(
                            !flags.contains_key("--statistics"),
                            "--metrics and --statistics are mutually exclusive"
                        );
                        flags.insert("--statistics".into(), metrics);
                    }
                    for (flag, field) in [("--bands", "bands"), ("--statistics", "statistics")] {
                        if let Some(value) = flags.remove(flag) {
                            query[field] = if field == "bands" {
                                serde_json::to_value(
                                    value
                                        .split(',')
                                        .map(str::parse::<usize>)
                                        .collect::<std::result::Result<Vec<_>, _>>()?,
                                )?
                            } else {
                                json!(value.split(',').collect::<Vec<_>>())
                            };
                        }
                    }
                    if command == "measure" {
                        if let Some(index) = flags.remove("--index") {
                            query["index"] = index.into();
                        }
                        for (flag, field) in [
                            ("--backend", "backend"),
                            ("--numerical-policy", "numerical_policy"),
                            ("--execution-envelope", "execution_envelope"),
                        ] {
                            if let Some(value) = flags.remove(flag) {
                                query[field] = json!(value);
                            }
                        }
                        if let Some(value) = flags.remove("--accepted-policies") {
                            query["accepted_policies"] =
                                json!(value.split(',').collect::<Vec<_>>());
                        }
                        if let Some(value) = flags.remove("--backend-options") {
                            query["backend_options"] = serde_json::from_str(&value)?;
                        }
                    }
                }
                "prepare" => {
                    query["op"] = "prepare_source".into();
                    query["index"] = positional[1].clone().into();
                    query["tile_edge"] = flags
                        .remove("--tile-edge")
                        .unwrap_or_else(|| "64".into())
                        .parse::<usize>()?
                        .into();
                    query["boundary_source"] = flags
                        .remove("--boundary-source")
                        .unwrap_or_else(|| "original".into())
                        .into();
                }
                _ => {
                    query["op"] = "source_info".into();
                }
            }
            ensure!(
                flags.is_empty(),
                "unknown option(s): {:?}",
                flags.keys().collect::<Vec<_>>()
            );
            native_call(
                &mut session,
                json!({"op":"register_source","id":"cli","spec":source_spec}),
                &cancel,
            )?;
            let result = native_call(&mut session, query, &cancel);
            let closed = native_call(
                &mut session,
                json!({"op":"close_source","source":"cli"}),
                &cancel,
            );
            emit(result?)?;
            closed?;
        }
        _ => bail!("unknown command {command}; run skarve --help"),
    }
    Ok(())
}
