//! Points in one coordinate reference system (CRS), and the same places in another.
//!
//! GDAL does the calculations with PROJ, and `proj_native` does in builds without GDAL. What they
//! do not know, the calling program may: the Python package asks pyproj. The coordinates always
//! have x first, or longitude.
#[cfg(feature = "gdal")]
use anyhow::Context;
use anyhow::{Result, bail, ensure};
use geo::Coord;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::{PoisonError, RwLock},
};

/// Points that are moved at once.
const CHUNK: usize = 4096;
/// Space for the reason why the calling program cannot move points.
const REASON_BYTES: usize = 1024;

/// Moves points from one CRS to another. Every thread needs its own.
pub(crate) struct Projection {
    way: Way,
    x: Vec<f64>,
    y: Vec<f64>,
}

enum Way {
    #[cfg(feature = "gdal")]
    Gdal(gdal_way::Transform),
    #[cfg(not(feature = "gdal"))]
    Native([crate::proj_native::NativeCrs; 2]),
    Caller(Caller, [CString; 2]),
}

impl Projection {
    /// `None` if both names mean the same CRS.
    pub fn new(from: &str, to: &str) -> Result<Option<Self>> {
        if from == to {
            return Ok(None);
        }
        ensure!(
            !from.trim().is_empty() && !to.trim().is_empty(),
            "explicit source and target CRS definitions are required for reprojection"
        );
        let way = match (built_in(from, to), caller()) {
            (Err(fault), Some(caller)) => match caller.way(from, to) {
                Ok(way) => way,
                Err(reason) => bail!("{fault:#}; {reason:#}"),
            },
            (way, _) => way?,
        };
        Ok(way.map(|way| Self {
            way,
            x: Vec::new(),
            y: Vec::new(),
        }))
    }

    /// Move points. Those that have no place in the other CRS become NaN.
    pub fn apply(&mut self, points: &mut [Coord<f64>]) -> Result<()> {
        for points in points.chunks_mut(CHUNK) {
            self.x.clear();
            self.y.clear();
            self.x.extend(points.iter().map(|p| p.x));
            self.y.extend(points.iter().map(|p| p.y));
            let (x, y) = (&mut self.x[..], &mut self.y[..]);
            match &self.way {
                #[cfg(feature = "gdal")]
                Way::Gdal(transform) => transform.apply(x, y),
                #[cfg(not(feature = "gdal"))]
                Way::Native([from, to]) => {
                    for (x, y) in x.iter_mut().zip(y) {
                        let moved = crate::proj_native::transform(*from, *to, *x, *y);
                        (*x, *y) = moved.unwrap_or((f64::NAN, f64::NAN));
                    }
                }
                Way::Caller(caller, names) => caller.apply(names, x, y)?,
            }
            for ((p, &x), &y) in points.iter_mut().zip(&self.x).zip(&self.y) {
                let exists = x.is_finite() && y.is_finite();
                (p.x, p.y) = if exists { (x, y) } else { (f64::NAN, f64::NAN) };
            }
        }
        Ok(())
    }
}

/// The CRS with the longitudes and latitudes in degrees that another CRS is based on.
pub(crate) fn geographic(crs: &str) -> Result<String> {
    #[cfg(feature = "gdal")]
    if let Ok(crs) = gdal_way::parse(crs) {
        let base = crs.geog_cs()?.to_wkt()?;
        // Those of some old maps, such as the ones of France, are in grads.
        if crate::longitudes::are_degrees(&base) {
            return Ok(base);
        }
    }
    let _ = crs;
    Ok("EPSG:4326".to_owned())
}

#[cfg(feature = "gdal")]
fn built_in(from: &str, to: &str) -> Result<Option<Way>> {
    let source = gdal_way::parse(from)
        .with_context(|| format!("invalid query CRS for reprojection: {from}"))?;
    let target = gdal_way::parse(to)
        .with_context(|| format!("invalid source raster CRS for reprojection: {to}"))?;
    let transform = gdal_way::Transform::new(source, target)
        .with_context(|| format!("cannot build coordinate transform from {from} to {to}"))?;
    Ok(transform.map(Way::Gdal))
}

#[cfg(not(feature = "gdal"))]
fn built_in(from: &str, to: &str) -> Result<Option<Way>> {
    use crate::proj_native::parse_crs;
    let (Some(source), Some(target)) = (parse_crs(from), parse_crs(to)) else {
        bail!(
            "CRS transformation requires the 'gdal' feature for CRS outside WGS84 / WebMercator / WGS84 UTM Zones 1-60 ({from} -> {to})"
        );
    };
    Ok((source != target).then_some(Way::Native([source, target])))
}

#[cfg(feature = "gdal")]
mod gdal_way {
    use super::{Result, bail};
    use gdal::spatial_ref::{AxisMappingStrategy, SpatialRef};
    use std::ffi::c_int;

    pub fn parse(crs: &str) -> Result<SpatialRef> {
        Ok(SpatialRef::from_definition(crs)?)
    }

    pub struct Transform(gdal_sys::OGRCoordinateTransformationH);

    // GDAL gives it to the thread that uses it, each time.
    unsafe impl Send for Transform {}

    impl Transform {
        /// `None` if both are the same CRS.
        pub fn new(mut source: SpatialRef, mut target: SpatialRef) -> Result<Option<Self>> {
            // Without a mapping of the axes, the order of longitude and latitude makes no
            // difference.
            if source == target {
                return Ok(None);
            }
            source.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
            target.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
            let handle = unsafe {
                gdal_sys::OCTNewCoordinateTransformation(source.to_c_hsrs(), target.to_c_hsrs())
            };
            if handle.is_null() {
                let reason = unsafe { std::ffi::CStr::from_ptr(gdal_sys::CPLGetLastErrorMsg()) };
                bail!("{}", reason.to_string_lossy());
            }
            Ok(Some(Self(handle)))
        }

        /// Points without a place in the other CRS become infinite.
        pub fn apply(&self, x: &mut [f64], y: &mut [f64]) {
            let count = c_int::try_from(x.len()).expect("one chunk");
            // GDAL would print a line for each point that it cannot move.
            unsafe {
                gdal_sys::CPLPushErrorHandler(Some(gdal_sys::CPLQuietErrorHandler));
                gdal_sys::OCTTransform(
                    self.0,
                    count,
                    x.as_mut_ptr(),
                    y.as_mut_ptr(),
                    std::ptr::null_mut(),
                );
                gdal_sys::CPLPopErrorHandler();
            }
        }
    }

    impl Drop for Transform {
        fn drop(&mut self) {
            unsafe { gdal_sys::OCTDestroyCoordinateTransformation(self.0) }
        }
    }
}

/// Points that the calling program is asked to move from one CRS to another.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SkarvePoints {
    /// Both CRSs as the program or the raster names them, as text that ends with a 0.
    pub from_crs: *const c_char,
    pub to_crs: *const c_char,
    /// How many points. With 0, the only question is whether the program can do it.
    pub count: usize,
    /// The coordinates, x or longitude first. They are changed in place. A point without a place
    /// in the other CRS becomes NaN or infinite.
    pub x: *mut f64,
    pub y: *mut f64,
    /// Memory for the reason if the program cannot do it, as text that ends with a 0.
    pub reason: *mut c_char,
    pub reason_bytes: usize,
}

/// Moves points. Returns [`MOVED`] or [`SAME`]. Anything else means that it failed.
pub type MovePoints =
    unsafe extern "C" fn(context: *mut c_void, points: *const SkarvePoints) -> i32;
/// All points are moved.
pub const MOVED: i32 = 1;
/// Both names mean the same CRS.
pub const SAME: i32 = 2;

#[derive(Clone, Copy)]
struct Caller {
    move_points: MovePoints,
    context: *mut c_void,
}

// SAFETY: whoever names a function promises that any thread can call it.
unsafe impl Send for Caller {}
unsafe impl Sync for Caller {}

static CALLER: RwLock<Option<Caller>> = RwLock::new(None);

/// Ask the calling program about any CRS that this build does not know.
///
/// # Safety
/// From now on, any thread must be able to call `move_points` with `context`, and it may write
/// nothing but the coordinates and the reason of its points.
pub unsafe fn set_caller(move_points: Option<MovePoints>, context: *mut c_void) {
    let caller = move_points.map(|move_points| Caller {
        move_points,
        context,
    });
    *CALLER.write().unwrap_or_else(PoisonError::into_inner) = caller;
}

fn caller() -> Option<Caller> {
    *CALLER.read().unwrap_or_else(PoisonError::into_inner)
}

impl Caller {
    fn way(self, from: &str, to: &str) -> Result<Option<Way>> {
        let names = [CString::new(from)?, CString::new(to)?];
        let answer = self.call(&names, &mut [], &mut [])?;
        Ok((answer != SAME).then_some(Way::Caller(self, names)))
    }

    fn apply(self, names: &[CString; 2], x: &mut [f64], y: &mut [f64]) -> Result<()> {
        self.call(names, x, y).map(|_| ())
    }

    fn call(self, [from, to]: &[CString; 2], x: &mut [f64], y: &mut [f64]) -> Result<i32> {
        let mut reason = [0_u8; REASON_BYTES];
        let points = SkarvePoints {
            from_crs: from.as_ptr(),
            to_crs: to.as_ptr(),
            count: x.len(),
            x: x.as_mut_ptr(),
            y: y.as_mut_ptr(),
            reason: reason.as_mut_ptr().cast(),
            reason_bytes: REASON_BYTES,
        };
        let answer = unsafe { (self.move_points)(self.context, &points) };
        if ![MOVED, SAME].contains(&answer) {
            let reason = CStr::from_bytes_until_nul(&reason).unwrap_or_default();
            let reason = reason.to_string_lossy();
            ensure!(!reason.is_empty(), "the program cannot do that either");
            bail!("{reason}");
        }
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Knows two CRSs that nobody else does. One has its origin at (100, 1000) of the other.
    unsafe extern "C" fn move_points(context: *mut c_void, points: *const SkarvePoints) -> i32 {
        assert!(context.is_null());
        let points = unsafe { &*points };
        let [from, to] = [points.from_crs, points.to_crs].map(|crs| {
            let crs = unsafe { CStr::from_ptr(crs) };
            crs.to_str().unwrap()
        });
        let sign = match (from, to) {
            ("TEST:1", "TEST:2") => 1.,
            ("TEST:2", "TEST:1") => -1.,
            ("TEST:1", "TEST:ONE") => return SAME,
            _ => {
                // Other tests may ask as well, with longer names.
                let reason = format!("no way from {from:.40}\0");
                let reason = reason.as_bytes();
                unsafe {
                    reason
                        .as_ptr()
                        .copy_to_nonoverlapping(points.reason.cast(), reason.len());
                }
                return 0;
            }
        };
        for i in 0..points.count {
            unsafe {
                *points.x.add(i) -= sign * 100.;
                *points.y.add(i) -= sign * 1000.;
                if *points.x.add(i) < 0. {
                    *points.x.add(i) = f64::INFINITY;
                }
            }
        }
        MOVED
    }

    #[test]
    fn the_calling_program_can_move_points() {
        let find = |from, to| Projection::new(from, to).map(|way| way.is_some());
        let known = find("EPSG:4326", "EPSG:32631").unwrap();
        let before = find("TEST:1", "TEST:2").unwrap_err().to_string();
        unsafe { set_caller(Some(move_points), std::ptr::null_mut()) };
        assert!(find("TEST:1", "TEST:2").unwrap() && known);
        assert!(!find("TEST:1", "TEST:ONE").unwrap());
        let fault = find("TEST:3", "TEST:2").unwrap_err().to_string();
        assert!(fault.ends_with("; no way from TEST:3"), "{fault}");
        assert!(fault.len() > before.len(), "{fault}");

        // More points than fit into one call.
        let mut way = Projection::new("TEST:1", "TEST:2").unwrap().unwrap();
        let points = (0..10_000).map(|i| Coord::from((f64::from(i), 5.)));
        let mut points: Vec<Coord<f64>> = points.collect();
        way.apply(&mut points).unwrap();
        for (i, p) in (0..).zip(&points) {
            if i < 100 {
                assert!(p.x.is_nan() && p.y.is_nan(), "{p:?}");
            } else {
                assert_eq!((p.x, p.y), (f64::from(i) - 100., -995.));
            }
        }
        unsafe { set_caller(None, std::ptr::null_mut()) };
        assert!(find("TEST:1", "TEST:2").is_err());
    }
}
