//! Zones in all formats that GDAL reads, such as GeoPackage, Shapefile and FlatGeobuf.
use super::{Features, Outlines, PIECE, Values, Wanted, check_columns, is_url, refusal, wkb};
use crate::{geotiff_crs::crs_name, model::check_cancel};
use anyhow::{Context, Result, anyhow, bail, ensure};
use gdal::{
    Dataset, DatasetOptions, GdalOpenFlags,
    errors::GdalError,
    vector::{Feature, Layer, LayerAccess, LayerCaps},
};
use gdal_sys::{
    CPLErr, OGRErr, OGRFeatureH, OGRFieldSubType, OGRFieldType, OGRGeometryH, OGRwkbByteOrder,
};
use serde::Serialize;
use serde_json::value::{RawValue, to_raw_value};
use std::{
    ffi::{CStr, CString, c_char, c_int},
    ptr::{null, null_mut},
    slice,
    sync::atomic::AtomicBool,
};

/// While it exists, GDAL does not print what goes wrong in this thread. It is in the errors.
struct Quiet;

impl Quiet {
    fn new() -> Self {
        unsafe {
            gdal_sys::CPLPushErrorHandler(Some(gdal_sys::CPLQuietErrorHandler));
            gdal_sys::CPLErrorReset();
        }
        Self
    }

    /// Fails if something went wrong that no function has returned as an error.
    fn check(&self) -> Result<()> {
        let kind = unsafe { gdal_sys::CPLGetLastErrorType() };
        if kind == CPLErr::CE_Failure || kind == CPLErr::CE_Fatal {
            bail!("{}", text(unsafe { gdal_sys::CPLGetLastErrorMsg() }));
        }
        Ok(())
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        unsafe { gdal_sys::CPLPopErrorHandler() };
    }
}

fn text(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

/// One column with properties.
#[derive(Clone, Copy)]
struct Field {
    index: c_int,
    kind: OGRFieldType::Type,
    subtype: OGRFieldSubType::Type,
}

impl Field {
    /// The value in one feature as JSON, or `None` if it has none.
    fn read(self, feature: OGRFeatureH) -> Result<Option<Box<RawValue>>> {
        let at = self.index;
        if unsafe { gdal_sys::OGR_F_IsFieldSetAndNotNull(feature, at) } == 0 {
            return Ok(None);
        }
        Ok(Some(match self.kind {
            OGRFieldType::OFTInteger => {
                let value = unsafe { gdal_sys::OGR_F_GetFieldAsInteger(feature, at) };
                match self.subtype {
                    OGRFieldSubType::OFSTBoolean => to_raw_value(&(value != 0))?,
                    _ => to_raw_value(&value)?,
                }
            }
            OGRFieldType::OFTInteger64 => {
                to_raw_value(&unsafe { gdal_sys::OGR_F_GetFieldAsInteger64(feature, at) })?
            }
            OGRFieldType::OFTReal => {
                let value = unsafe { gdal_sys::OGR_F_GetFieldAsDouble(feature, at) };
                match self.subtype {
                    _ if !value.is_finite() => return Ok(None),
                    // Such as 0.1 and not 0.10000000149011612.
                    OGRFieldSubType::OFSTFloat32 => to_raw_value(&(value as f32))?,
                    _ => to_raw_value(&value)?,
                }
            }
            OGRFieldType::OFTIntegerList => {
                read_list(|n| unsafe { gdal_sys::OGR_F_GetFieldAsIntegerList(feature, at, n) })?
            }
            OGRFieldType::OFTInteger64List => {
                read_list(|n| unsafe { gdal_sys::OGR_F_GetFieldAsInteger64List(feature, at, n) })?
            }
            OGRFieldType::OFTRealList => {
                read_list(|n| unsafe { gdal_sys::OGR_F_GetFieldAsDoubleList(feature, at, n) })?
            }
            OGRFieldType::OFTStringList => {
                let list = unsafe { gdal_sys::OGR_F_GetFieldAsStringList(feature, at) };
                let count = unsafe { gdal_sys::CSLCount(list.cast()) };
                let items = (0..count as usize).map(|i| text(unsafe { *list.add(i) }));
                to_raw_value(&items.collect::<Vec<_>>())?
            }
            OGRFieldType::OFTDate => {
                let [mut year, mut month, mut day, mut rest] = [0; 4];
                let rest: *mut c_int = &mut rest;
                unsafe {
                    gdal_sys::OGR_F_GetFieldAsDateTime(
                        feature, at, &mut year, &mut month, &mut day, rest, rest, rest, rest,
                    )
                };
                to_raw_value(&format!("{year:04}-{month:02}-{day:02}"))?
            }
            OGRFieldType::OFTDateTime => to_raw_value(&text(unsafe {
                gdal_sys::OGR_F_GetFieldAsISO8601DateTime(feature, at, null_mut())
            }))?,
            _ => {
                let value = text(unsafe { gdal_sys::OGR_F_GetFieldAsString(feature, at) });
                match self.subtype {
                    OGRFieldSubType::OFSTJSON => match RawValue::from_string(value.clone()) {
                        Ok(value) => value,
                        Err(_) => to_raw_value(&value)?,
                    },
                    _ => to_raw_value(&value)?,
                }
            }
        }))
    }
}

/// Read a list of numbers, given a function that returns where it is and sets its length.
fn read_list<T: Serialize>(find: impl FnOnce(*mut c_int) -> *const T) -> Result<Box<RawValue>> {
    let mut count = 0;
    let first = find(&mut count);
    let list = match usize::try_from(count) {
        Ok(count) if count > 0 && !first.is_null() => unsafe {
            slice::from_raw_parts(first, count)
        },
        _ => &[],
    };
    Ok(to_raw_value(list)?)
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

    let mut outlines = Outlines::default();
    let mut columns: Vec<Values> = vec![Vec::new(); names.len()];
    let mut add = |i: usize, feature: Feature<'_>| -> Result<()> {
        if i % PIECE == 0 {
            check_cancel(cancel)?;
        }
        let feature = unsafe { feature.c_feature() };
        let outline = unsafe { gdal_sys::OGR_F_GetGeometryRef(feature) };
        outlines.push(|out| {
            if outline.is_null() {
                return Ok(());
            }
            if !wanted.geometries {
                return write_wkb(outline, out);
            }
            let mut bytes = Vec::new();
            write_wkb(outline, &mut bytes)?;
            wkb::to_geojson(&bytes, out)
        })?;
        for (column, field) in columns.iter_mut().zip(&fields) {
            column.push(field.read(feature)?);
        }
        Ok(())
    };
    for (i, feature) in layer.features().enumerate() {
        add(i, feature).with_context(|| format!("zone {i}"))?;
    }
    // The end of the zones and a damaged file look the same.
    quiet.check()?;
    let crs = layer.spatial_ref().map(|crs| crs_name(&crs)).transpose()?;
    Ok(Features {
        outlines,
        crs: crs.flatten(),
        implied_crs: None,
        columns: names.into_iter().zip(columns).collect(),
    })
}

pub(super) fn read(wanted: &Wanted<'_>, cancel: &AtomicBool) -> Result<Features> {
    let quiet = Quiet::new();
    let options = DatasetOptions {
        open_flags: GdalOpenFlags::GDAL_OF_READONLY
            | GdalOpenFlags::GDAL_OF_VECTOR
            | GdalOpenFlags::GDAL_OF_VERBOSE_ERROR,
        ..Default::default()
    };
    let path = match is_url(wanted.path) {
        true => format!("/vsicurl/{}", wanted.path),
        false => wanted.path.to_owned(),
    };
    let dataset = Dataset::open_ex(path, options).map_err(|error| match error {
        GdalError::NullPointer { msg, .. } if !msg.is_empty() => anyhow!(msg),
        error => error.into(),
    })?;
    let names = || {
        dataset
            .layers()
            .map(|layer| layer.name())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let layer = match wanted.layer {
        Some(name) => dataset.layer_by_name(name),
        None => dataset.layer(0),
    };
    let mut layer = layer.ok().ok_or_else(|| match wanted.layer {
        Some(name) => refusal(format!("there is no layer {name}; there are {}", names())),
        None => anyhow!("it has no layers"),
    })?;
    unsafe { gdal_sys::CPLErrorReset() };
    read_layer(&mut layer, wanted, &quiet, cancel)
}
