//! Thread-safe, bounded LRU reader & session cache for interactive SQL queries.
//!
//! Preserves Skarve's non-negotiable immutable source identity invariant:
//! every checked-out cached session runs `source_info` (`verify_immutable()`)
//! before reuse; mutated or invalidated readers are immediately quarantined
//! and dropped, never serving stale data.

use anyhow::{Result, bail, ensure};
use raster_engine::{Handle, Skarve, re_call, re_drop, re_free_string, re_new};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    ffi::{CStr, CString},
    path::Path,
    sync::{LazyLock, Mutex},
};

const MAX_CACHED_RASTERS: usize = 16;
const MAX_SESSIONS_PER_RASTER: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub raster: String,
    pub header_cache_path: Option<String>,
    pub allow_http: bool,
}

/// Build the Skarve `SourceSpec` JSON for a raster path/URL, attaching optional
/// `SKHD` v1 header cache and strictly opt-in `allow_http` when applicable.
pub fn build_source_spec(raster: &str, header_cache_dir: Option<&str>, allow_http: bool) -> Value {
    let mut spec = json!({ "location": raster });
    let is_remote = raster.starts_with("http://")
        || raster.starts_with("https://")
        || raster.starts_with("s3://")
        || raster.starts_with("gs://")
        || raster.starts_with("az://");
    if is_remote {
        let mut http_obj = serde_json::Map::new();
        if allow_http && raster.starts_with("http://") {
            http_obj.insert("allow_http".to_owned(), Value::Bool(true));
        }
        if let Some(hcp) = resolve_header_cache_path(raster, header_cache_dir) {
            http_obj.insert("header_cache_path".to_owned(), Value::String(hcp));
        }
        if !http_obj.is_empty() {
            spec["http"] = Value::Object(http_obj);
        }
    }
    spec
}

/// Deterministic credential-free `.skhd` filename inside `dir` for a remote raster URL.
pub fn header_cache_file_path(raster: &str, dir: &str) -> std::path::PathBuf {
    let clean = raster.split('?').next().unwrap_or(raster);
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in clean.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Path::new(dir).join(format!("skarve_{hash:016x}.skhd"))
}

pub fn resolve_header_cache_path(raster: &str, header_cache_dir: Option<&str>) -> Option<String> {
    let dir = header_cache_dir.map(str::trim).filter(|s| !s.is_empty())?;
    let is_remote = raster.starts_with("http://")
        || raster.starts_with("https://")
        || raster.starts_with("s3://")
        || raster.starts_with("gs://")
        || raster.starts_with("az://");
    if !is_remote {
        return None;
    }
    let candidate = header_cache_file_path(raster, dir);
    if candidate.is_file() {
        Some(candidate.to_string_lossy().into_owned())
    } else {
        None
    }
}

/* ---------- Pooled `Skarve` engine (for direct-Rust `zonal_stats`) ---------- */

/// Wrapper allowing exclusively-owned `Skarve` instances holding only `register_source`
/// (`Arc<dyn WindowSource + Send + Sync>`) readers to move between DuckDB worker threads.
/// Safety invariant: pooled `Skarve` instances never call legacy non-`Send` `register_file`.
pub struct SendSkarve(pub Skarve);
unsafe impl Send for SendSkarve {}

struct SkarveBucket {
    idle: Vec<SendSkarve>,
    hits: i64,
    misses: i64,
}

struct SkarvePoolInner {
    order: VecDeque<CacheKey>,
    buckets: HashMap<CacheKey, SkarveBucket>,
}

static SKARVE_POOL: LazyLock<Mutex<SkarvePoolInner>> = LazyLock::new(|| {
    Mutex::new(SkarvePoolInner {
        order: VecDeque::new(),
        buckets: HashMap::new(),
    })
});

pub struct PooledSkarve {
    key: CacheKey,
    pub engine: Option<SendSkarve>,
    cache_enabled: bool,
    healthy: bool,
}

impl PooledSkarve {
    pub fn checkout(
        raster: &str,
        header_cache_dir: Option<&str>,
        allow_http: bool,
        cache_enabled: bool,
    ) -> Result<Self> {
        let hcp = resolve_header_cache_path(raster, header_cache_dir);
        let key = CacheKey {
            raster: raster.to_owned(),
            header_cache_path: hcp.clone(),
            allow_http,
        };

        if cache_enabled {
            let candidate = {
                let mut guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                guard.buckets.get_mut(&key).and_then(|b| b.idle.pop())
            };
            if let Some(mut wrapped) = candidate {
                // Mandatory fail-closed immutability check before reusing a pooled reader.
                if wrapped
                    .0
                    .request(json!({"op": "source_info", "source": "r0"}))
                    .is_ok()
                {
                    let mut guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(b) = guard.buckets.get_mut(&key) {
                        b.hits += 1;
                    }
                    return Ok(Self {
                        key,
                        engine: Some(wrapped),
                        cache_enabled,
                        healthy: true,
                    });
                }
                // File changed or disappeared: quarantine stale session and flush siblings for this key.
                let mut guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(b) = guard.buckets.get_mut(&key) {
                    b.idle.clear();
                }
            }
        }

        // Cache miss (or caching disabled): open fresh Skarve session & register "r0".
        let mut engine = Skarve::new();
        let spec = build_source_spec(raster, header_cache_dir, allow_http);
        engine.request(json!({
            "op": "register_source",
            "id": "r0",
            "spec": spec,
        }))?;

        if cache_enabled {
            let mut guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
            if !guard.buckets.contains_key(&key) {
                while guard.order.len() >= MAX_CACHED_RASTERS {
                    if let Some(old_key) = guard.order.pop_front() {
                        guard.buckets.remove(&old_key);
                    }
                }
                guard.order.push_back(key.clone());
                guard.buckets.insert(
                    key.clone(),
                    SkarveBucket {
                        idle: Vec::new(),
                        hits: 0,
                        misses: 1,
                    },
                );
            } else if let Some(b) = guard.buckets.get_mut(&key) {
                b.misses += 1;
            }
        }

        Ok(Self {
            key,
            engine: Some(SendSkarve(engine)),
            cache_enabled,
            healthy: true,
        })
    }

    pub fn engine_mut(&mut self) -> &mut Skarve {
        &mut self.engine.as_mut().expect("pooled engine already taken").0
    }

    pub fn mark_unhealthy(&mut self) {
        self.healthy = false;
    }
}

impl Drop for PooledSkarve {
    fn drop(&mut self) {
        if self.cache_enabled && self.healthy {
            if let Some(engine) = self.engine.take() {
                let mut guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(bucket) = guard.buckets.get_mut(&self.key) {
                    if bucket.idle.len() < MAX_SESSIONS_PER_RASTER {
                        bucket.idle.push(engine);
                    }
                }
            }
        }
    }
}

/* ---------- Pooled C ABI `Handle` (for `re_read_source_window` point sampling) ---------- */

pub struct RawHandle(*mut Handle);
unsafe impl Send for RawHandle {}

impl Drop for RawHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { re_drop(self.0) };
            self.0 = std::ptr::null_mut();
        }
    }
}

pub fn handle_call_envelope(handle: *mut Handle, payload: &Value) -> Result<Value> {
    let encoded = CString::new(serde_json::to_string(payload)?)?;
    let raw = unsafe { re_call(handle, encoded.as_ptr()) };
    ensure!(!raw.is_null(), "re_call returned null");
    let txt = unsafe { CStr::from_ptr(raw) }.to_str()?.to_owned();
    unsafe { re_free_string(raw) };
    let env: Value = serde_json::from_str(&txt)?;
    if env["ok"] != Value::Bool(true) {
        bail!(
            "{}",
            env["error"].as_str().unwrap_or("skarve native call failed")
        );
    }
    Ok(env["result"].clone())
}

struct HandleBucket {
    idle: Vec<RawHandle>,
    hits: i64,
    misses: i64,
}

struct HandlePoolInner {
    order: VecDeque<CacheKey>,
    buckets: HashMap<CacheKey, HandleBucket>,
}

static HANDLE_POOL: LazyLock<Mutex<HandlePoolInner>> = LazyLock::new(|| {
    Mutex::new(HandlePoolInner {
        order: VecDeque::new(),
        buckets: HashMap::new(),
    })
});

pub struct PooledHandle {
    key: CacheKey,
    pub handle: Option<RawHandle>,
    cache_enabled: bool,
    healthy: bool,
}

impl PooledHandle {
    pub fn checkout(
        raster: &str,
        header_cache_dir: Option<&str>,
        allow_http: bool,
        cache_enabled: bool,
    ) -> Result<Self> {
        let hcp = resolve_header_cache_path(raster, header_cache_dir);
        let key = CacheKey {
            raster: raster.to_owned(),
            header_cache_path: hcp,
            allow_http,
        };

        if cache_enabled {
            let candidate = {
                let mut guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                guard.buckets.get_mut(&key).and_then(|b| b.idle.pop())
            };
            if let Some(raw) = candidate {
                if handle_call_envelope(raw.0, &json!({"op": "source_info", "source": "r0"}))
                    .is_ok()
                {
                    let mut guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(b) = guard.buckets.get_mut(&key) {
                        b.hits += 1;
                    }
                    return Ok(Self {
                        key,
                        handle: Some(raw),
                        cache_enabled,
                        healthy: true,
                    });
                }
                let mut guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(b) = guard.buckets.get_mut(&key) {
                    b.idle.clear();
                }
            }
        }

        let ptr = re_new();
        ensure!(!ptr.is_null(), "failed to allocate Skarve handle");
        let raw = RawHandle(ptr);
        let spec = build_source_spec(raster, header_cache_dir, allow_http);
        handle_call_envelope(
            raw.0,
            &json!({
                "op": "register_source",
                "id": "r0",
                "spec": spec,
            }),
        )?;

        if cache_enabled {
            let mut guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
            if !guard.buckets.contains_key(&key) {
                while guard.order.len() >= MAX_CACHED_RASTERS {
                    if let Some(old_key) = guard.order.pop_front() {
                        guard.buckets.remove(&old_key);
                    }
                }
                guard.order.push_back(key.clone());
                guard.buckets.insert(
                    key.clone(),
                    HandleBucket {
                        idle: Vec::new(),
                        hits: 0,
                        misses: 1,
                    },
                );
            } else if let Some(b) = guard.buckets.get_mut(&key) {
                b.misses += 1;
            }
        }

        Ok(Self {
            key,
            handle: Some(raw),
            cache_enabled,
            healthy: true,
        })
    }

    pub fn ptr(&self) -> *mut Handle {
        self.handle.as_ref().expect("handle already taken").0
    }

    pub fn mark_unhealthy(&mut self) {
        self.healthy = false;
    }
}

impl Drop for PooledHandle {
    fn drop(&mut self) {
        if self.cache_enabled && self.healthy {
            if let Some(raw) = self.handle.take() {
                let mut guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(bucket) = guard.buckets.get_mut(&self.key) {
                    if bucket.idle.len() < MAX_SESSIONS_PER_RASTER {
                        bucket.idle.push(raw);
                    }
                }
            }
        }
    }
}

/// Clear all cached raster sessions and handles; returns total evicted count.
pub fn clear_all_caches() -> i64 {
    let mut cleared = 0i64;
    {
        let mut guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
        for b in guard.buckets.values() {
            cleared += b.idle.len() as i64;
        }
        guard.buckets.clear();
        guard.order.clear();
    }
    {
        let mut guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
        for b in guard.buckets.values() {
            cleared += b.idle.len() as i64;
        }
        guard.buckets.clear();
        guard.order.clear();
    }
    cleared
}

/// Snapshot `(raster, kind, cached_handles, hits, misses)` for `skarve_cache_info()`.
pub fn cache_snapshot() -> Vec<(String, String, i64, i64, i64)> {
    let mut out = Vec::new();
    {
        let guard = SKARVE_POOL.lock().unwrap_or_else(|e| e.into_inner());
        for (k, b) in &guard.buckets {
            out.push((
                k.raster.clone(),
                "zonal_session".to_owned(),
                b.idle.len() as i64,
                b.hits,
                b.misses,
            ));
        }
    }
    {
        let guard = HANDLE_POOL.lock().unwrap_or_else(|e| e.into_inner());
        for (k, b) in &guard.buckets {
            out.push((
                k.raster.clone(),
                "sample_reader".to_owned(),
                b.idle.len() as i64,
                b.hits,
                b.misses,
            ));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    out
}
