//! Owned, synchronous Rust consumer interface over the ordinary engine protocol.
//!
//! Raster samples stay inside the readers and reducers. GeoJSON, query controls
//! and result metadata use `serde_json::Value`; no new numerical path is added.
use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// A cloneable cooperative cancellation signal. It does not terminate threads.
#[derive(Clone, Default)]
pub struct Cancellation(Arc<AtomicBool>);
impl Cancellation {
    /// Interrupt current work at the engine's next cancellation checkpoint.
    /// Cancellation stays set until [`Skarve::reset_cancellation`] is called.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Common native query controls. Band indexes are zero-based exposed bands.
#[derive(Clone, Default)]
pub struct CarveOptions {
    /// Empty selects every exposed band, in source order.
    pub bands: Vec<usize>,
    /// Empty uses the engine's default statistics. Unknown names are rejected.
    pub metrics: Vec<String>,
    /// If omitted, coordinates are asserted to use the source CRS.
    pub crs: Option<String>,
    /// Explicitly reproject the input zone from `crs` into the source CRS.
    /// Defaults to `false` (no silent reprojection).
    pub reproject: bool,
}

/// An owned engine session with one synchronous operation at a time.
///
/// A source or batch mutably borrows the session; Rust prevents its destruction
/// or another session operation while that handle is live. Dropping a handle
/// closes its native registration. For concurrency, use separate sessions and
/// bound their combined resources in the application.
#[derive(Default)]
pub struct Skarve {
    session: crate::session::Session,
    cancellation: Cancellation,
    sequence: u64,
}
impl Skarve {
    /// Create an empty session. No source is opened until [`Self::infuse`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Obtain a signal that another thread may set while this thread is working.
    pub fn cancellation(&self) -> Cancellation {
        self.cancellation.clone()
    }

    /// Clear cancellation between operations, after interrupted work has returned.
    pub fn reset_cancellation(&mut self) {
        self.cancellation.0.store(false, Ordering::Relaxed);
    }

    /// Execute an advanced ordinary protocol request.
    ///
    /// This retains the normal request-size and control-allocation reservation,
    /// unlike calling the expert low-level `Session::call` directly. Geometry and
    /// small controls cross JSON; source raster arrays do not. Unsupported fields
    /// and incompatible numerical policies are rejected by the existing engine.
    pub fn request(&mut self, request: Value) -> Result<Value> {
        self.call(request, false)
    }

    fn call(&mut self, request: Value, cleanup: bool) -> Result<Value> {
        let encoded = serde_json::to_string(&request)?;
        let uncancelled = AtomicBool::new(false);
        let cancel = if cleanup {
            &uncancelled
        } else {
            &self.cancellation.0
        };
        let response = crate::session::request(&mut self.session, &encoded, cancel);
        let mut envelope: Value =
            serde_json::from_str(&response).context("invalid native result envelope")?;
        ensure!(
            envelope["ok"] == true,
            "{}",
            envelope["error"]
                .as_str()
                .unwrap_or("native operation failed")
        );
        Ok(envelope["result"].take())
    }

    fn id(&mut self) -> Result<String> {
        self.sequence = self
            .sequence
            .checked_add(1)
            .context("session handle sequence exhausted")?;
        Ok(format!("__skarve_rust_{}", self.sequence))
    }

    /// Open a local TIFF/COG/SKV path or an allowed HTTPS location.
    ///
    /// The source reader detects SKV; explicit formats, identity pins, band maps,
    /// overviews and HTTP limits are available through [`Self::infuse_spec`].
    /// Applications must enforce their own source allowlist for untrusted users.
    pub fn infuse(&mut self, location: impl AsRef<str>) -> Result<Source<'_>> {
        self.infuse_spec(json!({"location":location.as_ref()}))
    }

    /// Open an explicit source specification using the ordinary installed schema.
    /// Locations and credentials are intentionally not exposed by `Debug`.
    pub fn infuse_spec(&mut self, spec: Value) -> Result<Source<'_>> {
        let id = self.id()?;
        let metadata = self.request(json!({"op":"register_source", "id":id, "spec":spec}))?;
        Ok(Source {
            engine: self,
            id,
            metadata,
            closed: false,
        })
    }

    /// Register an in-memory typed raster (`MemoryRasterSource`) directly into the session
    /// without serializing sample bytes through JSON.
    pub fn infuse_memory(
        &mut self,
        grid: crate::model::Grid,
        bands: Vec<crate::memory_source::MemoryBandInput>,
        allow_rotated: bool,
    ) -> Result<Source<'_>> {
        let id = self.id()?;
        let mem = crate::memory_source::MemoryRasterSource::new_cancellable(
            grid,
            bands,
            allow_rotated,
            &self.cancellation.0,
        )?;
        let metadata = self.session.register_memory_source(id.clone(), mem)?;
        Ok(Source {
            engine: self,
            id,
            metadata,
            closed: false,
        })
    }

    /// Merge the partial results of one zone (`carve_partial`) into its measurement; see
    /// [`crate::partial::merge_partials`] for what is refused and what `complete` means.
    pub fn merge_partials(&mut self, partials: &[Value]) -> Result<Value> {
        crate::partial::merge_partials(partials, &self.cancellation.0)
    }

    /// Execute a shared-scan batch `cleave` job directly into a columnar
    /// [`crate::arrow_abi::ColumnarBatchTable`] ready for Arrow C Data Interface export.
    pub fn cleave_columnar(
        &mut self,
        job: Value,
    ) -> Result<(crate::arrow_abi::ColumnarBatchTable, Value)> {
        self.session
            .cleave_columnar(job, None, &self.cancellation.0)
    }

    /// Inspect a local or remote GeoParquet 2.0 / 1.x file's schema, CRS, edge
    /// semantics, and per-row-group spatial statistics without decoding data pages.
    #[cfg(feature = "geoparquet")]
    pub fn inspect_geoparquet(&self, location: &str) -> Result<crate::geoparquet::GeoParquetInfo> {
        crate::geoparquet::inspect_geoparquet(location)
    }

    /// Execute a direct GeoParquet 2.0 / 1.x zonal statistics job against a raster.
    #[cfg(feature = "geoparquet")]
    pub fn cleave_geoparquet(
        &mut self,
        job: &crate::geoparquet::GeoParquetJob,
    ) -> Result<crate::geoparquet::GeoParquetResult> {
        crate::geoparquet::cleave_geoparquet(&mut self.session, job, false, &self.cancellation.0)
    }

    /// Execute a standalone GeoParquet 2.0 / 1.x spatial vector extraction query
    /// (bbox and/or exact polygon intersection, attribute projection, local or remote).
    #[cfg(feature = "geoparquet")]
    pub fn query_geoparquet(
        &mut self,
        query: &crate::vector_query::VectorQuerySpec,
    ) -> Result<crate::vector_query::VectorQueryResult> {
        crate::vector_query::query_geoparquet(&mut self.session, query, &self.cancellation.0)
    }

    /// Execute a multi-zone `zonal_stats` query on sources registered in this engine, optionally
    /// passing zones as a contiguous WKB byte buffer plus `i64` byte offsets (empty = missing).
    pub fn zonal_stats(
        &mut self,
        request: Value,
        wkb_zones: Option<(&[u8], &[i64])>,
    ) -> Result<crate::session::ZonalResult> {
        self.session
            .zonal_stats(request, wkb_zones, &self.cancellation.0)
    }

    /// Compile and register a reusable polygon coverage stencil bound to a pixel grid.
    pub fn prepare_zones(
        &mut self,
        request: Value,
        wkb_zones: Option<(&[u8], &[i64])>,
    ) -> Result<Value> {
        self.session
            .prepare_zones(request, wkb_zones, &self.cancellation.0)
    }

    /// Evaluate statistics against open rasters using a previously prepared coverage stencil.
    pub fn zonal_stats_plan(&mut self, request: Value) -> Result<crate::session::ZonalResult> {
        self.session.zonal_stats_plan(request, &self.cancellation.0)
    }

    /// Persist a prepared coverage stencil to a BLAKE3-checksummed `SKZP` file.
    pub fn save_zonal_plan(&mut self, plan: &str, path: impl AsRef<str>) -> Result<Value> {
        self.request(json!({"op": "save_zonal_plan", "plan": plan, "path": path.as_ref()}))
    }

    /// Load and validate a persisted `SKZP` coverage stencil into this engine session.
    pub fn load_zonal_plan(&mut self, id: &str, path: impl AsRef<str>) -> Result<Value> {
        self.request(json!({"op": "load_zonal_plan", "id": id, "path": path.as_ref()}))
    }

    /// Release a prepared coverage stencil and free its retained memory.
    pub fn close_zonal_plan(&mut self, plan: &str) -> Result<Value> {
        self.call(json!({"op": "close_zonal_plan", "plan": plan}), true)
    }

    /// Execute a shared-scan batch `cleave` job and return compact columnar JSON arrays.
    pub fn cleave_columns(&mut self, job: Value) -> Result<Value> {
        self.request(json!({"op": "cleave_columns", "job": job}))
    }

    /// Start a genuine shared-scan polygon × raster-slice job.
    ///
    /// `job` uses the documented `zones`, `slices`, `crs`, `options` and `budget`
    /// schema. Native pages are requested only when the iterator advances. No
    /// single-polygon operation is used to implement batching. A page remains
    /// owned by the caller; retaining all pages requires caller memory budgeting.
    pub fn cleave(&mut self, job: Value, max_rows: usize) -> Result<Batch<'_>> {
        ensure!(
            (1..=4096).contains(&max_rows),
            "max_rows must be in 1..4096"
        );
        let id = self.id()?;
        self.request(json!({"op":"start_job", "id":id, "job":job}))?;
        Ok(Batch {
            engine: self,
            id,
            max_rows,
            complete: false,
            closed: false,
        })
    }
}

/// A registered source borrowing its engine until closed or dropped.
pub struct Source<'a> {
    engine: &'a mut Skarve,
    id: String,
    metadata: Value,
    closed: bool,
}
impl Source<'_> {
    /// Metadata observed on source registration; use [`Self::inspect`] to verify
    /// the source generation again and obtain current diagnostics.
    pub fn metadata(&self) -> &Value {
        &self.metadata
    }

    /// Recheck source identity and obtain metadata/access diagnostics.
    pub fn inspect(&mut self) -> Result<Value> {
        self.engine
            .request(json!({"op":"source_info", "source":self.id}))
    }

    /// Read original scalar bytes and independent masks into caller-owned storage.
    /// Returned descriptors identify little-endian values and masks in `output`.
    /// Both caller storage and reader scratch count against `working_bytes`.
    /// No normalization, masking, resampling, or reduction is performed.
    pub fn read_window(
        &mut self,
        window: [usize; 4],
        bands: Vec<usize>,
        output: &mut [u8],
        working_bytes: usize,
    ) -> Result<Value> {
        let source = self.engine.session.reader(&self.id)?;
        ensure!(
            working_bytes
                .checked_add(source.retained_memory_bound())
                .is_some_and(|n| n <= self.engine.session.available()),
            "insufficient session source window memory"
        );
        crate::source_buffer::read(
            source,
            &crate::source_buffer::Request {
                source: self.id.clone(),
                window,
                bands,
                working_bytes,
            },
            output,
            &self.engine.cancellation.0,
        )
    }

    /// Compute native fractional statistics without preparing or converting data.
    pub fn carve(&mut self, zone: &Value, options: &CarveOptions) -> Result<Value> {
        let mut request = json!({"bands":options.bands});
        if !options.metrics.is_empty() {
            request["statistics"] = json!(options.metrics);
        }
        if let Some(crs) = &options.crs {
            request["crs"] = json!(crs);
        } else if options.reproject {
            anyhow::bail!("reproject=true requires an explicit CarveOptions.crs");
        }
        if options.reproject {
            request["reproject"] = json!(true);
        }
        self.carve_with_options(zone, request)
    }

    /// Measure one part of a zone, the whole of this source or an `[x, y, w, h]` window of it,
    /// for `Skarve::merge_partials`.
    ///
    /// Workers that read separate copies of one raster also need a common `dataset_id`. Pass it
    /// with the other fields of the `carve_partial` operation through `Skarve::request`.
    pub fn carve_partial(
        &mut self,
        zone: &Value,
        options: &CarveOptions,
        shard_window: Option<[usize; 4]>,
    ) -> Result<Value> {
        let mut request = json!({
            "op": "carve_partial",
            "source": self.id,
            "geometry": zone,
            "bands": options.bands,
        });
        if !options.metrics.is_empty() {
            request["statistics"] = json!(options.metrics);
        }
        if let Some(crs) = &options.crs {
            request["crs"] = json!(crs);
        } else if options.reproject {
            anyhow::bail!("reproject=true requires an explicit CarveOptions.crs");
        }
        if options.reproject {
            request["reproject"] = json!(true);
        }
        if let Some(win) = shard_window {
            request["shard_window"] = json!(win);
        }
        self.engine.request(request)
    }

    /// Query with advanced options, including explicitly selected backend/policy.
    /// The engine validates eligibility; this function never silently translates
    /// policies or removes unknown fields.
    pub fn carve_with_options(&mut self, zone: &Value, mut options: Value) -> Result<Value> {
        let object = options
            .as_object_mut()
            .context("query options must be an object")?;
        ensure!(
            !object.contains_key("op")
                && !object.contains_key("source")
                && !object.contains_key("geometry"),
            "query options cannot override operation, source or geometry"
        );
        object.insert("op".into(), json!("measure_source"));
        object.insert("source".into(), json!(self.id));
        object.insert("geometry".into(), zone.clone());
        if !object.contains_key("crs") {
            let crs = self.metadata["metadata"]["grid"]["crs"]
                .as_str()
                .ok_or_else(|| anyhow!("source CRS is missing"))?;
            object.insert("crs".into(), json!(crs));
        }
        self.engine.request(options)
    }

    /// Compile this exact supported source view to self-contained lossless SKV.
    /// Existing output paths are rejected. The original is not needed to serve
    /// the completed SKV; format/writer behavior is unchanged.
    pub fn compile(
        &mut self,
        output: impl AsRef<str>,
        options: &crate::skv::CompileOptions,
    ) -> Result<Value> {
        self.engine
            .request(json!({"op":"compile_source", "source":self.id,
                                   "output":output.as_ref(), "options":options}))
    }

    /// Export a checksummed, credential-free `SKHD` v1 metadata header snapshot as raw bytes
    /// for zero-RTT cold opens on remote GeoTIFF/COG and SKV sources.
    pub fn export_header(
        &mut self,
        max_bytes: Option<usize>,
        include_directory: bool,
    ) -> Result<Vec<u8>> {
        use base64::Engine as _;
        let mut req = json!({
            "op": "export_header",
            "source": self.id,
            "include_directory": include_directory,
        });
        if let Some(limit) = max_bytes {
            req["max_bytes"] = json!(limit);
        }
        let result = self.engine.request(req)?;
        let b64 = result["header_base64"]
            .as_str()
            .ok_or_else(|| anyhow!("missing header_base64 in export_header response"))?;
        base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|err| anyhow!("invalid base64 returned by export_header: {err}"))
    }

    /// Atomically write an `SKHD` v1 metadata header snapshot to disk and return its metadata.
    pub fn export_header_to_path(
        &mut self,
        path: impl AsRef<str>,
        max_bytes: Option<usize>,
        include_directory: bool,
    ) -> Result<Value> {
        let mut req = json!({
            "op": "export_header",
            "source": self.id,
            "path": path.as_ref(),
            "include_directory": include_directory,
        });
        if let Some(limit) = max_bytes {
            req["max_bytes"] = json!(limit);
        }
        self.engine.request(req)
    }

    /// Close deterministically and report any native cleanup error.
    pub fn close(mut self) -> Result<()> {
        self.close_inner()
    }
    fn close_inner(&mut self) -> Result<()> {
        if !self.closed {
            self.engine
                .call(json!({"op":"close_source", "source":self.id}), true)?;
            self.closed = true;
        }
        Ok(())
    }
}
impl Drop for Source<'_> {
    fn drop(&mut self) {
        let _ = self.close_inner();
    }
}

/// Backpressured pages from the engine's bounded shared batch executor.
/// Dropping early releases the job. After the first error no further work runs.
pub struct Batch<'a> {
    engine: &'a mut Skarve,
    id: String,
    max_rows: usize,
    complete: bool,
    closed: bool,
}
impl Batch<'_> {
    /// Cancel consumption and release the job, reporting cleanup failure.
    pub fn close(mut self) -> Result<()> {
        self.close_inner()
    }
    fn close_inner(&mut self) -> Result<()> {
        if !self.closed {
            self.engine
                .call(json!({"op":"close_job", "id":self.id}), true)?;
            self.closed = true;
        }
        Ok(())
    }
}
impl Iterator for Batch<'_> {
    type Item = Result<Value>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.complete || self.closed {
            return None;
        }
        let result = self.engine.request(json!({"op":"next_job", "id":self.id,
            "max_rows":self.max_rows, "include_checkpoint":true}));
        self.complete = result
            .as_ref()
            .map_or(true, |page| page["complete"] == true);
        if self.complete {
            let cleanup = self.close_inner();
            if result.is_ok() {
                if let Err(error) = cleanup {
                    return Some(Err(error));
                }
            }
        }
        Some(result)
    }
}
impl std::iter::FusedIterator for Batch<'_> {}
impl Drop for Batch<'_> {
    fn drop(&mut self) {
        let _ = self.close_inner();
    }
}
