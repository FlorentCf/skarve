//! Skarve computes raster statistics for GeoJSON polygons with explicit numerical
//! policies and bounded source access. Start with [`Skarve`], [`Source`] and
//! [`CarveOptions`]. The native grid planar fractional policy is the default.
//!
//! The Cargo package is `skarve`; the library target remains `raster_engine` to
//! preserve existing Rust imports and the C ABI. See `docs/rust.md` for tested
//! external-consumer examples and the supported native dependency environment.
//!
//! Internal modules remain public for compatibility, but the branded facade is
//! the recommended alpha consumer API. Advanced requests retain the same strict
//! validation and resource admission as the Python, Node and CLI interfaces.

#![doc = include_str!("../docs/rust.md")]

pub mod api;
pub use api::{Batch, Cancellation, CarveOptions, Skarve, Source};

pub mod aggregate;
pub mod arrow_abi;
pub mod backend;
pub mod batch;
pub mod bulk;
pub mod coverage;
pub mod cumulative;
pub mod exactextract;
pub mod exactextract_job;
pub mod expression;
pub mod geometry;
#[cfg(feature = "geoparquet")]
pub mod geoparquet;
#[cfg(feature = "geoparquet")]
pub mod geoparquet_io;
pub mod hierarchy;
pub mod io;
pub mod joint_plan;
pub mod memory_source;
pub mod model;
pub mod mosaic_source;
pub mod ordered_source;
pub mod parallel;
pub mod partial;
pub mod persistent;
mod precise;
pub mod proj_native;
mod range_schedule;
pub mod reducers;
pub mod serving_profile;
pub mod session;
pub mod shared_rows;
pub mod skv;
pub mod source;
pub mod source_buffer;
pub mod spherical;
pub mod stored_summary;
pub mod streaming;
pub mod tile_cache;
pub(crate) mod typed_reduce;
#[cfg(feature = "geoparquet")]
pub mod vector_query;
pub mod zarr_native;

use std::{
    ffi::{CStr, CString, c_char},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
pub struct Handle {
    session: Mutex<session::Session>,
    cancel: AtomicBool,
    cancel_generation: AtomicU64,
}

#[unsafe(no_mangle)]
pub extern "C" fn re_new() -> *mut Handle {
    Box::into_raw(Box::new(Handle {
        session: Mutex::new(session::Session::default()),
        cancel: AtomicBool::new(false),
        cancel_generation: AtomicU64::new(0),
    }))
}

/// # Safety
/// handle must be a live re_new handle; input must be a valid NUL-terminated
/// string for the duration of this call. No concurrent re_drop is permitted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_call(handle: *mut Handle, input: *const c_char) -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        if handle.is_null() || input.is_null() {
            return "{\"ok\":false,\"error\":\"null handle/input\"}".to_string();
        }
        let h = unsafe { &*handle };
        let text = unsafe { CStr::from_ptr(input) }.to_str();
        let mut session = match h.session.try_lock() {
            Ok(s) => s,
            Err(_) => return "{\"ok\":false,\"error\":\"session busy or poisoned\"}".to_string(),
        };
        // cancellation remains sticky until the next completed call; only reset
        // before starting while session ownership prevents concurrent work.
        h.cancel.store(false, Ordering::Relaxed);
        match text {
            Ok(s) => session::request(&mut session, s, &h.cancel),
            Err(_) => "{\"ok\":false,\"error\":\"input is not UTF-8\"}".to_string(),
        }
    })
    .unwrap_or_else(|_| "{\"ok\":false,\"error\":\"native panic contained\"}".to_string());
    CString::new(result)
        .expect("JSON contains no NUL")
        .into_raw()
}

/// Register an in-memory typed raster (`SkarveMemoryRasterC`, copied or pinned zero-copy)
/// directly into `handle` under `id`, returning a JSON result envelope freed with `re_free_string`.
///
/// # Safety
/// `handle` must be a live `re_new` handle; `id` must be a valid NUL-terminated UTF-8 string;
/// `raster` must point to a valid `SkarveMemoryRasterC` descriptor whose referenced buffers
/// stay valid (and immutable through `close_source` / `re_drop` when `mode == SKARVE_MEMORY_MODE_PINNED`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_register_memory_source(
    handle: *mut Handle,
    id: *const c_char,
    raster: *const memory_source::SkarveMemoryRasterC,
) -> *mut c_char {
    let result: anyhow::Result<serde_json::Value> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            anyhow::ensure!(
                !handle.is_null() && !id.is_null() && !raster.is_null(),
                "null handle/id/raster pointer"
            );
            let h = unsafe { &*handle };
            let mut session = h
                .session
                .try_lock()
                .map_err(|_| anyhow::anyhow!("session busy or poisoned"))?;
            h.cancel.store(false, Ordering::Relaxed);
            let id_str = unsafe { CStr::from_ptr(id) }
                .to_str()
                .map_err(|_| anyhow::anyhow!("source id is not valid UTF-8"))?
                .to_owned();
            let mem_source =
                unsafe { memory_source::MemoryRasterSource::from_c_descriptor(raster, &h.cancel) }?;
            session.register_memory_source(id_str, mem_source)
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("native panic contained")));
    let envelope = match result {
        Ok(v) => serde_json::json!({"ok": true, "result": v}),
        Err(e) => serde_json::json!({"ok": false, "error": format!("{e:#}")}),
    };
    CString::new(envelope.to_string())
        .expect("JSON contains no NUL")
        .into_raw()
}

/// Execute a batch `cleave` job and export the results directly into Apache Arrow C Data Interface
/// `ArrowArray` + `ArrowSchema` structs (`"+s"` struct/RecordBatch).
/// Returns a JSON metadata envelope freed with `re_free_string`.
///
/// # Safety
/// `handle` must be a live `re_new` handle; `job_json` must be a valid NUL-terminated UTF-8 JSON string;
/// `out_array` and `out_schema` must point to writable `ArrowArray` and `ArrowSchema` structs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_cleave_arrow(
    handle: *mut Handle,
    job_json: *const c_char,
    out_array: *mut arrow_abi::ArrowArray,
    out_schema: *mut arrow_abi::ArrowSchema,
) -> *mut c_char {
    unsafe {
        re_cleave_arrow_wkb(
            handle,
            job_json,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            out_array,
            out_schema,
        )
    }
}

/// Execute a batch `cleave` job where input polygon zones may optionally be imported zero-JSON
/// from an Arrow C Data Interface WKB binary column (`zones_array` + `zones_schema`), exporting
/// the output directly into `out_array` + `out_schema` (`"+s"` RecordBatch).
///
/// # Safety
/// Same safety invariants as `re_cleave_arrow`; when `zones_array` and `zones_schema` are non-null,
/// they must point to a valid live Arrow Binary (`"z"`) or LargeBinary (`"Z"`) WKB column.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_cleave_arrow_wkb(
    handle: *mut Handle,
    job_json: *const c_char,
    zones_array: *const arrow_abi::ArrowArray,
    zones_schema: *const arrow_abi::ArrowSchema,
    id_prefix: *const c_char,
    out_array: *mut arrow_abi::ArrowArray,
    out_schema: *mut arrow_abi::ArrowSchema,
) -> *mut c_char {
    let result: anyhow::Result<serde_json::Value> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            anyhow::ensure!(
                !handle.is_null()
                    && !job_json.is_null()
                    && !out_array.is_null()
                    && !out_schema.is_null(),
                "null handle/job_json/out_array/out_schema pointer"
            );
            anyhow::ensure!(
                zones_array.is_null() == zones_schema.is_null(),
                "zones_array and zones_schema must both be null or both be non-null"
            );
            let h = unsafe { &*handle };
            let mut session = h
                .session
                .try_lock()
                .map_err(|_| anyhow::anyhow!("session busy or poisoned"))?;
            h.cancel.store(false, Ordering::Relaxed);
            let text = unsafe { CStr::from_ptr(job_json) }
                .to_str()
                .map_err(|_| anyhow::anyhow!("job_json is not valid UTF-8"))?;
            anyhow::ensure!(
                text.len() <= 64 * 1024 * 1024,
                "job_json exceeds 64 MiB protocol limit"
            );
            let job_val: serde_json::Value = serde_json::from_str(text)?;
            let wkb_zones = if !zones_array.is_null() {
                let prefix = if id_prefix.is_null() {
                    "z"
                } else {
                    unsafe { CStr::from_ptr(id_prefix) }
                        .to_str()
                        .map_err(|_| anyhow::anyhow!("id_prefix is not valid UTF-8"))?
                };
                Some(unsafe {
                    arrow_abi::import_wkb_zones_from_arrow(
                        zones_array,
                        zones_schema,
                        prefix,
                        1_000_000,
                    )
                }?)
            } else {
                None
            };
            let (table, info) = session.cleave_columnar(job_val, wkb_zones, &h.cancel)?;
            let rows = table.len();
            arrow_abi::export_table_to_arrow(table, out_array, out_schema)?;
            Ok(serde_json::json!({"rows": rows, "info": info}))
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("native panic contained")));
    let envelope = match result {
        Ok(v) => serde_json::json!({"ok": true, "result": v}),
        Err(e) => serde_json::json!({"ok": false, "error": format!("{e:#}")}),
    };
    CString::new(envelope.to_string())
        .expect("JSON contains no NUL")
        .into_raw()
}

/// Inspect a GeoParquet 2.0 / 1.x file's metadata, CRS, edge semantics, and
/// spatial statistics. Returns a JSON envelope freed with `re_free_string`.
///
/// # Safety
/// `location` must be a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_inspect_geoparquet(location: *const c_char) -> *mut c_char {
    let result: anyhow::Result<serde_json::Value> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            anyhow::ensure!(!location.is_null(), "null location pointer");
            let loc = unsafe { CStr::from_ptr(location) }
                .to_str()
                .map_err(|_| anyhow::anyhow!("location is not valid UTF-8"))?;
            #[cfg(feature = "geoparquet")]
            {
                let info = geoparquet::inspect_geoparquet(loc)?;
                Ok(serde_json::to_value(info)?)
            }
            #[cfg(not(feature = "geoparquet"))]
            {
                let _ = loc;
                anyhow::bail!("native library was built without the 'geoparquet' Cargo feature");
            }
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("native panic contained")));
    let envelope = match result {
        Ok(v) => serde_json::json!({"ok": true, "result": v}),
        Err(e) => serde_json::json!({"ok": false, "error": format!("{e:#}")}),
    };
    CString::new(envelope.to_string())
        .expect("JSON contains no NUL")
        .into_raw()
}

/// Execute a direct GeoParquet 2.0 / 1.x zonal statistics job.
/// When `out_array` and `out_schema` are non-null (and `job.output` is omitted),
/// exports the resulting statistics table via Apache Arrow C Data Interface.
/// Returns a JSON envelope containing `metrics` freed with `re_free_string`.
///
/// # Safety
/// `handle` must be a live `re_new` handle; `job_json` must be valid NUL-terminated UTF-8;
/// `out_array` and `out_schema` must both be null or both point to writable Arrow C structs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_cleave_geoparquet(
    handle: *mut Handle,
    job_json: *const c_char,
    out_array: *mut arrow_abi::ArrowArray,
    out_schema: *mut arrow_abi::ArrowSchema,
) -> *mut c_char {
    let result: anyhow::Result<serde_json::Value> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            anyhow::ensure!(
                !handle.is_null() && !job_json.is_null(),
                "null handle/job_json pointer"
            );
            anyhow::ensure!(
                out_array.is_null() == out_schema.is_null(),
                "out_array and out_schema must both be null or both be non-null"
            );
            #[cfg(feature = "geoparquet")]
            {
                let h = unsafe { &*handle };
                let mut session = h
                    .session
                    .try_lock()
                    .map_err(|_| anyhow::anyhow!("session busy or poisoned"))?;
                h.cancel.store(false, Ordering::Relaxed);
                let text = unsafe { CStr::from_ptr(job_json) }
                    .to_str()
                    .map_err(|_| anyhow::anyhow!("job_json is not valid UTF-8"))?;
                let job: geoparquet::GeoParquetJob = serde_json::from_str(text)?;
                let want_arrow = !out_array.is_null();
                let res = geoparquet::cleave_geoparquet(&mut session, &job, want_arrow, &h.cancel)?;
                if want_arrow {
                    if let Some(table) = res.columnar {
                        arrow_abi::export_table_to_arrow(table, out_array, out_schema)?;
                    } else {
                        geoparquet_io::export_batches_to_arrow(
                            &res.schema,
                            &res.batches,
                            out_array,
                            out_schema,
                        )?;
                    }
                }
                Ok(serde_json::json!({ "metrics": res.metrics }))
            }
            #[cfg(not(feature = "geoparquet"))]
            {
                anyhow::bail!("native library was built without the 'geoparquet' Cargo feature");
            }
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("native panic contained")));
    let envelope = match result {
        Ok(v) => serde_json::json!({"ok": true, "result": v}),
        Err(e) => serde_json::json!({"ok": false, "error": format!("{e:#}")}),
    };
    CString::new(envelope.to_string())
        .expect("JSON contains no NUL")
        .into_raw()
}

/// Execute a standalone GeoParquet 2.0 / 1.x spatial vector extraction query
/// (independent of raster inputs). When `out_array` and `out_schema` are
/// non-null (and `query.output` is omitted), exports the matching features via
/// Apache Arrow C Data Interface preserving `geoarrow.wkb` extension metadata.
/// Returns a JSON envelope containing `metrics` freed with `re_free_string`.
///
/// # Safety
/// `handle` must be a live `re_new` handle; `query_json` must be valid
/// NUL-terminated UTF-8; `out_array` and `out_schema` must both be null or both
/// point to writable Arrow C structs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_query_geoparquet(
    handle: *mut Handle,
    query_json: *const c_char,
    out_array: *mut arrow_abi::ArrowArray,
    out_schema: *mut arrow_abi::ArrowSchema,
) -> *mut c_char {
    let result: anyhow::Result<serde_json::Value> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            anyhow::ensure!(
                !handle.is_null() && !query_json.is_null(),
                "null handle/query_json pointer"
            );
            anyhow::ensure!(
                out_array.is_null() == out_schema.is_null(),
                "out_array and out_schema must both be null or both be non-null"
            );
            #[cfg(feature = "geoparquet")]
            {
                let h = unsafe { &*handle };
                let mut session = h
                    .session
                    .try_lock()
                    .map_err(|_| anyhow::anyhow!("session busy or poisoned"))?;
                h.cancel.store(false, Ordering::Relaxed);
                let text = unsafe { CStr::from_ptr(query_json) }
                    .to_str()
                    .map_err(|_| anyhow::anyhow!("query_json is not valid UTF-8"))?;
                let query: vector_query::VectorQuerySpec = serde_json::from_str(text)?;
                let want_arrow = !out_array.is_null();
                let res = vector_query::query_geoparquet(&mut session, &query, &h.cancel)?;
                if want_arrow {
                    geoparquet_io::export_batches_to_arrow(
                        &res.schema,
                        &res.batches,
                        out_array,
                        out_schema,
                    )?;
                }
                Ok(serde_json::json!({ "metrics": res.metrics }))
            }
            #[cfg(not(feature = "geoparquet"))]
            {
                anyhow::bail!("native library was built without the 'geoparquet' Cargo feature");
            }
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("native panic contained")));
    let envelope = match result {
        Ok(v) => serde_json::json!({"ok": true, "result": v}),
        Err(e) => serde_json::json!({"ok": false, "error": format!("{e:#}")}),
    };
    CString::new(envelope.to_string())
        .expect("JSON contains no NUL")
        .into_raw()
}

/// # Safety
/// handle must remain live until all re_call/re_cancel invocations complete.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_cancel(handle: *mut Handle) {
    if !handle.is_null() {
        unsafe { &*handle }
            .cancel_generation
            .fetch_add(1, Ordering::AcqRel);
        unsafe { &*handle }.cancel.store(true, Ordering::Relaxed);
    }
}
/// # Safety
/// ptr must be an unfreed pointer returned by re_call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}
/// # Safety
/// handle must be from re_new, not freed and have no calls in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn re_drop(handle: *mut Handle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
