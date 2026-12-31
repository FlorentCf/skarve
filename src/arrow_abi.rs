//! Zero-dependency Apache Arrow C Data Interface (`ArrowSchema` + `ArrowArray`)
//! RecordBatch exporter and GeoArrow WKB zone importer.
//!
//! Implements the official frozen Apache Arrow C Data Interface ABI so columnar
//! batch outputs and WKB polygon zones move across FFI into `pyarrow`, `polars`,
//! `duckdb`, `geopandas`, and Node `apache-arrow` without intermediate JSON
//! serialization or external Arrow crate dependencies.
use crate::{geometry::MAX_WKB_BYTES, model::MAX_BYTES};
use anyhow::{Context, Result, bail, ensure};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    ptr,
};

#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(test)]
static LIVE_SCHEMA_NODES: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static LIVE_ARRAY_NODES: AtomicUsize = AtomicUsize::new(0);

pub const ARROW_FLAG_DICTIONARY_ORDERED: i64 = 1;
pub const ARROW_FLAG_NULLABLE: i64 = 2;
pub const ARROW_FLAG_MAP_KEYS_SORTED: i64 = 4;

/// Official Apache Arrow C Data Interface schema descriptor (`struct ArrowSchema`).
#[repr(C)]
pub struct ArrowSchema {
    pub format: *const c_char,
    pub name: *const c_char,
    pub metadata: *const c_char,
    pub flags: i64,
    pub n_children: i64,
    pub children: *mut *mut ArrowSchema,
    pub dictionary: *mut ArrowSchema,
    pub release: Option<unsafe extern "C" fn(*mut ArrowSchema)>,
    pub private_data: *mut c_void,
}

impl ArrowSchema {
    /// Construct an empty, already-released `ArrowSchema` shell ready to receive an export.
    pub const fn empty() -> Self {
        Self {
            format: ptr::null(),
            name: ptr::null(),
            metadata: ptr::null(),
            flags: 0,
            n_children: 0,
            children: ptr::null_mut(),
            dictionary: ptr::null_mut(),
            release: None,
            private_data: ptr::null_mut(),
        }
    }

    pub fn is_released(&self) -> bool {
        self.release.is_none()
    }
}

/// Official Apache Arrow C Data Interface array descriptor (`struct ArrowArray`).
#[repr(C)]
pub struct ArrowArray {
    pub length: i64,
    pub null_count: i64,
    pub offset: i64,
    pub n_buffers: i64,
    pub n_children: i64,
    pub buffers: *mut *const c_void,
    pub children: *mut *mut ArrowArray,
    pub dictionary: *mut ArrowArray,
    pub release: Option<unsafe extern "C" fn(*mut ArrowArray)>,
    pub private_data: *mut c_void,
}

impl ArrowArray {
    /// Construct an empty, already-released `ArrowArray` shell ready to receive an export.
    pub const fn empty() -> Self {
        Self {
            length: 0,
            null_count: 0,
            offset: 0,
            n_buffers: 0,
            n_children: 0,
            buffers: ptr::null_mut(),
            children: ptr::null_mut(),
            dictionary: ptr::null_mut(),
            release: None,
            private_data: ptr::null_mut(),
        }
    }

    pub fn is_released(&self) -> bool {
        self.release.is_none()
    }
}

/// Invoke the `release` callback on an [`ArrowSchema`] if it has not yet been released.
///
/// # Safety
/// `schema` must be null or point to a valid initialized [`ArrowSchema`].
pub unsafe fn release_arrow_schema(schema: *mut ArrowSchema) {
    if schema.is_null() {
        return;
    }
    if let Some(rel) = unsafe { (*schema).release } {
        unsafe { rel(schema) };
    }
}

/// Invoke the `release` callback on an [`ArrowArray`] if it has not yet been released.
///
/// # Safety
/// `array` must be null or point to a valid initialized [`ArrowArray`].
pub unsafe fn release_arrow_array(array: *mut ArrowArray) {
    if array.is_null() {
        return;
    }
    if let Some(rel) = unsafe { (*array).release } {
        unsafe { rel(array) };
    }
}

// ============================================================================
// 64-byte aligned Arrow buffer allocation & C ABI release callbacks
// ============================================================================

#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Block64([u8; 64]);

static EMPTY_BLOCK_64: Block64 = Block64([0u8; 64]);

struct AlignedBuffer {
    blocks: Box<[Block64]>,
    byte_len: usize,
}

impl AlignedBuffer {
    fn zeroed(byte_len: usize) -> Self {
        if byte_len == 0 {
            return Self {
                blocks: Box::new([]),
                byte_len: 0,
            };
        }
        let n_blocks = byte_len.div_ceil(64);
        Self {
            blocks: vec![Block64([0u8; 64]); n_blocks].into_boxed_slice(),
            byte_len,
        }
    }

    fn as_mut_bytes(&mut self) -> &mut [u8] {
        if self.byte_len == 0 {
            return &mut [];
        }
        let total = self.blocks.len() * 64;
        let raw =
            unsafe { std::slice::from_raw_parts_mut(self.blocks.as_mut_ptr().cast::<u8>(), total) };
        &mut raw[..self.byte_len]
    }

    fn as_ptr(&self) -> *const c_void {
        if self.blocks.is_empty() {
            EMPTY_BLOCK_64.0.as_ptr().cast::<c_void>()
        } else {
            self.blocks.as_ptr().cast::<c_void>()
        }
    }
}

struct SchemaPrivateData {
    _format: CString,
    _name: CString,
    children_ptrs: Box<[*mut ArrowSchema]>,
}

/// Memory that an exported array refers to.
enum Buffer {
    Aligned(#[allow(dead_code)] AlignedBuffer),
    Floats(#[allow(dead_code)] Vec<f64>),
    Bytes(#[allow(dead_code)] Vec<u8>),
    Offsets(#[allow(dead_code)] Vec<i64>),
}

struct ArrayPrivateData {
    _owned_buffers: Vec<Buffer>,
    #[allow(dead_code)]
    buffers_ptrs: Box<[*const c_void]>,
    children_ptrs: Box<[*mut ArrowArray]>,
}

unsafe extern "C" fn release_schema_callback(schema: *mut ArrowSchema) {
    if schema.is_null() {
        return;
    }
    let s = unsafe { &mut *schema };
    if s.release.is_none() {
        return;
    }
    if !s.dictionary.is_null() {
        if let Some(rel) = unsafe { (*s.dictionary).release } {
            unsafe { rel(s.dictionary) };
        }
        drop(unsafe { Box::from_raw(s.dictionary) });
        s.dictionary = ptr::null_mut();
    }
    if !s.private_data.is_null() {
        let priv_box = unsafe { Box::from_raw(s.private_data.cast::<SchemaPrivateData>()) };
        for &child_ptr in priv_box.children_ptrs.iter() {
            if !child_ptr.is_null() {
                if let Some(rel) = unsafe { (*child_ptr).release } {
                    unsafe { rel(child_ptr) };
                }
                drop(unsafe { Box::from_raw(child_ptr) });
            }
        }
        drop(priv_box);
        #[cfg(test)]
        LIVE_SCHEMA_NODES.fetch_sub(1, Ordering::AcqRel);
    }
    s.children = ptr::null_mut();
    s.n_children = 0;
    s.private_data = ptr::null_mut();
    s.release = None;
}

unsafe extern "C" fn release_array_callback(array: *mut ArrowArray) {
    if array.is_null() {
        return;
    }
    let a = unsafe { &mut *array };
    if a.release.is_none() {
        return;
    }
    if !a.dictionary.is_null() {
        if let Some(rel) = unsafe { (*a.dictionary).release } {
            unsafe { rel(a.dictionary) };
        }
        drop(unsafe { Box::from_raw(a.dictionary) });
        a.dictionary = ptr::null_mut();
    }
    if !a.private_data.is_null() {
        let priv_box = unsafe { Box::from_raw(a.private_data.cast::<ArrayPrivateData>()) };
        for &child_ptr in priv_box.children_ptrs.iter() {
            if !child_ptr.is_null() {
                // Respect Arrow C Data Interface child-move rule: only invoke child release
                // if the consumer did not already move the child out and clear its release.
                if let Some(rel) = unsafe { (*child_ptr).release } {
                    unsafe { rel(child_ptr) };
                }
                drop(unsafe { Box::from_raw(child_ptr) });
            }
        }
        drop(priv_box);
        #[cfg(test)]
        LIVE_ARRAY_NODES.fetch_sub(1, Ordering::AcqRel);
    }
    a.buffers = ptr::null_mut();
    a.n_buffers = 0;
    a.children = ptr::null_mut();
    a.n_children = 0;
    a.private_data = ptr::null_mut();
    a.release = None;
}

fn build_schema_node(
    format: &str,
    name: &str,
    flags: i64,
    children: Vec<ArrowSchema>,
) -> Result<ArrowSchema> {
    let c_format = CString::new(format).context("Arrow format contains interior NUL")?;
    let c_name = CString::new(name).context("Arrow column name contains interior NUL")?;
    let mut children_ptrs: Vec<*mut ArrowSchema> = Vec::with_capacity(children.len());
    for child in children {
        children_ptrs.push(Box::into_raw(Box::new(child)));
    }
    let mut children_boxed = children_ptrs.into_boxed_slice();
    let n_children = children_boxed.len() as i64;
    let children_raw = if n_children == 0 {
        ptr::null_mut()
    } else {
        children_boxed.as_mut_ptr()
    };
    let fmt_ptr = c_format.as_ptr();
    let name_ptr = c_name.as_ptr();
    let priv_data = Box::new(SchemaPrivateData {
        _format: c_format,
        _name: c_name,
        children_ptrs: children_boxed,
    });
    #[cfg(test)]
    LIVE_SCHEMA_NODES.fetch_add(1, Ordering::AcqRel);
    Ok(ArrowSchema {
        format: fmt_ptr,
        name: name_ptr,
        metadata: ptr::null(),
        flags,
        n_children,
        children: children_raw,
        dictionary: ptr::null_mut(),
        release: Some(release_schema_callback),
        private_data: Box::into_raw(priv_data).cast::<c_void>(),
    })
}

fn build_array_node(
    length: usize,
    null_count: usize,
    buffers_ptrs_vec: Vec<*const c_void>,
    owned_buffers: Vec<AlignedBuffer>,
    children: Vec<ArrowArray>,
) -> ArrowArray {
    let buffers = owned_buffers.into_iter().map(Buffer::Aligned).collect();
    build_array_node_from(length, null_count, buffers_ptrs_vec, buffers, children)
}

fn build_array_node_from(
    length: usize,
    null_count: usize,
    buffers_ptrs_vec: Vec<*const c_void>,
    owned_buffers: Vec<Buffer>,
    children: Vec<ArrowArray>,
) -> ArrowArray {
    let mut buffers_ptrs = buffers_ptrs_vec.into_boxed_slice();
    let n_buffers = buffers_ptrs.len() as i64;
    let buffers_raw = if n_buffers == 0 {
        ptr::null_mut()
    } else {
        buffers_ptrs.as_mut_ptr()
    };

    let mut children_ptrs: Vec<*mut ArrowArray> = Vec::with_capacity(children.len());
    for child in children {
        children_ptrs.push(Box::into_raw(Box::new(child)));
    }
    let mut children_boxed = children_ptrs.into_boxed_slice();
    let n_children = children_boxed.len() as i64;
    let children_raw = if n_children == 0 {
        ptr::null_mut()
    } else {
        children_boxed.as_mut_ptr()
    };

    let priv_data = Box::new(ArrayPrivateData {
        _owned_buffers: owned_buffers,
        buffers_ptrs,
        children_ptrs: children_boxed,
    });
    #[cfg(test)]
    LIVE_ARRAY_NODES.fetch_add(1, Ordering::AcqRel);
    ArrowArray {
        length: length as i64,
        null_count: null_count as i64,
        offset: 0,
        n_buffers,
        n_children,
        buffers: buffers_raw,
        children: children_raw,
        dictionary: ptr::null_mut(),
        release: Some(release_array_callback),
        private_data: Box::into_raw(priv_data).cast::<c_void>(),
    }
}

// ============================================================================
// Columnar Batch Result Exporter
// ============================================================================

/// Columnar batch result table ready for zero-copy Arrow RecordBatch (`"+s"`) export.
#[derive(Clone, Debug, Default)]
pub struct ColumnarBatchTable {
    pub zone_ids: Vec<String>,
    pub slice_ids: Vec<String>,
    pub bands: Vec<u32>,
    pub status: Vec<&'static str>,
    pub fractional_sum: Vec<f64>,
    pub covered_cell_equivalents: Vec<f64>,
    pub selected_cell_equivalents: Vec<f64>,
    pub valid_cell_count: Vec<u64>,
    pub coverage_weighted_mean: Vec<Option<f64>>,
    pub min: Vec<Option<f64>>,
    pub max: Vec<Option<f64>>,
    pub variance: Vec<Option<f64>>,
    pub stddev: Vec<Option<f64>>,
    pub median: Vec<Option<f64>>,
}

impl ColumnarBatchTable {
    pub fn with_capacity(rows: usize) -> Self {
        Self {
            zone_ids: Vec::with_capacity(rows),
            slice_ids: Vec::with_capacity(rows),
            bands: Vec::with_capacity(rows),
            status: Vec::with_capacity(rows),
            fractional_sum: Vec::with_capacity(rows),
            covered_cell_equivalents: Vec::with_capacity(rows),
            selected_cell_equivalents: Vec::with_capacity(rows),
            valid_cell_count: Vec::with_capacity(rows),
            coverage_weighted_mean: Vec::with_capacity(rows),
            min: Vec::with_capacity(rows),
            max: Vec::with_capacity(rows),
            variance: Vec::with_capacity(rows),
            stddev: Vec::with_capacity(rows),
            median: Vec::with_capacity(rows),
        }
    }

    pub fn len(&self) -> usize {
        self.zone_ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.zone_ids.is_empty()
    }

    /// Validate uniform column lengths and enforce `MAX_BYTES` (`2 GiB`) export budget.
    pub fn validate(&self) -> Result<usize> {
        let n = self.zone_ids.len();
        ensure!(
            n <= i64::MAX as usize,
            "Arrow row count exceeds i64::MAX limit"
        );
        ensure!(
            self.slice_ids.len() == n
                && self.bands.len() == n
                && self.status.len() == n
                && self.fractional_sum.len() == n
                && self.covered_cell_equivalents.len() == n
                && self.selected_cell_equivalents.len() == n
                && self.valid_cell_count.len() == n
                && self.coverage_weighted_mean.len() == n
                && self.min.len() == n
                && self.max.len() == n
                && self.variance.len() == n
                && self.stddev.len() == n
                && self.median.len() == n,
            "ColumnarBatchTable column lengths are inconsistent"
        );

        let fixed_per_row: usize = 4 // bands (u32)
            + 8 * 3 // fractional_sum, covered, selected
            + 8 // valid_cell_count (u64)
            + 8 * 6 // 6 nullable f64 columns
            + 4 * 3; // 3 UTF-8 i32 offset columns
        let bitmap_bytes = n.div_ceil(8).saturating_mul(6);
        let mut total_bytes = n
            .checked_mul(fixed_per_row)
            .and_then(|b| b.checked_add(bitmap_bytes))
            .and_then(|b| b.checked_add(16_384))
            .context("Arrow export byte estimate overflow")?;

        for s in &self.zone_ids {
            total_bytes = total_bytes
                .checked_add(s.len())
                .context("Arrow zone_id byte overflow")?;
        }
        for s in &self.slice_ids {
            total_bytes = total_bytes
                .checked_add(s.len())
                .context("Arrow slice_id byte overflow")?;
        }
        for s in &self.status {
            total_bytes = total_bytes
                .checked_add(s.len())
                .context("Arrow status byte overflow")?;
        }
        ensure!(
            total_bytes <= MAX_BYTES,
            "Arrow export table ({total_bytes} bytes) exceeds 2 GiB MAX_BYTES budget"
        );
        Ok(n)
    }
}

fn build_utf8_column<S: AsRef<str>>(name: &str, values: &[S]) -> Result<(ArrowArray, ArrowSchema)> {
    let n = values.len();
    let mut total_utf8: usize = 0;
    for v in values {
        total_utf8 = total_utf8
            .checked_add(v.as_ref().len())
            .context("Arrow UTF-8 column byte overflow")?;
    }

    if total_utf8 <= i32::MAX as usize {
        let mut offsets_buf = AlignedBuffer::zeroed((n + 1) * 4);
        let mut data_buf = AlignedBuffer::zeroed(total_utf8);
        let off_bytes = offsets_buf.as_mut_bytes();
        let data_bytes = data_buf.as_mut_bytes();
        let mut cursor: usize = 0;
        off_bytes[0..4].copy_from_slice(&0i32.to_le_bytes());
        for (i, v) in values.iter().enumerate() {
            let s = v.as_ref().as_bytes();
            data_bytes[cursor..cursor + s.len()].copy_from_slice(s);
            cursor += s.len();
            let off_val = cursor as i32;
            off_bytes[(i + 1) * 4..(i + 2) * 4].copy_from_slice(&off_val.to_le_bytes());
        }
        let ptrs = vec![ptr::null(), offsets_buf.as_ptr(), data_buf.as_ptr()];
        let arr = build_array_node(n, 0, ptrs, vec![offsets_buf, data_buf], Vec::new());
        let sch = build_schema_node("u", name, 0, Vec::new())?;
        Ok((arr, sch))
    } else {
        let mut offsets_buf = AlignedBuffer::zeroed((n + 1) * 8);
        let mut data_buf = AlignedBuffer::zeroed(total_utf8);
        let off_bytes = offsets_buf.as_mut_bytes();
        let data_bytes = data_buf.as_mut_bytes();
        let mut cursor: usize = 0;
        off_bytes[0..8].copy_from_slice(&0i64.to_le_bytes());
        for (i, v) in values.iter().enumerate() {
            let s = v.as_ref().as_bytes();
            data_bytes[cursor..cursor + s.len()].copy_from_slice(s);
            cursor += s.len();
            let off_val = cursor as i64;
            off_bytes[(i + 1) * 8..(i + 2) * 8].copy_from_slice(&off_val.to_le_bytes());
        }
        let ptrs = vec![ptr::null(), offsets_buf.as_ptr(), data_buf.as_ptr()];
        let arr = build_array_node(n, 0, ptrs, vec![offsets_buf, data_buf], Vec::new());
        let sch = build_schema_node("U", name, 0, Vec::new())?;
        Ok((arr, sch))
    }
}

fn build_u32_column(name: &str, values: &[u32]) -> Result<(ArrowArray, ArrowSchema)> {
    let n = values.len();
    let mut val_buf = AlignedBuffer::zeroed(n * 4);
    let dst = val_buf.as_mut_bytes();
    for (i, &v) in values.iter().enumerate() {
        dst[i * 4..(i + 1) * 4].copy_from_slice(&v.to_le_bytes());
    }
    let ptrs = vec![ptr::null(), val_buf.as_ptr()];
    let arr = build_array_node(n, 0, ptrs, vec![val_buf], Vec::new());
    let sch = build_schema_node("I", name, 0, Vec::new())?;
    Ok((arr, sch))
}

fn build_u64_column(name: &str, values: &[u64]) -> Result<(ArrowArray, ArrowSchema)> {
    let n = values.len();
    let mut val_buf = AlignedBuffer::zeroed(n * 8);
    let dst = val_buf.as_mut_bytes();
    for (i, &v) in values.iter().enumerate() {
        dst[i * 8..(i + 1) * 8].copy_from_slice(&v.to_le_bytes());
    }
    let ptrs = vec![ptr::null(), val_buf.as_ptr()];
    let arr = build_array_node(n, 0, ptrs, vec![val_buf], Vec::new());
    let sch = build_schema_node("L", name, 0, Vec::new())?;
    Ok((arr, sch))
}

fn build_f64_column(name: &str, values: &[f64]) -> Result<(ArrowArray, ArrowSchema)> {
    let n = values.len();
    let mut val_buf = AlignedBuffer::zeroed(n * 8);
    let dst = val_buf.as_mut_bytes();
    for (i, &v) in values.iter().enumerate() {
        dst[i * 8..(i + 1) * 8].copy_from_slice(&v.to_le_bytes());
    }
    let ptrs = vec![ptr::null(), val_buf.as_ptr()];
    let arr = build_array_node(n, 0, ptrs, vec![val_buf], Vec::new());
    let sch = build_schema_node("g", name, 0, Vec::new())?;
    Ok((arr, sch))
}

fn build_nullable_f64_column(
    name: &str,
    values: &[Option<f64>],
) -> Result<(ArrowArray, ArrowSchema)> {
    let n = values.len();
    let mut bitmap_buf = AlignedBuffer::zeroed(n.div_ceil(8));
    let mut val_buf = AlignedBuffer::zeroed(n * 8);
    let bitmap = bitmap_buf.as_mut_bytes();
    let dst = val_buf.as_mut_bytes();
    let mut null_count = 0usize;

    for (i, opt) in values.iter().enumerate() {
        match opt {
            Some(v) => {
                bitmap[i / 8] |= 1u8 << (i % 8);
                dst[i * 8..(i + 1) * 8].copy_from_slice(&v.to_le_bytes());
            }
            None => {
                null_count += 1;
                dst[i * 8..(i + 1) * 8].copy_from_slice(&0.0f64.to_le_bytes());
            }
        }
    }

    let (ptrs, owned) = if n == 0 {
        (vec![ptr::null(), val_buf.as_ptr()], vec![val_buf])
    } else {
        (
            vec![bitmap_buf.as_ptr(), val_buf.as_ptr()],
            vec![bitmap_buf, val_buf],
        )
    };
    let arr = build_array_node(n, null_count, ptrs, owned, Vec::new());
    let sch = build_schema_node("g", name, ARROW_FLAG_NULLABLE, Vec::new())?;
    Ok((arr, sch))
}

/// Export columns of numbers as an Arrow struct array, without copying the numbers. NaN becomes a
/// null, and stays in the buffer for callers that read it directly.
///
/// On an error, `out_array` and `out_schema` are left as they are.
pub(crate) fn export_columns(
    columns: Vec<(String, Vec<f64>)>,
    rows: usize,
    out_array: *mut ArrowArray,
    out_schema: *mut ArrowSchema,
) -> Result<()> {
    ensure!(
        !out_array.is_null() && !out_schema.is_null(),
        "out_array and out_schema pointers must be non-null"
    );
    ensure!(
        columns
            .iter()
            .all(|(name, values)| values.len() == rows && !name.contains('\0')),
        "invalid column"
    );
    let mut arrays = Vec::with_capacity(columns.len());
    let mut schemas = Vec::with_capacity(columns.len());
    for (name, values) in columns {
        schemas.push(build_schema_node(
            "g",
            &name,
            ARROW_FLAG_NULLABLE,
            Vec::new(),
        )?);
        let mut bitmap = AlignedBuffer::zeroed(rows.div_ceil(8));
        let mut nulls = 0;
        for (byte, values) in bitmap.as_mut_bytes().iter_mut().zip(values.chunks(8)) {
            for (bit, value) in values.iter().enumerate() {
                *byte |= u8::from(!value.is_nan()) << bit;
                nulls += usize::from(value.is_nan());
            }
        }
        let valid = if nulls > 0 {
            bitmap.as_ptr()
        } else {
            ptr::null()
        };
        let data = if rows > 0 {
            values.as_ptr().cast::<c_void>()
        } else {
            EMPTY_BLOCK_64.0.as_ptr().cast::<c_void>()
        };
        let buffers = vec![Buffer::Aligned(bitmap), Buffer::Floats(values)];
        arrays.push(build_array_node_from(
            rows,
            nulls,
            vec![valid, data],
            buffers,
            Vec::new(),
        ));
    }
    let schema = build_schema_node("+s", "", 0, schemas)?;
    let array = build_array_node(rows, 0, vec![ptr::null()], Vec::new(), arrays);
    unsafe {
        out_array.write(array);
        out_schema.write(schema);
    }
    Ok(())
}

/// Export pieces of `bytes` as an Arrow array of type large_binary, without copying them. Each piece
/// lies between two of the `offsets`. One without bytes is a null.
///
/// On an error, `out_array` and `out_schema` are left as they are.
pub(crate) fn export_binary(
    bytes: Vec<u8>,
    offsets: Vec<i64>,
    out_array: *mut ArrowArray,
    out_schema: *mut ArrowSchema,
) -> Result<()> {
    ensure!(
        !out_array.is_null() && !out_schema.is_null(),
        "out_array and out_schema pointers must be non-null"
    );
    ensure!(
        offsets.first() == Some(&0)
            && offsets.is_sorted()
            && offsets.last() == Some(&(bytes.len() as i64)),
        "the pieces do not fit the bytes"
    );
    let length = offsets.len() - 1;
    let mut bitmap = AlignedBuffer::zeroed(length.div_ceil(8));
    let mut nulls = 0;
    let bits = bitmap.as_mut_bytes();
    for (i, piece) in offsets.windows(2).enumerate() {
        let is_there = piece[1] > piece[0];
        bits[i / 8] |= u8::from(is_there) << (i % 8);
        nulls += usize::from(!is_there);
    }
    let valid = match nulls {
        0 => ptr::null(),
        _ => bitmap.as_ptr(),
    };
    let data = match bytes.is_empty() {
        true => EMPTY_BLOCK_64.0.as_ptr().cast::<c_void>(),
        false => bytes.as_ptr().cast::<c_void>(),
    };
    let pointers = vec![valid, offsets.as_ptr().cast::<c_void>(), data];
    let buffers = vec![
        Buffer::Aligned(bitmap),
        Buffer::Offsets(offsets),
        Buffer::Bytes(bytes),
    ];
    let schema = build_schema_node("Z", "", ARROW_FLAG_NULLABLE, Vec::new())?;
    let array = build_array_node_from(length, nulls, pointers, buffers, Vec::new());
    unsafe {
        out_array.write(array);
        out_schema.write(schema);
    }
    Ok(())
}

/// Look at an Arrow array of WKB geometries without copying it.
///
/// # Safety
/// `array` and `schema` must point to valid Arrow C Data Interface structures that are not
/// released or changed during `'a`.
pub(crate) unsafe fn borrow_wkb_array<'a>(
    array: *const ArrowArray,
    schema: *const ArrowSchema,
) -> Result<crate::zonal::WkbArray<'a>> {
    use crate::zonal::{Offsets, WkbArray};
    ensure!(
        !array.is_null() && !schema.is_null(),
        "ArrowArray and ArrowSchema pointers must be non-null"
    );
    let (arr, sch) = unsafe { (&*array, &*schema) };
    ensure!(
        arr.release.is_some() && sch.release.is_some() && !sch.format.is_null(),
        "the Arrow array of zones was released"
    );
    let format = unsafe { CStr::from_ptr(sch.format) }.to_bytes();
    ensure!(
        matches!(format, b"z" | b"Z" | b"vz"),
        "zones must be an Arrow array of type binary, large_binary, or binary_view, not {:?}",
        String::from_utf8_lossy(format)
    );
    let length = usize::try_from(arr.length).context("negative Arrow array length")?;
    let offset = usize::try_from(arr.offset).context("negative Arrow array offset")?;
    let end = offset
        .checked_add(length)
        .context("Arrow offset overflow")?;
    if length == 0 {
        return WkbArray::new(&[], Offsets::Small(&[]), None);
    }
    if format == b"vz" {
        ensure!(
            arr.n_buffers >= 3 && !arr.buffers.is_null(),
            "an Arrow binary_view array requires at least three buffers"
        );
        let n_buffers = usize::try_from(arr.n_buffers).context("Arrow n_buffers overflow")?;
        let valid = unsafe { *arr.buffers };
        let views_ptr = unsafe { *arr.buffers.add(1) };
        ensure!(
            !views_ptr.is_null(),
            "the Arrow binary_view array of zones has no view buffer"
        );
        let views =
            unsafe { std::slice::from_raw_parts(views_ptr.cast::<[u8; 16]>().add(offset), length) };
        let variadic_count = n_buffers - 3;
        let mut variadic = Vec::with_capacity(variadic_count);
        if variadic_count > 0 {
            let sizes_ptr = unsafe { *arr.buffers.add(n_buffers - 1) };
            ensure!(
                !sizes_ptr.is_null() && sizes_ptr.cast::<i64>().is_aligned(),
                "the Arrow binary_view variadic buffer sizes are missing or unaligned"
            );
            let sizes =
                unsafe { std::slice::from_raw_parts(sizes_ptr.cast::<i64>(), variadic_count) };
            for (bi, &sz) in sizes.iter().enumerate() {
                let byte_len = usize::try_from(sz)
                    .context("negative Arrow binary_view variadic buffer size")?;
                if byte_len == 0 {
                    variadic.push(&[][..]);
                } else {
                    let bptr = unsafe { *arr.buffers.add(2 + bi) };
                    ensure!(
                        !bptr.is_null(),
                        "Arrow binary_view variadic buffer {bi} is null for non-empty size {byte_len}"
                    );
                    variadic
                        .push(unsafe { std::slice::from_raw_parts(bptr.cast::<u8>(), byte_len) });
                }
            }
        }
        let present = if arr.null_count == 0 || valid.is_null() {
            None
        } else {
            let bits = unsafe { std::slice::from_raw_parts(valid.cast::<u8>(), end.div_ceil(8)) };
            Some((bits, offset))
        };
        return WkbArray::from_views(views, variadic, present);
    }
    ensure!(
        arr.n_buffers == 3 && !arr.buffers.is_null(),
        "an Arrow binary array has three buffers"
    );
    let [valid, offsets, data] = [0, 1, 2].map(|i| unsafe { *arr.buffers.add(i) });
    ensure!(
        !offsets.is_null(),
        "the Arrow array of zones has no offsets"
    );
    let (offsets, bytes) = if format == b"z" {
        ensure!(
            offsets.cast::<i32>().is_aligned(),
            "the offsets of the zones are not aligned"
        );
        let all =
            unsafe { std::slice::from_raw_parts(offsets.cast::<i32>().add(offset), length + 1) };
        (Offsets::Small(all), i64::from(all[length]))
    } else {
        ensure!(
            offsets.cast::<i64>().is_aligned(),
            "the offsets of the zones are not aligned"
        );
        let all =
            unsafe { std::slice::from_raw_parts(offsets.cast::<i64>().add(offset), length + 1) };
        (Offsets::Large(all), all[length])
    };
    let bytes = usize::try_from(bytes).context("negative offset of a zone")?;
    ensure!(
        bytes == 0 || !data.is_null(),
        "the Arrow array of zones has no data"
    );
    let data = if bytes == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data.cast::<u8>(), bytes) }
    };
    let present = if arr.null_count == 0 || valid.is_null() {
        None
    } else {
        let bits = unsafe { std::slice::from_raw_parts(valid.cast::<u8>(), end.div_ceil(8)) };
        Some((bits, offset))
    };
    WkbArray::new(data, offsets, present)
}

/// Export a [`ColumnarBatchTable`] into caller-allocated [`ArrowArray`] and [`ArrowSchema`]
/// descriptors as a top-level Arrow Struct (`"+s"`) RecordBatch.
///
/// If validation fails, `out_array` and `out_schema` remain untouched and no memory is leaked.
pub fn export_table_to_arrow(
    table: ColumnarBatchTable,
    out_array: *mut ArrowArray,
    out_schema: *mut ArrowSchema,
) -> Result<()> {
    ensure!(
        !out_array.is_null() && !out_schema.is_null(),
        "out_array and out_schema pointers must be non-null"
    );
    let n = table.validate()?;

    let columns: Vec<(ArrowArray, ArrowSchema)> = vec![
        build_utf8_column("zone_id", &table.zone_ids)?,
        build_utf8_column("slice_id", &table.slice_ids)?,
        build_u32_column("band", &table.bands)?,
        build_utf8_column("status", &table.status)?,
        build_f64_column("fractional_sum", &table.fractional_sum)?,
        build_f64_column("covered_cell_equivalents", &table.covered_cell_equivalents)?,
        build_f64_column(
            "selected_cell_equivalents",
            &table.selected_cell_equivalents,
        )?,
        build_u64_column("valid_cell_count", &table.valid_cell_count)?,
        build_nullable_f64_column("coverage_weighted_mean", &table.coverage_weighted_mean)?,
        build_nullable_f64_column("min", &table.min)?,
        build_nullable_f64_column("max", &table.max)?,
        build_nullable_f64_column("variance", &table.variance)?,
        build_nullable_f64_column("stddev", &table.stddev)?,
        build_nullable_f64_column("median", &table.median)?,
    ];

    let mut child_arrays = Vec::with_capacity(columns.len());
    let mut child_schemas = Vec::with_capacity(columns.len());
    for (a, s) in columns {
        child_arrays.push(a);
        child_schemas.push(s);
    }

    // Struct array has 1 validity buffer slot (NULL when top-level null_count == 0).
    let top_schema = match build_schema_node("+s", "", 0, child_schemas) {
        Ok(s) => s,
        Err(err) => {
            for mut a in child_arrays {
                unsafe { release_arrow_array(&mut a) };
            }
            return Err(err);
        }
    };
    let top_array = build_array_node(n, 0, vec![ptr::null()], Vec::new(), child_arrays);

    unsafe {
        out_array.write(top_array);
        out_schema.write(top_schema);
    }
    Ok(())
}

// ============================================================================
// GeoArrow WKB / Binary Zone Importer
// ============================================================================

#[inline]
unsafe fn check_not_null(
    arr: &ArrowArray,
    effective_idx: usize,
    row: usize,
    what: &str,
) -> Result<()> {
    if arr.null_count == 0 {
        return Ok(());
    }
    ensure!(
        arr.n_buffers >= 1 && !arr.buffers.is_null(),
        "Arrow {what} array reports nulls without a validity buffer slot"
    );
    let bitmap_ptr = unsafe { *arr.buffers }.cast::<u8>();
    if bitmap_ptr.is_null() {
        ensure!(
            arr.null_count < 0,
            "Arrow {what} array has positive null_count={} with null validity bitmap",
            arr.null_count
        );
        return Ok(());
    }
    let byte = unsafe { *bitmap_ptr.add(effective_idx / 8) };
    let is_valid = ((byte >> (effective_idx % 8)) & 1) != 0;
    ensure!(
        is_valid,
        "null {what} at Arrow row {row}; all imported zones must be non-null"
    );
    Ok(())
}

/// Read `ARROW:extension:name` from an Arrow C Data Interface schema's binary metadata buffer.
unsafe fn read_schema_extension_name(sch: &ArrowSchema) -> Option<String> {
    if sch.metadata.is_null() {
        return None;
    }
    let mut ptr = sch.metadata.cast::<u8>();
    let n_pairs = i32::from_ne_bytes(unsafe { ptr.cast::<[u8; 4]>().read_unaligned() });
    if n_pairs <= 0 || n_pairs > 1024 {
        return None;
    }
    ptr = unsafe { ptr.add(4) };
    for _ in 0..n_pairs {
        let klen = i32::from_ne_bytes(unsafe { ptr.cast::<[u8; 4]>().read_unaligned() });
        if klen < 0 || klen > 65536 {
            return None;
        }
        ptr = unsafe { ptr.add(4) };
        let key = unsafe { std::slice::from_raw_parts(ptr, klen as usize) };
        ptr = unsafe { ptr.add(klen as usize) };
        let vlen = i32::from_ne_bytes(unsafe { ptr.cast::<[u8; 4]>().read_unaligned() });
        if vlen < 0 || vlen > 1_048_576 {
            return None;
        }
        ptr = unsafe { ptr.add(4) };
        let val = unsafe { std::slice::from_raw_parts(ptr, vlen as usize) };
        ptr = unsafe { ptr.add(vlen as usize) };
        if key == b"ARROW:extension:name" {
            return std::str::from_utf8(val).ok().map(str::to_owned);
        }
    }
    None
}

unsafe fn extract_binary_slice<'a>(
    arr: &'a ArrowArray,
    format: &str,
    base_offset: usize,
    row: usize,
) -> Result<&'a [u8]> {
    let idx = base_offset
        .checked_add(row)
        .context("Arrow row offset overflow")?;
    unsafe { check_not_null(arr, idx, row, "value")? };

    if matches!(format, "vz" | "vu") {
        ensure!(
            arr.n_buffers >= 3 && !arr.buffers.is_null(),
            "Arrow view array ({format}) requires n_buffers >= 3"
        );
        let n_buffers = usize::try_from(arr.n_buffers).context("Arrow n_buffers overflow")?;
        let views_void = unsafe { *arr.buffers.add(1) };
        ensure!(
            !views_void.is_null(),
            "Arrow ({format}) views buffer is null"
        );
        let view = unsafe { views_void.cast::<[u8; 16]>().add(idx).read_unaligned() };
        let len = i32::from_le_bytes(view[0..4].try_into().unwrap());
        let len = usize::try_from(len)
            .with_context(|| format!("negative Arrow ({format}) view length at row {row}"))?;
        if len == 0 {
            return Ok(&[]);
        }
        if len <= 12 {
            // Point directly into the stable inline view struct inside buffers[1].
            let raw = unsafe { views_void.cast::<u8>().add(idx * 16 + 4) };
            return Ok(unsafe { std::slice::from_raw_parts(raw, len) });
        }
        let buf_idx = i32::from_le_bytes(view[8..12].try_into().unwrap());
        let buf_off = i32::from_le_bytes(view[12..16].try_into().unwrap());
        let buf_idx = usize::try_from(buf_idx)
            .with_context(|| format!("negative Arrow ({format}) variadic index at row {row}"))?;
        let buf_off = usize::try_from(buf_off)
            .with_context(|| format!("negative Arrow ({format}) variadic offset at row {row}"))?;
        let variadic_count = n_buffers - 3;
        ensure!(
            buf_idx < variadic_count,
            "Arrow ({format}) variadic buffer index {buf_idx} out of range ({variadic_count}) at row {row}"
        );
        let sizes_void = unsafe { *arr.buffers.add(n_buffers - 1) };
        ensure!(
            !sizes_void.is_null(),
            "Arrow ({format}) variadic buffer sizes pointer is null"
        );
        let buf_size = unsafe { sizes_void.cast::<i64>().add(buf_idx).read_unaligned() };
        let buf_size = usize::try_from(buf_size)
            .with_context(|| format!("negative Arrow ({format}) variadic buffer size"))?;
        let end = buf_off
            .checked_add(len)
            .context("Arrow view offset overflow")?;
        ensure!(
            end <= buf_size,
            "Arrow ({format}) view slice {buf_off}..{end} exceeds variadic buffer size {buf_size} at row {row}"
        );
        let data_void = unsafe { *arr.buffers.add(2 + buf_idx) };
        ensure!(
            !data_void.is_null(),
            "Arrow ({format}) variadic data buffer {buf_idx} is null at row {row}"
        );
        return Ok(unsafe { std::slice::from_raw_parts(data_void.cast::<u8>().add(buf_off), len) });
    }

    ensure!(
        arr.n_buffers == 3 && !arr.buffers.is_null(),
        "Arrow binary/utf8 array ({format}) requires n_buffers == 3"
    );

    let offsets_void = unsafe { *arr.buffers.add(1) };
    ensure!(
        !offsets_void.is_null(),
        "Arrow ({format}) offsets buffer is null"
    );
    let data_ptr = unsafe { *arr.buffers.add(2) }.cast::<u8>();

    let (start, end): (usize, usize) = match format {
        "z" | "u" => {
            let off_ptr = offsets_void.cast::<i32>();
            let s = unsafe { off_ptr.add(idx).read_unaligned() };
            let e = unsafe { off_ptr.add(idx + 1).read_unaligned() };
            ensure!(
                s >= 0 && e >= s,
                "invalid negative or non-monotonic Arrow i32 offset at row {row} ({s}..{e})"
            );
            (s as usize, e as usize)
        }
        "Z" | "U" => {
            let off_ptr = offsets_void.cast::<i64>();
            let s = unsafe { off_ptr.add(idx).read_unaligned() };
            let e = unsafe { off_ptr.add(idx + 1).read_unaligned() };
            ensure!(
                s >= 0 && e >= s,
                "invalid negative or non-monotonic Arrow i64 offset at row {row} ({s}..{e})"
            );
            (
                usize::try_from(s).context("Arrow i64 start offset overflow")?,
                usize::try_from(e).context("Arrow i64 end offset overflow")?,
            )
        }
        _ => bail!("unsupported Arrow variable-binary format {format:?}"),
    };

    let len = end - start;
    if len == 0 {
        return Ok(&[]);
    }
    ensure!(
        !data_ptr.is_null(),
        "Arrow ({format}) data buffer is null for non-empty slice at row {row}"
    );
    Ok(unsafe { std::slice::from_raw_parts(data_ptr.add(start), len) })
}

unsafe fn extract_id_string(
    arr: &ArrowArray,
    format: &str,
    parent_offset: usize,
    row: usize,
) -> Result<String> {
    ensure!(arr.offset >= 0, "negative Arrow id array offset");
    let child_off = usize::try_from(arr.offset).context("Arrow id offset overflow")?;
    let base_offset = parent_offset
        .checked_add(child_off)
        .context("Arrow id effective offset overflow")?;

    let id = match format {
        "u" | "U" | "vu" => {
            let bytes = unsafe { extract_binary_slice(arr, format, base_offset, row)? };
            std::str::from_utf8(bytes)
                .with_context(|| format!("Arrow zone id at row {row} is not valid UTF-8"))?
                .to_owned()
        }
        "i" | "l" | "I" | "L" => {
            ensure!(
                arr.n_buffers == 2 && !arr.buffers.is_null(),
                "Arrow integer id column ({format}) requires n_buffers == 2"
            );
            let idx = base_offset
                .checked_add(row)
                .context("Arrow id row offset overflow")?;
            unsafe { check_not_null(arr, idx, row, "zone id")? };
            let val_ptr = unsafe { *arr.buffers.add(1) };
            ensure!(
                !val_ptr.is_null(),
                "Arrow integer id values buffer is null at row {row}"
            );
            match format {
                "i" => unsafe { val_ptr.cast::<i32>().add(idx).read_unaligned() }.to_string(),
                "l" => unsafe { val_ptr.cast::<i64>().add(idx).read_unaligned() }.to_string(),
                "I" => unsafe { val_ptr.cast::<u32>().add(idx).read_unaligned() }.to_string(),
                "L" => unsafe { val_ptr.cast::<u64>().add(idx).read_unaligned() }.to_string(),
                _ => unreachable!(),
            }
        }
        other => bail!(
            "unsupported Arrow id column format {other:?} (expected 'u', 'U', 'vu', 'l', 'i', 'L', or 'I')"
        ),
    };
    ensure!(
        !id.is_empty() && id.len() <= 1024,
        "Arrow zone id at row {row} must be 1..=1024 bytes"
    );
    Ok(id)
}

#[inline]
fn format_synthetic_id(id_prefix: &str, row: usize) -> Result<String> {
    let id = if id_prefix.is_empty() {
        format!("zone_{row}")
    } else {
        format!("{id_prefix}{row}")
    };
    ensure!(
        !id.is_empty() && id.len() <= 1024,
        "generated zone id exceeds 1024-byte budget"
    );
    Ok(id)
}

/// Import WKB polygon zones from an Apache Arrow / GeoArrow [`ArrowArray`] + [`ArrowSchema`].
///
/// Supported input layouts:
/// - Binary (`"z"`), LargeBinary (`"Z"`), or BinaryView (`"vz"`) WKB geometry column (including
///   `geoarrow.wkb` and `ogc.wkb`).
/// - Struct (`"+s"`) RecordBatch with a `geoarrow.wkb`/`ogc.wkb` extension column or a
///   `"geometry"`/`"geom"`/`"wkb_geometry"`/`"wkb"` (`"z"`/`"Z"`/`"vz"`) column and an optional
///   `"id"` (`"u"`/`"U"`/`"vu"`/`"l"`/`"i"`/`"L"`/`"I"`) column.
///
/// Does **not** consume or call `release` on `array` or `schema` (borrow-only inspection).
///
/// # Safety
/// `array` and `schema` must point to valid, non-released Arrow C Data Interface structures
/// whose buffer and child pointers conform to the Apache Arrow C Data Interface specification
/// for the duration of this call.
pub unsafe fn import_wkb_zones_from_arrow(
    array: *const ArrowArray,
    schema: *const ArrowSchema,
    id_prefix: &str,
    max_zones: usize,
) -> Result<Vec<(String, Vec<u8>)>> {
    ensure!(
        !array.is_null() && !schema.is_null(),
        "ArrowArray and ArrowSchema pointers must be non-null"
    );
    let arr = unsafe { &*array };
    let sch = unsafe { &*schema };
    ensure!(
        arr.release.is_some() && sch.release.is_some(),
        "ArrowArray or ArrowSchema has already been released"
    );
    ensure!(!sch.format.is_null(), "ArrowSchema.format is null");
    let fmt = unsafe { CStr::from_ptr(sch.format) }
        .to_str()
        .context("ArrowSchema.format is not valid UTF-8")?;

    ensure!(
        arr.length >= 0 && arr.offset >= 0,
        "negative ArrowArray length or offset"
    );
    let len = usize::try_from(arr.length).context("ArrowArray length overflow")?;
    let top_offset = usize::try_from(arr.offset).context("ArrowArray offset overflow")?;
    ensure!(
        len <= max_zones,
        "Arrow zone count {len} exceeds max_zones budget {max_zones}"
    );
    ensure!(
        id_prefix.len() <= 512,
        "Arrow id_prefix exceeds 512-byte budget"
    );

    if len == 0 {
        return Ok(Vec::new());
    }

    match fmt {
        "z" | "Z" | "vz" => {
            let mut out = Vec::with_capacity(len);
            let mut total_bytes: usize = 0;
            for r in 0..len {
                let wkb = unsafe { extract_binary_slice(arr, fmt, top_offset, r)? };
                ensure!(
                    !wkb.is_empty() && wkb.len() <= MAX_WKB_BYTES,
                    "Arrow WKB geometry at row {r} ({} bytes) must be 1..=16 MiB",
                    wkb.len()
                );
                let id = format_synthetic_id(id_prefix, r)?;
                total_bytes = total_bytes
                    .checked_add(wkb.len())
                    .and_then(|b| b.checked_add(id.len()))
                    .context("Arrow WKB byte budget overflow")?;
                ensure!(
                    total_bytes <= MAX_BYTES,
                    "imported Arrow WKB zones exceed 2 GiB MAX_BYTES budget"
                );
                out.push((id, wkb.to_vec()));
            }
            Ok(out)
        }
        "+s" => {
            ensure!(
                sch.n_children >= 1
                    && arr.n_children == sch.n_children
                    && !sch.children.is_null()
                    && !arr.children.is_null(),
                "Arrow Struct ('+s') has invalid or mismatched children"
            );
            let n_children = usize::try_from(sch.n_children).context("n_children overflow")?;

            let mut ext_geom_col: Option<(&ArrowArray, &str)> = None;
            let mut named_geom_col: Option<(&ArrowArray, &str)> = None;
            let mut id_col: Option<(&ArrowArray, &str)> = None;

            for ci in 0..n_children {
                let c_sch_ptr = unsafe { *sch.children.add(ci) };
                let c_arr_ptr = unsafe { *arr.children.add(ci) };
                ensure!(
                    !c_sch_ptr.is_null() && !c_arr_ptr.is_null(),
                    "Arrow Struct child {ci} pointer is null"
                );
                let c_sch = unsafe { &*c_sch_ptr };
                let c_arr = unsafe { &*c_arr_ptr };
                ensure!(
                    c_sch.release.is_some() && c_arr.release.is_some(),
                    "Arrow Struct child {ci} has already been released"
                );
                ensure!(
                    !c_sch.name.is_null() && !c_sch.format.is_null(),
                    "Arrow Struct child {ci} has null name or format"
                );
                let c_name = unsafe { CStr::from_ptr(c_sch.name) }
                    .to_str()
                    .context("Arrow child name is not valid UTF-8")?;
                let c_fmt = unsafe { CStr::from_ptr(c_sch.format) }
                    .to_str()
                    .context("Arrow child format is not valid UTF-8")?;
                let ext_name = unsafe { read_schema_extension_name(c_sch) };
                let is_geoarrow_wkb =
                    matches!(ext_name.as_deref(), Some("geoarrow.wkb" | "ogc.wkb"));

                if is_geoarrow_wkb {
                    ensure!(
                        ext_geom_col.is_none(),
                        "Arrow Struct contains ambiguous duplicate GeoArrow WKB geometry columns"
                    );
                    ensure!(
                        matches!(c_fmt, "z" | "Z" | "vz"),
                        "Arrow GeoArrow WKB column {c_name:?} must be Binary ('z'), LargeBinary ('Z'), or BinaryView ('vz'), got {c_fmt:?}"
                    );
                    ensure!(
                        c_arr.offset >= 0
                            && (c_arr.length as i128) + (c_arr.offset as i128)
                                >= (top_offset as i128) + (len as i128),
                        "Arrow geometry child length is shorter than parent Struct slice"
                    );
                    ext_geom_col = Some((c_arr, c_fmt));
                } else if matches!(c_name, "geometry" | "geom" | "wkb_geometry" | "wkb") {
                    ensure!(
                        named_geom_col.is_none(),
                        "Arrow Struct contains ambiguous duplicate geometry columns"
                    );
                    ensure!(
                        matches!(c_fmt, "z" | "Z" | "vz"),
                        "Arrow geometry column {c_name:?} must be Binary ('z'), LargeBinary ('Z'), or BinaryView ('vz'), got {c_fmt:?}"
                    );
                    ensure!(
                        c_arr.offset >= 0
                            && (c_arr.length as i128) + (c_arr.offset as i128)
                                >= (top_offset as i128) + (len as i128),
                        "Arrow geometry child length is shorter than parent Struct slice"
                    );
                    named_geom_col = Some((c_arr, c_fmt));
                } else if c_name == "id" {
                    ensure!(
                        id_col.is_none(),
                        "Arrow Struct contains duplicate 'id' columns"
                    );
                    ensure!(
                        matches!(c_fmt, "u" | "U" | "vu" | "l" | "i" | "L" | "I"),
                        "unsupported Arrow id column format {c_fmt:?}"
                    );
                    ensure!(
                        c_arr.offset >= 0
                            && (c_arr.length as i128) + (c_arr.offset as i128)
                                >= (top_offset as i128) + (len as i128),
                        "Arrow id child length is shorter than parent Struct slice"
                    );
                    id_col = Some((c_arr, c_fmt));
                }
            }

            let (g_arr, g_fmt) = ext_geom_col.or(named_geom_col).ok_or_else(|| {
                anyhow::anyhow!(
                    "Arrow Struct ('+s') must contain a geoarrow.wkb or 'geometry'/'geom'/'wkb' Binary ('z'/'Z'/'vz') column"
                )
            })?;
            let g_child_off =
                usize::try_from(g_arr.offset).context("Arrow geometry offset overflow")?;
            let g_base_offset = top_offset
                .checked_add(g_child_off)
                .context("Arrow geometry effective offset overflow")?;

            let mut out = Vec::with_capacity(len);
            let mut total_bytes: usize = 0;

            for r in 0..len {
                let top_idx = top_offset
                    .checked_add(r)
                    .context("Arrow Struct row offset overflow")?;
                unsafe { check_not_null(arr, top_idx, r, "struct row")? };

                let id = if let Some((i_arr, i_fmt)) = id_col {
                    unsafe { extract_id_string(i_arr, i_fmt, top_offset, r)? }
                } else {
                    format_synthetic_id(id_prefix, r)?
                };

                let wkb = unsafe { extract_binary_slice(g_arr, g_fmt, g_base_offset, r)? };
                ensure!(
                    !wkb.is_empty() && wkb.len() <= MAX_WKB_BYTES,
                    "Arrow WKB geometry at row {r} ({} bytes) must be 1..=16 MiB",
                    wkb.len()
                );
                total_bytes = total_bytes
                    .checked_add(wkb.len())
                    .and_then(|b| b.checked_add(id.len()))
                    .context("Arrow WKB byte budget overflow")?;
                ensure!(
                    total_bytes <= MAX_BYTES,
                    "imported Arrow WKB zones exceed 2 GiB MAX_BYTES budget"
                );
                out.push((id, wkb.to_vec()));
            }
            Ok(out)
        }
        other => {
            bail!(
                "unsupported Arrow geometry schema format {other:?} (expected 'z', 'Z', 'vz', or '+s')"
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::wkb_bytes_to_geojson;
    use std::sync::{Mutex, atomic::AtomicBool};

    // Serialize leak-counter assertions across concurrent test threads.
    static LEAK_COUNTER_LOCK: Mutex<()> = Mutex::new(());

    /// Build a minimal valid little-endian 2D WKB Polygon `[(x0,y0),(x1,y0),(x1,y1),(x0,y1),(x0,y0)]`.
    fn make_rect_wkb(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<u8> {
        let mut wkb = Vec::with_capacity(1 + 4 + 4 + 4 + 5 * 16);
        wkb.push(1u8); // NDR little-endian
        wkb.extend_from_slice(&3u32.to_le_bytes()); // Polygon
        wkb.extend_from_slice(&1u32.to_le_bytes()); // 1 ring
        wkb.extend_from_slice(&5u32.to_le_bytes()); // 5 points
        for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)] {
            wkb.extend_from_slice(&x.to_le_bytes());
            wkb.extend_from_slice(&y.to_le_bytes());
        }
        wkb
    }

    fn build_binary_arrow(format: &str, items: &[Option<Vec<u8>>]) -> (ArrowArray, ArrowSchema) {
        let n = items.len();
        let mut bitmap_buf = AlignedBuffer::zeroed(n.div_ceil(8));
        let total_bytes: usize = items.iter().map(|o| o.as_ref().map_or(0, Vec::len)).sum();
        let mut data_buf = AlignedBuffer::zeroed(total_bytes);
        let mut null_count = 0usize;

        if format == "z" {
            let mut off_buf = AlignedBuffer::zeroed((n + 1) * 4);
            let bm = bitmap_buf.as_mut_bytes();
            let offs = off_buf.as_mut_bytes();
            let dst = data_buf.as_mut_bytes();
            let mut pos = 0usize;
            offs[0..4].copy_from_slice(&0i32.to_le_bytes());
            for (i, item) in items.iter().enumerate() {
                if let Some(bytes) = item {
                    bm[i / 8] |= 1u8 << (i % 8);
                    dst[pos..pos + bytes.len()].copy_from_slice(bytes);
                    pos += bytes.len();
                } else {
                    null_count += 1;
                }
                offs[(i + 1) * 4..(i + 2) * 4].copy_from_slice(&(pos as i32).to_le_bytes());
            }
            let ptrs = vec![bitmap_buf.as_ptr(), off_buf.as_ptr(), data_buf.as_ptr()];
            let arr = build_array_node(
                n,
                null_count,
                ptrs,
                vec![bitmap_buf, off_buf, data_buf],
                vec![],
            );
            let sch = build_schema_node("z", "geometry", ARROW_FLAG_NULLABLE, vec![]).unwrap();
            (arr, sch)
        } else {
            let mut off_buf = AlignedBuffer::zeroed((n + 1) * 8);
            let bm = bitmap_buf.as_mut_bytes();
            let offs = off_buf.as_mut_bytes();
            let dst = data_buf.as_mut_bytes();
            let mut pos = 0usize;
            offs[0..8].copy_from_slice(&0i64.to_le_bytes());
            for (i, item) in items.iter().enumerate() {
                if let Some(bytes) = item {
                    bm[i / 8] |= 1u8 << (i % 8);
                    dst[pos..pos + bytes.len()].copy_from_slice(bytes);
                    pos += bytes.len();
                } else {
                    null_count += 1;
                }
                offs[(i + 1) * 8..(i + 2) * 8].copy_from_slice(&(pos as i64).to_le_bytes());
            }
            let ptrs = vec![bitmap_buf.as_ptr(), off_buf.as_ptr(), data_buf.as_ptr()];
            let arr = build_array_node(
                n,
                null_count,
                ptrs,
                vec![bitmap_buf, off_buf, data_buf],
                vec![],
            );
            let sch = build_schema_node("Z", "wkb", ARROW_FLAG_NULLABLE, vec![]).unwrap();
            (arr, sch)
        }
    }

    #[test]
    fn export_record_batch_layout_null_bitmaps_alignment_and_zero_leak_release() {
        let _guard = LEAK_COUNTER_LOCK.lock().unwrap();
        let base_s = LIVE_SCHEMA_NODES.load(Ordering::Acquire);
        let base_a = LIVE_ARRAY_NODES.load(Ordering::Acquire);

        let table = ColumnarBatchTable {
            zone_ids: vec!["parcel_a".into(), "parcel_b".into(), "parcel_empty".into()],
            slice_ids: vec!["2026-01".into(), "2026-01".into(), "2026-02".into()],
            bands: vec![0, 1, 0],
            status: vec!["ok", "partial", "no_valid_data"],
            fractional_sum: vec![125.5, 42.25, 0.0],
            covered_cell_equivalents: vec![10.0, 5.5, 0.0],
            selected_cell_equivalents: vec![10.0, 8.0, 4.0],
            valid_cell_count: vec![10, 6, 0],
            coverage_weighted_mean: vec![Some(12.55), Some(42.25 / 5.5), None],
            min: vec![Some(1.0), Some(3.0), None],
            max: vec![Some(25.0), Some(15.0), None],
            variance: vec![Some(4.25), None, None],
            stddev: vec![Some(4.25f64.sqrt()), None, None],
            median: vec![Some(12.0), Some(7.5), None],
        };

        let mut arr = ArrowArray::empty();
        let mut sch = ArrowSchema::empty();
        export_table_to_arrow(table, &mut arr, &mut sch).unwrap();

        assert_eq!(LIVE_SCHEMA_NODES.load(Ordering::Acquire) - base_s, 15); // 1 root + 14 cols
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire) - base_a, 15);

        assert_eq!(
            unsafe { CStr::from_ptr(sch.format) }.to_str().unwrap(),
            "+s"
        );
        assert_eq!(sch.n_children, 14);
        assert_eq!(arr.n_children, 14);
        assert_eq!(arr.length, 3);
        assert_eq!(arr.null_count, 0);
        assert_eq!(arr.n_buffers, 1);

        // Verify every child buffer is 64-byte aligned and verify UTF-8 + nullable f64 layout.
        for ci in 0..14usize {
            let c_arr = unsafe { &**arr.children.add(ci) };
            for bi in 0..(c_arr.n_buffers as usize) {
                let bptr = unsafe { *c_arr.buffers.add(bi) };
                if !bptr.is_null() {
                    assert_eq!(
                        (bptr as usize) % 64,
                        0,
                        "buffer {bi} of col {ci} must be 64-byte aligned"
                    );
                }
            }
        }

        // Check col 0 (`zone_id` UTF-8)
        let col0_arr = unsafe { &**arr.children.add(0) };
        let col0_sch = unsafe { &**sch.children.add(0) };
        assert_eq!(
            unsafe { CStr::from_ptr(col0_sch.name) }.to_str().unwrap(),
            "zone_id"
        );
        assert_eq!(
            unsafe { CStr::from_ptr(col0_sch.format) }.to_str().unwrap(),
            "u"
        );
        let s0 = unsafe { extract_binary_slice(col0_arr, "u", 0, 0) }.unwrap();
        let s2 = unsafe { extract_binary_slice(col0_arr, "u", 0, 2) }.unwrap();
        assert_eq!(s0, b"parcel_a");
        assert_eq!(s2, b"parcel_empty");

        // Check col 11 (`variance`: [Some(4.25), None, None] -> null_count == 2, bitmap == 0b001)
        let var_arr = unsafe { &**arr.children.add(11) };
        let var_sch = unsafe { &**sch.children.add(11) };
        assert_eq!(
            unsafe { CStr::from_ptr(var_sch.name) }.to_str().unwrap(),
            "variance"
        );
        assert_eq!(var_sch.flags & ARROW_FLAG_NULLABLE, ARROW_FLAG_NULLABLE);
        assert_eq!(var_arr.null_count, 2);
        let bm_ptr = unsafe { *var_arr.buffers.add(0) }.cast::<u8>();
        assert_eq!(unsafe { *bm_ptr } & 0b111, 0b001);
        let val_ptr = unsafe { *var_arr.buffers.add(1) }.cast::<f64>();
        assert_eq!(unsafe { *val_ptr.add(0) }, 4.25);

        unsafe {
            release_arrow_array(&mut arr);
            release_arrow_schema(&mut sch);
        }
        assert!(arr.is_released());
        assert!(sch.is_released());
        assert_eq!(LIVE_SCHEMA_NODES.load(Ordering::Acquire), base_s);
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire), base_a);
    }

    #[test]
    fn exported_pieces_are_read_where_they_are() {
        use crate::zonal::Zones;
        let _guard = LEAK_COUNTER_LOCK.lock().unwrap();
        let live = || {
            let nodes = [&LIVE_SCHEMA_NODES, &LIVE_ARRAY_NODES];
            nodes.map(|count| count.load(Ordering::Acquire))
        };
        let before = live();
        let one = |x| make_rect_wkb(x, 0., x + 1., 1.);
        let none = Vec::new;
        let lists = [
            vec![],
            vec![none()],
            vec![one(1.), one(2.)],
            vec![none(), one(1.), none(), none(), one(2.), none()],
            (0..20)
                .map(|i| {
                    if i % 9 == 8 {
                        none()
                    } else {
                        one(f64::from(i))
                    }
                })
                .collect(),
        ];
        for pieces in lists {
            let bytes = pieces.concat();
            let place = bytes.as_ptr().cast::<c_void>();
            let ends = pieces.iter().scan(0, |end, piece| {
                *end += piece.len() as i64;
                Some(*end)
            });
            let offsets = std::iter::once(0).chain(ends).collect();
            let (mut array, mut schema) = (ArrowArray::empty(), ArrowSchema::empty());
            export_binary(bytes, offsets, &mut array, &mut schema).unwrap();
            let missing = pieces.iter().filter(|piece| piece.is_empty()).count();
            assert_eq!(array.null_count, missing as i64);
            if missing < pieces.len() {
                assert_eq!(unsafe { *array.buffers.add(2) }, place);
            }

            let zones = unsafe { borrow_wkb_array(&array, &schema) }.unwrap();
            assert_eq!(zones.len(), pieces.len());
            let mut shape = crate::shape::Shape::default();
            for (i, piece) in pieces.iter().enumerate() {
                let is_there = zones.read(i, &mut shape, &AtomicBool::new(false)).unwrap();
                assert_eq!(is_there, !piece.is_empty());
                let mut expected = crate::shape::Shape::default();
                if is_there {
                    expected.read_bytes(piece, &AtomicBool::new(false)).unwrap();
                }
                assert_eq!(shape, expected);
            }
            unsafe {
                release_arrow_array(&mut array);
                release_arrow_schema(&mut schema);
            }
        }
        assert_eq!(live(), before);

        for offsets in [vec![], vec![0, 4], vec![1, 3], vec![0, 2, 1, 3]] {
            let (mut array, mut schema) = (ArrowArray::empty(), ArrowSchema::empty());
            let result = export_binary(b"abc".to_vec(), offsets, &mut array, &mut schema);
            assert!(result.is_err() && array.is_released() && schema.is_released());
        }
    }

    #[test]
    fn partial_child_move_and_empty_table_export_have_zero_leaks() {
        let _guard = LEAK_COUNTER_LOCK.lock().unwrap();
        let base_s = LIVE_SCHEMA_NODES.load(Ordering::Acquire);
        let base_a = LIVE_ARRAY_NODES.load(Ordering::Acquire);

        // 1. Empty 0-row table
        let mut empty_arr = ArrowArray::empty();
        let mut empty_sch = ArrowSchema::empty();
        export_table_to_arrow(
            ColumnarBatchTable::default(),
            &mut empty_arr,
            &mut empty_sch,
        )
        .unwrap();
        assert_eq!(empty_arr.length, 0);
        // UTF-8 offsets buffer even for 0 rows must hold 1 i32 == 0 and be 64-byte aligned.
        let z_arr = unsafe { &**empty_arr.children.add(0) };
        let z_offs = unsafe { *z_arr.buffers.add(1) }.cast::<i32>();
        assert_eq!((z_offs as usize) % 64, 0);
        assert_eq!(unsafe { *z_offs }, 0);
        unsafe {
            release_arrow_array(&mut empty_arr);
            release_arrow_schema(&mut empty_sch);
        }
        assert_eq!(LIVE_SCHEMA_NODES.load(Ordering::Acquire), base_s);
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire), base_a);

        // 2. Simulate `arrow-rs` / Polars moving child 4 (`fractional_sum`) out of parent before releasing parent!
        let mut table = ColumnarBatchTable::with_capacity(2);
        table.zone_ids.extend(["z0".into(), "z1".into()]);
        table.slice_ids.extend(["s0".into(), "s0".into()]);
        table.bands.extend([0, 0]);
        table.status.extend(["ok", "ok"]);
        table.fractional_sum.extend([11.5, 22.5]);
        table.covered_cell_equivalents.extend([1.0, 2.0]);
        table.selected_cell_equivalents.extend([1.0, 2.0]);
        table.valid_cell_count.extend([1, 2]);
        table
            .coverage_weighted_mean
            .extend([Some(11.5), Some(11.25)]);
        table.min.extend([Some(11.5), Some(10.0)]);
        table.max.extend([Some(11.5), Some(12.5)]);
        table.variance.extend([None, None]);
        table.stddev.extend([None, None]);
        table.median.extend([None, None]);

        let mut parent_arr = ArrowArray::empty();
        let mut parent_sch = ArrowSchema::empty();
        export_table_to_arrow(table, &mut parent_arr, &mut parent_sch).unwrap();

        let moved_child_ptr = unsafe { *parent_arr.children.add(4) };
        let mut moved_child =
            unsafe { std::mem::replace(&mut *moved_child_ptr, ArrowArray::empty()) };
        assert!(unsafe { (*moved_child_ptr).is_released() });

        // Release parent first while `moved_child` stays alive!
        unsafe {
            release_arrow_array(&mut parent_arr);
            release_arrow_schema(&mut parent_sch);
        }
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire) - base_a, 1);

        // Moved child's values buffer must STILL be valid and readable!
        let f_ptr = unsafe { *moved_child.buffers.add(1) }.cast::<f64>();
        assert_eq!(unsafe { *f_ptr.add(0) }, 11.5);
        assert_eq!(unsafe { *f_ptr.add(1) }, 22.5);

        unsafe { release_arrow_array(&mut moved_child) };
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire), base_a);
        assert_eq!(LIVE_SCHEMA_NODES.load(Ordering::Acquire), base_s);
    }

    #[test]
    fn import_wkb_zones_binary_large_binary_struct_slice_and_null_guards() {
        let _guard = LEAK_COUNTER_LOCK.lock().unwrap();
        let base_s = LIVE_SCHEMA_NODES.load(Ordering::Acquire);
        let base_a = LIVE_ARRAY_NODES.load(Ordering::Acquire);

        let wkb0 = make_rect_wkb(0.0, 0.0, 10.0, 10.0);
        let wkb1 = make_rect_wkb(20.0, 20.0, 30.0, 35.0);
        let wkb2 = make_rect_wkb(40.0, 40.0, 50.0, 50.0);
        let cancel = AtomicBool::new(false);

        // 1. Standalone Binary ("z") round-trip into `crate::geometry::wkb_bytes_to_geojson`
        let (mut bin_arr, mut bin_sch) =
            build_binary_arrow("z", &[Some(wkb0.clone()), Some(wkb1.clone())]);
        let imported =
            unsafe { import_wkb_zones_from_arrow(&bin_arr, &bin_sch, "poly_", 16) }.unwrap();
        assert_eq!(imported.len(), 2);
        assert_eq!(imported[0].0, "poly_0");
        assert_eq!(imported[1].0, "poly_1");
        assert_eq!(imported[0].1, wkb0);
        let gj = wkb_bytes_to_geojson(&imported[0].1, &cancel).unwrap();
        assert_eq!(gj["type"], "Polygon");

        // Enforce max_zones cap
        assert!(unsafe { import_wkb_zones_from_arrow(&bin_arr, &bin_sch, "p_", 1) }.is_err());
        unsafe {
            release_arrow_array(&mut bin_arr);
            release_arrow_schema(&mut bin_sch);
        }

        // 2. Struct ("+s") with string "id" ("u") + LargeBinary "wkb" ("Z") + sliced parent offset = 1!
        let (id_arr, id_sch) =
            build_utf8_column("id", &["skip_me", "zone_alpha", "zone_beta"]).unwrap();
        let (wkb_arr, wkb_sch) = build_binary_arrow(
            "Z",
            &[Some(wkb0.clone()), Some(wkb1.clone()), Some(wkb2.clone())],
        );
        let mut struct_arr =
            build_array_node(3, 0, vec![ptr::null()], vec![], vec![id_arr, wkb_arr]);
        let mut struct_sch = build_schema_node("+s", "", 0, vec![id_sch, wkb_sch]).unwrap();

        // Slice to rows [1..3] via parent `offset = 1, length = 2`!
        struct_arr.offset = 1;
        struct_arr.length = 2;
        let sliced_zones =
            unsafe { import_wkb_zones_from_arrow(&struct_arr, &struct_sch, "unused_", 16) }
                .unwrap();
        assert_eq!(sliced_zones.len(), 2);
        assert_eq!(sliced_zones[0], ("zone_alpha".to_owned(), wkb1));
        assert_eq!(sliced_zones[1], ("zone_beta".to_owned(), wkb2));
        unsafe {
            release_arrow_array(&mut struct_arr);
            release_arrow_schema(&mut struct_sch);
        }

        // 3. Struct ("+s") with integer "id" ("l") + Binary "geometry" ("z")
        let mut i64_buf = AlignedBuffer::zeroed(16);
        i64_buf.as_mut_bytes()[0..8].copy_from_slice(&1001i64.to_le_bytes());
        i64_buf.as_mut_bytes()[8..16].copy_from_slice(&(-42i64).to_le_bytes());
        let i64_id_arr = build_array_node(
            2,
            0,
            vec![ptr::null(), i64_buf.as_ptr()],
            vec![i64_buf],
            vec![],
        );
        let i64_id_sch = build_schema_node("l", "id", 0, vec![]).unwrap();
        let (geom_arr, geom_sch) = build_binary_arrow(
            "z",
            &[Some(wkb0.clone()), Some(make_rect_wkb(1.0, 1.0, 5.0, 5.0))],
        );
        let mut int_struct_arr =
            build_array_node(2, 0, vec![ptr::null()], vec![], vec![i64_id_arr, geom_arr]);
        let mut int_struct_sch =
            build_schema_node("+s", "", 0, vec![i64_id_sch, geom_sch]).unwrap();
        let int_zones =
            unsafe { import_wkb_zones_from_arrow(&int_struct_arr, &int_struct_sch, "z_", 16) }
                .unwrap();
        assert_eq!(int_zones[0].0, "1001");
        assert_eq!(int_zones[1].0, "-42");
        unsafe {
            release_arrow_array(&mut int_struct_arr);
            release_arrow_schema(&mut int_struct_sch);
        }

        // 4. Null geometry must fail closed!
        let (mut null_arr, mut null_sch) = build_binary_arrow("z", &[Some(wkb0), None]);
        let err = unsafe { import_wkb_zones_from_arrow(&null_arr, &null_sch, "z_", 16) }
            .unwrap_err()
            .to_string();
        assert!(err.contains("null"));
        unsafe {
            release_arrow_array(&mut null_arr);
            release_arrow_schema(&mut null_sch);
        }

        assert_eq!(LIVE_SCHEMA_NODES.load(Ordering::Acquire), base_s);
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire), base_a);
    }

    fn build_view_arrow(
        format: &str,
        name: &str,
        items: &[Option<&[u8]>],
    ) -> (ArrowArray, ArrowSchema) {
        let n = items.len();
        let mut bitmap_buf = AlignedBuffer::zeroed(n.div_ceil(8));
        let mut views_buf = AlignedBuffer::zeroed(n * 16);
        let mut variadic_data = Vec::new();
        let mut null_count = 0usize;

        for (i, item) in items.iter().enumerate() {
            let slot = &mut views_buf.as_mut_bytes()[i * 16..(i + 1) * 16];
            match item {
                Some(bytes) => {
                    bitmap_buf.as_mut_bytes()[i / 8] |= 1u8 << (i % 8);
                    slot[0..4].copy_from_slice(&(bytes.len() as i32).to_le_bytes());
                    if bytes.len() <= 12 {
                        slot[4..4 + bytes.len()].copy_from_slice(bytes);
                    } else {
                        let off = variadic_data.len() as i32;
                        slot[4..8].copy_from_slice(&bytes[0..4]);
                        slot[8..12].copy_from_slice(&0i32.to_le_bytes());
                        slot[12..16].copy_from_slice(&off.to_le_bytes());
                        variadic_data.extend_from_slice(bytes);
                    }
                }
                None => {
                    null_count += 1;
                }
            }
        }
        let mut var_buf = AlignedBuffer::zeroed(variadic_data.len());
        var_buf.as_mut_bytes().copy_from_slice(&variadic_data);
        let mut sizes_buf = AlignedBuffer::zeroed(8);
        sizes_buf
            .as_mut_bytes()
            .copy_from_slice(&(variadic_data.len() as i64).to_le_bytes());
        let valid_ptr = if null_count == 0 {
            ptr::null()
        } else {
            bitmap_buf.as_ptr()
        };
        let arr = build_array_node(
            n,
            null_count,
            vec![
                valid_ptr,
                views_buf.as_ptr(),
                var_buf.as_ptr(),
                sizes_buf.as_ptr(),
            ],
            vec![bitmap_buf, views_buf, var_buf, sizes_buf],
            vec![],
        );
        let sch = build_schema_node(format, name, ARROW_FLAG_NULLABLE, vec![]).unwrap();
        (arr, sch)
    }

    #[test]
    fn binary_view_utf8_view_and_geoarrow_extension_metadata() {
        let _guard = LEAK_COUNTER_LOCK.lock().unwrap();
        let base_s = LIVE_SCHEMA_NODES.load(Ordering::Acquire);
        let base_a = LIVE_ARRAY_NODES.load(Ordering::Acquire);

        let wkb0 = make_rect_wkb(0.0, 0.0, 4.0, 4.0);
        let wkb1 = make_rect_wkb(4.0, 0.0, 8.0, 4.0);

        // 1. Direct BinaryView ("vz") in borrow_wkb_array (with null + out-of-line >12B WKB)
        let (mut bv_arr, mut bv_sch) =
            build_view_arrow("vz", "geom", &[Some(&wkb0), None, Some(&wkb1)]);
        {
            use crate::zonal::Zones;
            let borrowed = unsafe { borrow_wkb_array(&bv_arr, &bv_sch) }.unwrap();
            assert_eq!(borrowed.len(), 3);
            let mut shape = crate::shape::Shape::default();
            let cancel = AtomicBool::new(false);
            assert!(borrowed.read(0, &mut shape, &cancel).unwrap());
            assert!(!borrowed.read(1, &mut shape, &cancel).unwrap());
            assert!(borrowed.read(2, &mut shape, &cancel).unwrap());
        }
        unsafe {
            release_arrow_array(&mut bv_arr);
            release_arrow_schema(&mut bv_sch);
        }

        // 2. Struct ("+s") with Utf8View ("vu") IDs (both inline <=12B and out-of-line >12B) +
        //    BinaryView ("vz") WKB column carrying ARROW:extension:name = geoarrow.wkb!
        let (id_arr, id_sch) = build_view_arrow(
            "vu",
            "id",
            &[
                Some(b"short_id"),
                Some(b"a_much_longer_out_of_line_zone_identifier"),
            ],
        );
        let (geom_arr, mut geom_sch) =
            build_view_arrow("vz", "area_poly", &[Some(&wkb0), Some(&wkb1)]);
        // Attach Arrow C Data Interface binary metadata: ARROW:extension:name = geoarrow.wkb
        let mut ext_md = Vec::new();
        ext_md.extend_from_slice(&1i32.to_ne_bytes());
        let k = b"ARROW:extension:name";
        let v = b"geoarrow.wkb";
        ext_md.extend_from_slice(&(k.len() as i32).to_ne_bytes());
        ext_md.extend_from_slice(k);
        ext_md.extend_from_slice(&(v.len() as i32).to_ne_bytes());
        ext_md.extend_from_slice(v);
        geom_sch.metadata = ext_md.as_ptr().cast::<c_char>();

        let mut struct_arr =
            build_array_node(2, 0, vec![ptr::null()], vec![], vec![id_arr, geom_arr]);
        let mut struct_sch = build_schema_node("+s", "", 0, vec![id_sch, geom_sch]).unwrap();
        let imported =
            unsafe { import_wkb_zones_from_arrow(&struct_arr, &struct_sch, "p_", 16) }.unwrap();
        assert_eq!(imported.len(), 2);
        assert_eq!(imported[0], ("short_id".to_owned(), wkb0));
        assert_eq!(
            imported[1],
            ("a_much_longer_out_of_line_zone_identifier".to_owned(), wkb1)
        );
        unsafe {
            // Clear borrowed metadata pointer before releasing.
            (*(*struct_sch.children.add(1))).metadata = ptr::null();
            release_arrow_array(&mut struct_arr);
            release_arrow_schema(&mut struct_sch);
        }
        drop(ext_md);

        assert_eq!(LIVE_SCHEMA_NODES.load(Ordering::Acquire), base_s);
        assert_eq!(LIVE_ARRAY_NODES.load(Ordering::Acquire), base_a);
    }
}
