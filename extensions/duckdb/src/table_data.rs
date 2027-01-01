//! Unified dynamic typed table container shared across all Skarve DuckDB table functions.

use anyhow::{Result, bail};
use raster_engine::JsonColumn;
use serde_json::Value;
use std::{
    ffi::{CString, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

pub const SKD_COL_BIGINT: u32 = 0;
pub const SKD_COL_DOUBLE: u32 = 1;
pub const SKD_COL_BOOLEAN: u32 = 2;
pub const SKD_COL_VARCHAR: u32 = 3;
pub const SKD_COL_BLOB: u32 = 4;
pub const SKD_COL_GEOMETRY: u32 = 5;

pub enum TypedColumn {
    RowIndex(usize),
    BigInt(Vec<Option<i64>>),
    Double(Vec<Option<f64>>),
    StatsF64(Vec<f64>),
    Bool(Vec<Option<bool>>),
    Varchar(Vec<Option<String>>),
    Bytes(Vec<Option<Vec<u8>>>),
}

pub struct OutputColumn {
    pub name: CString,
    pub kind: u32,
    pub data: TypedColumn,
}

pub struct SkdTable {
    pub rows: usize,
    pub columns: Vec<OutputColumn>,
}

impl SkdTable {
    pub fn new(rows: usize) -> Self {
        Self {
            rows,
            columns: Vec::new(),
        }
    }

    pub fn push_row_index(&mut self, name: &str) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_BIGINT,
            data: TypedColumn::RowIndex(self.rows),
        });
        Ok(())
    }

    pub fn push_i64(&mut self, name: &str, data: Vec<Option<i64>>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_BIGINT,
            data: TypedColumn::BigInt(data),
        });
        Ok(())
    }

    pub fn push_f64(&mut self, name: &str, data: Vec<Option<f64>>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_DOUBLE,
            data: TypedColumn::Double(data),
        });
        Ok(())
    }

    pub fn push_stats_f64(&mut self, name: &str, data: Vec<f64>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_DOUBLE,
            data: TypedColumn::StatsF64(data),
        });
        Ok(())
    }

    pub fn push_bool(&mut self, name: &str, data: Vec<Option<bool>>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_BOOLEAN,
            data: TypedColumn::Bool(data),
        });
        Ok(())
    }

    pub fn push_str(&mut self, name: &str, data: Vec<Option<String>>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_VARCHAR,
            data: TypedColumn::Varchar(data),
        });
        Ok(())
    }

    pub fn push_blob(&mut self, name: &str, data: Vec<Option<Vec<u8>>>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_BLOB,
            data: TypedColumn::Bytes(data),
        });
        Ok(())
    }

    pub fn push_geometry(&mut self, name: &str, data: Vec<Option<Vec<u8>>>) -> Result<()> {
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_GEOMETRY,
            data: TypedColumn::Bytes(data),
        });
        Ok(())
    }

    pub fn push_json_column(&mut self, name: &str, col: &JsonColumn) -> Result<()> {
        let (kind, data) = json_col_to_typed(col);
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind,
            data,
        });
        Ok(())
    }

    pub fn push_json_values(&mut self, name: &str, vals: &[Value]) -> Result<()> {
        let (kind, data) = json_values_to_typed(vals);
        self.columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind,
            data,
        });
        Ok(())
    }
}

pub fn json_col_to_typed(col: &JsonColumn) -> (u32, TypedColumn) {
    let mut parsed: Vec<Option<Value>> = Vec::with_capacity(col.len());
    for item in col.iter() {
        match item {
            None => parsed.push(None),
            Some(txt) => match serde_json::from_str::<Value>(txt) {
                Ok(Value::Null) => parsed.push(None),
                Ok(v) => parsed.push(Some(v)),
                Err(_) => parsed.push(Some(Value::String(txt.to_owned()))),
            },
        }
    }
    opt_values_to_typed(parsed)
}

pub fn json_values_to_typed(vals: &[Value]) -> (u32, TypedColumn) {
    let parsed: Vec<Option<Value>> = vals
        .iter()
        .map(|v| if v.is_null() { None } else { Some(v.clone()) })
        .collect();
    opt_values_to_typed(parsed)
}

fn opt_values_to_typed(parsed: Vec<Option<Value>>) -> (u32, TypedColumn) {
    let mut saw_bool = false;
    let mut saw_int = false;
    let mut saw_float = false;
    let mut saw_other = false;

    for v in parsed.iter().flatten() {
        match v {
            Value::Bool(_) => saw_bool = true,
            Value::Number(n) => {
                if n.is_i64() {
                    saw_int = true;
                } else {
                    saw_float = true;
                }
            }
            _ => saw_other = true,
        }
    }

    if saw_bool && !saw_int && !saw_float && !saw_other {
        let out = parsed
            .into_iter()
            .map(|o| o.and_then(|v| v.as_bool()))
            .collect();
        return (SKD_COL_BOOLEAN, TypedColumn::Bool(out));
    }
    if saw_int && !saw_float && !saw_bool && !saw_other {
        let out = parsed
            .into_iter()
            .map(|o| o.and_then(|v| v.as_i64()))
            .collect();
        return (SKD_COL_BIGINT, TypedColumn::BigInt(out));
    }
    if (saw_int || saw_float) && !saw_bool && !saw_other {
        let out = parsed
            .into_iter()
            .map(|o| o.and_then(|v| v.as_f64()).filter(|x| !x.is_nan()))
            .collect();
        return (SKD_COL_DOUBLE, TypedColumn::Double(out));
    }
    let out = parsed
        .into_iter()
        .map(|o| {
            o.map(|v| match v {
                Value::String(s) => s,
                other => other.to_string(),
            })
        })
        .collect();
    (SKD_COL_VARCHAR, TypedColumn::Varchar(out))
}

/// Convert a single-row key/value `serde_json::Value` check helper.
pub fn parse_hex_u64(s: &str) -> Result<u64> {
    u64::from_str_radix(s.trim(), 16).map_err(|e| anyhow::anyhow!("invalid hex u64 '{s}': {e}"))
}

pub fn decode_raw_scalar_le(scalar_type: &str, bytes: &[u8]) -> Result<f64> {
    Ok(match scalar_type {
        "byte" => bytes[0] as f64,
        "int8" => (bytes[0] as i8) as f64,
        "uint16" => u16::from_le_bytes(bytes[..2].try_into().unwrap()) as f64,
        "int16" => i16::from_le_bytes(bytes[..2].try_into().unwrap()) as f64,
        "uint32" => u32::from_le_bytes(bytes[..4].try_into().unwrap()) as f64,
        "int32" => i32::from_le_bytes(bytes[..4].try_into().unwrap()) as f64,
        "float32" => f32::from_le_bytes(bytes[..4].try_into().unwrap()) as f64,
        "float64" => f64::from_le_bytes(bytes[..8].try_into().unwrap()),
        other => bail!("unsupported scalar type '{other}'"),
    })
}

pub fn raw_scalar_width(scalar_type: &str) -> Result<usize> {
    Ok(match scalar_type {
        "byte" | "int8" => 1,
        "uint16" | "int16" => 2,
        "uint32" | "int32" | "float32" => 4,
        "float64" => 8,
        other => bail!("unsupported scalar type '{other}'"),
    })
}

/// Apply Skarve's exact mask/NoData/scale/offset normalization semantics.
/// Fails closed on non-finite unmasked samples (matching `AGENTS.md` Invariant #2).
pub fn normalize_pixel_sample(
    raw: f64,
    mask: u8,
    nodata: Option<f64>,
    scale: f64,
    offset: f64,
    is_float32: bool,
) -> Result<Option<f64>> {
    if mask == 0 {
        return Ok(None);
    }
    if let Some(nd) = nodata {
        let eff_nd = if is_float32 {
            let s = nd as f32;
            if s.is_finite() || !nd.is_finite() {
                f64::from(s)
            } else {
                nd
            }
        } else {
            nd
        };
        if raw == eff_nd || (raw.is_nan() && eff_nd.is_nan()) {
            return Ok(None);
        }
    }
    if !raw.is_finite() {
        bail!("non-finite valid raster sample encountered (NaN/Inf not masked by NoData)");
    }
    let decoded = raw * scale + offset;
    if !decoded.is_finite() {
        bail!("scaled raster sample overflowed to non-finite value");
    }
    Ok(Some(decoded))
}

/* ---------- Unified C FFI accessors for SkdTable ---------- */

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_free(table: *mut SkdTable) {
    if !table.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Box::from_raw(table) });
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_rows(table: *const SkdTable) -> usize {
    unsafe { table.as_ref() }.map_or(0, |t| t.rows)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_cols(table: *const SkdTable) -> usize {
    unsafe { table.as_ref() }.map_or(0, |t| t.columns.len())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_col_name(table: *const SkdTable, col: usize) -> *const c_char {
    unsafe { table.as_ref() }
        .and_then(|t| t.columns.get(col))
        .map_or(ptr::null(), |c| c.name.as_ptr())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_col_kind(table: *const SkdTable, col: usize) -> u32 {
    unsafe { table.as_ref() }
        .and_then(|t| t.columns.get(col))
        .map_or(SKD_COL_VARCHAR, |c| c.kind)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_cell_i64(
    table: *const SkdTable,
    row: usize,
    col: usize,
    val_out: *mut i64,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let val = match &c.data {
        TypedColumn::RowIndex(rows) if row < *rows => Some(row as i64),
        TypedColumn::BigInt(v) => v.get(row).copied().flatten(),
        _ => None,
    };
    let Some(v) = val else { return false };
    unsafe {
        *val_out = v;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_cell_f64(
    table: *const SkdTable,
    row: usize,
    col: usize,
    val_out: *mut f64,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let val = match &c.data {
        TypedColumn::Double(v) => v.get(row).copied().flatten().filter(|x| !x.is_nan()),
        TypedColumn::StatsF64(v) => v.get(row).copied().filter(|x| !x.is_nan()),
        _ => None,
    };
    let Some(v) = val else { return false };
    unsafe {
        *val_out = v;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_cell_bool(
    table: *const SkdTable,
    row: usize,
    col: usize,
    val_out: *mut bool,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let TypedColumn::Bool(v) = &c.data else {
        return false;
    };
    let Some(b) = v.get(row).copied().flatten() else {
        return false;
    };
    unsafe {
        *val_out = b;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_table_cell_bytes(
    table: *const SkdTable,
    row: usize,
    col: usize,
    ptr_out: *mut *const u8,
    len_out: *mut usize,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let bytes: Option<&[u8]> = match &c.data {
        TypedColumn::Varchar(v) => v.get(row).and_then(|o| o.as_deref()).map(str::as_bytes),
        TypedColumn::Bytes(v) => v.get(row).and_then(|o| o.as_deref()),
        _ => None,
    };
    let Some(b) = bytes else {
        return false;
    };
    unsafe {
        *ptr_out = b.as_ptr();
        *len_out = b.len();
    }
    true
}
