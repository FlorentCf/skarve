//! Zones in all formats that GDAL reads, such as GeoPackage, Shapefile and FlatGeobuf.
use super::{
    Features, PARQUET, PIECE, Part, Time, Wanted, check_columns, copy_json, download, is_url,
    other_layers, path_of, refusal, write_json,
};
use crate::{
    buckets,
    gdal_errors::{Quiet, text},
    geotiff_crs::crs_name,
    model::check_cancel,
};
use anyhow::{Context, Result, anyhow, ensure};
use gdal::{
    Dataset, DatasetOptions, DriverManager, GdalOpenFlags,
    errors::GdalError,
    vector::{Feature, Layer, LayerAccess, LayerCaps},
    vsi::{create_mem_file, unlink_mem_file},
};
use gdal_sys::{OGRErr, OGRFeatureH, OGRFieldSubType, OGRFieldType, OGRGeometryH, OGRwkbByteOrder};
use serde::Serialize;
use std::{
    ffi::{CString, c_char, c_int},
    ptr::{null, null_mut},
    slice,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
};

/// One column with properties.
#[derive(Clone, Copy)]
struct Field {
    index: c_int,
    kind: OGRFieldType::Type,
    subtype: OGRFieldSubType::Type,
}

impl Field {
    /// Write the value in one feature as JSON, or nothing if it has none.
    fn write(self, feature: OGRFeatureH, out: &mut Vec<u8>) -> Result<()> {
        let at = self.index;
        if unsafe { gdal_sys::OGR_F_IsFieldSetAndNotNull(feature, at) } == 0 {
            return Ok(());
        }
        match self.kind {
            OGRFieldType::OFTInteger => {
                let value = unsafe { gdal_sys::OGR_F_GetFieldAsInteger(feature, at) };
                match self.subtype {
                    OGRFieldSubType::OFSTBoolean => write_json(value != 0, out),
                    _ => write_json(value, out),
                }
            }
            OGRFieldType::OFTInteger64 => {
                let value = unsafe { gdal_sys::OGR_F_GetFieldAsInteger64(feature, at) };
                write_json(value, out)
            }
            OGRFieldType::OFTReal => {
                let value = unsafe { gdal_sys::OGR_F_GetFieldAsDouble(feature, at) };
                match self.subtype {
                    _ if !value.is_finite() => Ok(()),
                    // Such as 0.1 and not 0.10000000149011612.
                    OGRFieldSubType::OFSTFloat32 => write_json(value as f32, out),
                    _ => write_json(value, out),
                }
            }
            OGRFieldType::OFTIntegerList => write_list(
                |n| unsafe { gdal_sys::OGR_F_GetFieldAsIntegerList(feature, at, n) },
                out,
            ),
            OGRFieldType::OFTInteger64List => write_list(
                |n| unsafe { gdal_sys::OGR_F_GetFieldAsInteger64List(feature, at, n) },
                out,
            ),
            OGRFieldType::OFTRealList => write_list(
                |n| unsafe { gdal_sys::OGR_F_GetFieldAsDoubleList(feature, at, n) },
                out,
            ),
            OGRFieldType::OFTStringList => {
                let list = unsafe { gdal_sys::OGR_F_GetFieldAsStringList(feature, at) };
                let count = unsafe { gdal_sys::CSLCount(list.cast()) };
                let items = (0..count as usize).map(|i| text(unsafe { *list.add(i) }));
                write_json(items.collect::<Vec<_>>(), out)
            }
            OGRFieldType::OFTDate => {
                let [mut year, mut month, mut day, mut rest] = [0; 4];
                let rest: *mut c_int = &mut rest;
                unsafe {
                    gdal_sys::OGR_F_GetFieldAsDateTime(
                        feature, at, &mut year, &mut month, &mut day, rest, rest, rest, rest,
                    )
                };
                write_json(format!("{year:04}-{month:02}-{day:02}"), out)
            }
            OGRFieldType::OFTDateTime => {
                let value =
                    unsafe { gdal_sys::OGR_F_GetFieldAsISO8601DateTime(feature, at, null_mut()) };
                write_json(text(value), out)
            }
            _ => {
                let value = text(unsafe { gdal_sys::OGR_F_GetFieldAsString(feature, at) });
                match self.subtype {
                    OGRFieldSubType::OFSTJSON => copy_json(&value, out),
                    _ => write_json(value, out),
                }
            }
        }
    }
}

/// Write a list of numbers, given a function that returns where it is and sets its length.
fn write_list<T: Serialize>(
    find: impl FnOnce(*mut c_int) -> *const T,
    out: &mut Vec<u8>,
) -> Result<()> {
    let mut count = 0;
    let first = find(&mut count);
    let list = match usize::try_from(count) {
        Ok(count) if count > 0 && !first.is_null() => unsafe {
            slice::from_raw_parts(first, count)
        },
        _ => &[],
    };
    write_json(list, out)
}

/// Append an outline to `out` as WKB. Curves become many short lines.
fn write_wkb(outline: OGRGeometryH, out: &mut Vec<u8>) -> Result<()> {
    if unsafe { gdal_sys::OGR_G_HasCurveGeometry(outline, 1) } != 0 {
        let lines = unsafe { gdal_sys::OGR_G_GetLinearGeometry(outline, 0., null_mut()) };
        ensure!(!lines.is_null(), "cannot read the curves of a zone");
        let result = write_wkb(lines, out);
        unsafe { gdal_sys::OGR_G_DestroyGeometry(lines) };
        return result;
    }
    let size = unsafe { gdal_sys::OGR_G_WkbSizeEx(outline) };
    let start = out.len();
    out.resize(start + size, 0);
    let target = out[start..].as_mut_ptr();
    let order = OGRwkbByteOrder::wkbNDR;
    let answer = unsafe { gdal_sys::OGR_G_ExportToIsoWkb(outline, order, target) };
    ensure!(
        answer == OGRErr::OGRERR_NONE,
        "cannot read the outline of a zone"
    );
    Ok(())
}

/// Tell GDAL which columns nobody needs.
fn ignore_fields(layer: &Layer<'_>, names: &[String]) -> Result<()> {
    if !layer.has_capability(LayerCaps::OLCIgnoreFields) {
        return Ok(());
    }
    let names = names.iter().map(|name| CString::new(&name[..]));
    let names = names.collect::<Result<Vec<_>, _>>()?;
    let mut list: Vec<*const c_char> = names.iter().map(|name| name.as_ptr()).collect();
    list.push(null());
    unsafe { gdal_sys::OGR_L_SetIgnoredFields(layer.c_layer(), list.as_mut_ptr()) };
    Ok(())
}

fn read_layer(
    layer: &mut Layer<'_>,
    wanted: &Wanted<'_>,
    quiet: &Quiet,
    cancel: &AtomicBool,
) -> Result<Features> {
    let all: Vec<String> = layer.defn().fields().map(|field| field.name()).collect();
    let names = wanted.include.names(|| Ok(all.clone()))?;
    check_columns(
        &names,
        |name| all.iter().any(|field| field == name),
        || all.clone(),
    )?;
    let definition = unsafe { gdal_sys::OGR_L_GetLayerDefn(layer.c_layer()) };
    let field = |name: &String| {
        let index = all
            .iter()
            .position(|field| field == name)
            .unwrap_or_default() as c_int;
        let field = unsafe { gdal_sys::OGR_FD_GetFieldDefn(definition, index) };
        let kind = unsafe { gdal_sys::OGR_Fld_GetType(field) };
        let subtype = unsafe { gdal_sys::OGR_Fld_GetSubType(field) };
        Field {
            index,
            kind,
            subtype,
        }
    };
    let fields: Vec<Field> = names.iter().map(field).collect();
    let others: Vec<String> = all
        .iter()
        .filter(|name| !names.contains(name))
        .cloned()
        .collect();
    ignore_fields(layer, &others)?;

    let mut parts = Vec::new();
    let mut add = |i: usize, feature: Feature<'_>| -> Result<()> {
        if i % PIECE == 0 {
            check_cancel(cancel)?;
            parts.push(Part::new(names.len()));
        }
        let part = parts.last_mut().context("there is a part")?;
        let feature = unsafe { feature.c_feature() };
        let outline = unsafe { gdal_sys::OGR_F_GetGeometryRef(feature) };
        part.outlines.push(|out| match outline.is_null() {
            true => Ok(()),
            false => wanted.form.write(out, |_, out| write_wkb(outline, out)),
        })?;
        for (column, field) in part.columns.iter_mut().zip(&fields) {
            column.push(|out| field.write(feature, out))?;
        }
        Ok(())
    };
    for (i, feature) in layer.features().enumerate() {
        add(i, feature).with_context(|| format!("zone {i}"))?;
    }
    // The end of the zones and a damaged file look the same.
    quiet.check()?;
    let crs = layer.spatial_ref().map(|crs| crs_name(&crs)).transpose()?;
    let time = |(name, field): (&String, &Field)| {
        let kind = match field.kind {
            OGRFieldType::OFTDate => Time::Date,
            OGRFieldType::OFTDateTime => Time::DateTime,
            _ => return None,
        };
        Some((name.clone(), kind))
    };
    Ok(Features {
        crs: crs.flatten(),
        times: names.iter().zip(&fields).filter_map(time).collect(),
        ..Features::from_parts(names, parts)
    })
}

/// A file that GDAL can read from memory, by its path there.
struct InMemory(String);

impl InMemory {
    fn new(path: &str, bytes: Vec<u8>) -> Result<Self> {
        static NUMBER: AtomicU64 = AtomicU64::new(0);
        let number = NUMBER.fetch_add(1, Relaxed);
        let name = path.rsplit('/').next().unwrap_or_default();
        let path = format!("/vsimem/skarve_zones_{number}/{name}");
        create_mem_file(&path, bytes)?;
        Ok(Self(path))
    }
}

impl Drop for InMemory {
    fn drop(&mut self) {
        let _ = unlink_mem_file(&self.0);
    }
}

/// Whether GDAL may be able to read files with this suffix. It seldom has its driver for Parquet.
pub(super) fn knows(suffix: &str) -> bool {
    !PARQUET.contains(&suffix) || DriverManager::get_driver_by_name("Parquet").is_ok()
}

/// Read a file whose name has this suffix.
pub(super) fn read(suffix: &str, wanted: &Wanted<'_>, cancel: &AtomicBool) -> Result<Features> {
    let quiet = Quiet::new();
    let options = DatasetOptions {
        open_flags: GdalOpenFlags::GDAL_OF_READONLY
            | GdalOpenFlags::GDAL_OF_VECTOR
            | GdalOpenFlags::GDAL_OF_VERBOSE_ERROR,
        ..Default::default()
    };
    let path = path_of(wanted.path);
    let packed = match suffix {
        // GDAL itself knows these.
        "zip" if path.to_ascii_lowercase().ends_with(".gdb.zip") => "",
        "zip" => "/vsizip/",
        "gz" => "/vsigzip/",
        _ => "",
    };
    // GDAL would look for the keys of a bucket in its own way.
    let copy = match buckets::is_address(wanted.path) {
        true => Some(InMemory::new(&path, download(wanted.path, cancel)?)?),
        false => None,
    };
    let path = match &copy {
        Some(copy) => format!("{packed}{}", copy.0),
        None if is_url(wanted.path) => format!("{packed}/vsicurl/{}", wanted.path),
        None => format!("{packed}{path}"),
    };
    let dataset = Dataset::open_ex(path, options).map_err(|error| match error {
        GdalError::NullPointer { msg, .. } if !msg.is_empty() => anyhow!(msg),
        error => error.into(),
    })?;
    let names = || dataset.layers().map(|layer| layer.name());
    let layer = match wanted.layer {
        Some(name) => dataset.layer_by_name(name),
        None => dataset.layer(0),
    };
    let mut layer = layer.ok().ok_or_else(|| match wanted.layer {
        Some(name) => {
            let names = names().collect::<Vec<_>>().join(", ");
            refusal(format!("there is no layer {name}; there are {names}"))
        }
        None => anyhow!("it has no layers"),
    })?;
    unsafe { gdal_sys::CPLErrorReset() };
    let mut found = read_layer(&mut layer, wanted, &quiet, cancel)?;
    if wanted.layer.is_none() && dataset.layer_count() > 1 {
        found
            .warnings
            .push(other_layers(&names().collect::<Vec<_>>()));
    }
    Ok(found)
}
