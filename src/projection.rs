//! Points in one coordinate reference system (CRS), and the same places in another.
//!
//! GDAL does the calculations with PROJ, and `proj_native` does in builds without GDAL. What they
//! do not know, the calling program may: the Python package asks pyproj. The coordinates always
//! have x first, or longitude.
use crate::{longitudes::are_degrees, proj_native::authority_and_code};
#[cfg(feature = "gdal")]
use anyhow::Context;
use anyhow::{Result, bail, ensure};
use geo::Coord;
use std::{
    borrow::Cow,
    ffi::{CStr, CString, c_char, c_void},
    sync::{PoisonError, RwLock},
};

/// Points that are moved at once.
const CHUNK: usize = 4096;
/// Space for the text with which the calling program answers.
const TEXT_BYTES: usize = 8192;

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
        let code = |crs| {
            let (authority, code) = authority_and_code(crs)?;
            Some((authority.to_ascii_uppercase(), code.to_ascii_uppercase()))
        };
        if from == to || code(from).is_some_and(|known| code(to) == Some(known)) {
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

/// Whether both names mean the same CRS. The calling program may know this better, for example that
/// two descriptions of a polar projection only disagree on where its axes point.
pub(crate) fn is_same(one: &str, other: &str) -> Result<bool> {
    let found = Projection::new(one, other)?;
    let Some(Projection { way, .. }) = found else {
        return Ok(true);
    };
    let is_asked = matches!(way, Way::Caller(..));
    let caller = caller().filter(|_| !is_asked);
    Ok(caller.is_some_and(|caller| matches!(caller.way(one, other), Ok(None))))
}

/// What a CRS is called: its code, or the name that its description starts with.
pub(crate) fn title(crs: &str) -> Cow<'_, str> {
    // Such as `urn:ogc:def:crs:EPSG::4326`, with a version between the last two colons.
    let words: Vec<&str> = crs.splitn(8, ':').collect();
    if let ["urn", "ogc", "def", "crs", authority, _, code] = words[..] {
        return format!("{authority}:{code}").into();
    }
    let is_json = crs.trim_start().starts_with('{');
    let rest = crs.split_once(if is_json { "\"name\":" } else { "[" });
    let name = rest.and_then(|(_, rest)| rest.split('"').nth(1));
    let name = name.unwrap_or(crs);
    name.get(..200).unwrap_or(name).into()
}

/// The CRS with the longitudes and latitudes in degrees that another CRS is based on. It has the
/// poles of the Earth, and is the same CRS if that does.
pub(crate) fn geographic(crs: &str) -> Result<String> {
    #[cfg(feature = "gdal")]
    let base = match gdal_way::parse(crs) {
        Ok(crs) => {
            let base = crs.geog_cs().ok().context("it is not tied to the Earth")?;
            let base = base.to_wkt()?;
            unturned(&base).unwrap_or(base)
        }
        Err(_) => String::new(),
    };
    #[cfg(not(feature = "gdal"))]
    let base = match (crate::proj_native::parse_crs(crs), caller()) {
        (None, _) if are_degrees(crs) && !is_turned(crs) => crs.to_owned(),
        (None, Some(caller)) => caller.base(crs).unwrap_or_default(),
        _ => String::new(),
    };
    // Those of some old maps, such as the ones of France, are in grads.
    Ok(if are_degrees(&base) {
        base
    } else {
        "EPSG:4326".to_owned()
    })
}

/// Whether the description of a CRS in degrees says that its poles are not those of the Earth.
#[cfg(not(feature = "gdal"))]
fn is_turned(crs: &str) -> bool {
    let crs = crs.to_ascii_uppercase();
    let words = [
        "DERIVINGCONVERSION",
        "DERIVEDGEOGRAPHICCRS",
        "BASEGEO",
        "OB_TRAN",
    ];
    words.iter().any(|word| crs.contains(word))
}

/// The CRS that another one was turned from, if its poles are not those of the Earth.
#[cfg(feature = "gdal")]
fn unturned(wkt: &str) -> Option<String> {
    let (_, base) = wkt.split_once("GEOGCRS[")?.1.split_once("BASEGEOGCRS[")?;
    let (mut depth, mut in_name) = (1, false);
    let end = base.find(|c| {
        match c {
            '"' => in_name = !in_name,
            '[' if !in_name => depth += 1,
            ']' if !in_name => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    let axes = "CS[ellipsoidal,2],AXIS[\"longitude\",east],AXIS[\"latitude\",north],\
                ANGLEUNIT[\"degree\",0.0174532925199433]";
    Some(format!("GEOGCRS[{},{axes}]", &base[..end]))
}

#[cfg(feature = "gdal")]
fn built_in(from: &str, to: &str) -> Result<Option<Way>> {
    Ok(gdal_way::Transform::new(from, to)?.map(Way::Gdal))
}

#[cfg(not(feature = "gdal"))]
fn built_in(from: &str, to: &str) -> Result<Option<Way>> {
    use crate::proj_native::parse_crs;
    let (Some(source), Some(target)) = (parse_crs(from), parse_crs(to)) else {
        bail!(
            "cannot move points from {} to {}: without GDAL and pyproj, only WGS 84, its UTM zones \
             and Web Mercator are known",
            title(from),
            title(to)
        );
    };
    Ok((source != target).then_some(Way::Native([source, target])))
}

#[cfg(feature = "gdal")]
mod gdal_way {
    //! Transformations of GDAL.
    //!
    //! One thread makes all of them, and does not end before the program does. PROJ keeps a context
    //! for each thread, with the number of its last error, and GDAL tells a transformation which
    //! thread uses it. But a projection that consists of others, such as `igh` or `ob_tran`, does
    //! not pass that on. Its parts write into the context of the thread that made them, even when
    //! they are deleted. If that thread has ended, the memory belongs to something else by then.
    //! This is so in PROJ 9.4 and 9.9.
    use super::Result;
    use crate::{gdal_errors::Quiet, per_process::PerProcess};
    use anyhow::{Context, anyhow, bail};
    use gdal::spatial_ref::{AxisMappingStrategy, SpatialRef};
    use std::{
        ffi::{CStr, c_int},
        panic::{AssertUnwindSafe, catch_unwind},
        ptr::null_mut,
        sync::{
            Arc, Mutex, PoisonError, RwLock, RwLockReadGuard,
            mpsc::{Receiver, Sender, channel},
        },
    };

    /// How many transformations wait for their next use.
    const KEPT: usize = 64;

    pub fn parse(crs: &str) -> Result<SpatialRef> {
        Ok(SpatialRef::from_definition(crs)?)
    }

    /// Both CRSs as they were named.
    type Names = Arc<[String; 2]>;

    #[derive(Clone, Copy)]
    struct Handle(gdal_sys::OGRCoordinateTransformationH);

    // One thread at a time uses it.
    unsafe impl Send for Handle {}

    /// The thread that makes the transformations.
    #[derive(Default)]
    struct Maker {
        /// Where it takes its orders, once it has started.
        orders: Mutex<Option<Sender<Order>>>,
        /// Others may write into the context of the thread, but not while it needs that itself.
        context: RwLock<()>,
        /// Those that nobody uses at the moment.
        idle: Mutex<Vec<(Names, Handle)>>,
    }

    struct Order {
        names: Names,
        answer: Sender<Result<Option<Handle>>>,
    }

    static MAKER: PerProcess<Maker> = PerProcess::new();

    impl Maker {
        /// Whether the thread belongs to this process, and not to the one it was forked from.
        fn is_here(&self) -> bool {
            std::ptr::eq(self, MAKER.get())
        }

        /// Lets the thread wait until this one no longer uses its context.
        fn share(&self) -> Option<RwLockReadGuard<'_, ()>> {
            let lock = || self.context.read().unwrap_or_else(PoisonError::into_inner);
            self.is_here().then(lock)
        }

        fn make(&'static self, names: &Names) -> Result<Option<Handle>> {
            let mut orders = self.orders.lock().unwrap_or_else(PoisonError::into_inner);
            let sender = match orders.take() {
                Some(sender) => sender,
                None => {
                    let (sender, orders) = channel();
                    let thread = std::thread::Builder::new().name("skarve-crs".into());
                    thread
                        .spawn(move || self.work(orders))
                        .context("cannot start a thread for CRSs")?;
                    sender
                }
            };
            let (answer, made) = channel();
            let names = names.clone();
            let sent = orders.insert(sender).send(Order { names, answer });
            drop(orders);
            let ended = "the thread for CRSs has ended";
            sent.ok().context(ended)?;
            made.recv().context(ended)?
        }

        fn work(&self, orders: Receiver<Order>) {
            // What is wrong with a CRS is part of the answer. GDAL would print it, too.
            let _quiet = Quiet::new();
            // Making one can take 100 ms, and a copy takes 1 ms at most.
            let mut made: Vec<(Names, Option<Handle>)> = Vec::new();
            for order in orders {
                let _alone = self.context.write().unwrap_or_else(PoisonError::into_inner);
                let known = made.iter().position(|(names, _)| *names == order.names);
                let original = match known {
                    Some(at) => Ok(made.remove(at).1),
                    // The thread must not end, whatever happens.
                    None => catch_unwind(AssertUnwindSafe(|| make(&order.names)))
                        .unwrap_or_else(|_| Err(anyhow!("an unexpected failure"))),
                };
                let answer = original.and_then(|original| {
                    if made.len() >= KEPT
                        && let (_, Some(oldest)) = made.remove(0)
                    {
                        unsafe { gdal_sys::OCTDestroyCoordinateTransformation(oldest.0) };
                    }
                    made.push((order.names, original));
                    let copy = original.map(|original| unsafe { gdal_sys::OCTClone(original.0) });
                    match copy {
                        Some(copy) if copy.is_null() => bail!("{}", last_error()),
                        copy => Ok(copy.map(Handle)),
                    }
                });
                // Nobody waits anymore if the thread that asked has ended.
                let _ = order.answer.send(answer);
            }
        }
    }

    fn last_error() -> String {
        let text = unsafe { CStr::from_ptr(gdal_sys::CPLGetLastErrorMsg()) };
        text.to_string_lossy().into_owned()
    }

    fn make(names: &[String; 2]) -> Result<Option<Handle>> {
        let [from, to] = names;
        let mut source =
            parse(from).with_context(|| format!("invalid query CRS for reprojection: {from}"))?;
        let mut target = parse(to)
            .with_context(|| format!("invalid source raster CRS for reprojection: {to}"))?;
        // Without a mapping of the axes, the order of longitude and latitude makes no difference.
        if source == target {
            return Ok(None);
        }
        source.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
        target.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
        let made = unsafe {
            gdal_sys::OCTNewCoordinateTransformation(source.to_c_hsrs(), target.to_c_hsrs())
        };
        if made.is_null() {
            return Err(anyhow!("{}", last_error()))
                .with_context(|| format!("cannot build coordinate transform from {from} to {to}"));
        }
        Ok(Some(Handle(made)))
    }

    pub struct Transform {
        names: Names,
        handle: Handle,
        maker: &'static Maker,
    }

    impl Transform {
        /// `None` if both are the same CRS.
        pub fn new(from: &str, to: &str) -> Result<Option<Self>> {
            let maker = MAKER.get();
            let mut idle = maker.idle.lock().unwrap_or_else(PoisonError::into_inner);
            let is_same = |names: &[String; 2]| names[0] == from && names[1] == to;
            let known = idle.iter().rposition(|(names, _)| is_same(names));
            let known = known.map(|at| idle.remove(at));
            drop(idle);
            let (names, handle) = match known {
                Some(known) => known,
                None => {
                    let names = Arc::new([from.to_owned(), to.to_owned()]);
                    match maker.make(&names)? {
                        Some(handle) => (names, handle),
                        None => return Ok(None),
                    }
                }
            };
            Ok(Some(Self {
                names,
                handle,
                maker,
            }))
        }

        /// Points without a place in the other CRS become infinite.
        pub fn apply(&self, x: &mut [f64], y: &mut [f64]) {
            let count = c_int::try_from(x.len()).expect("one chunk");
            let _shared = self.maker.share();
            // GDAL would print a line for each point that it cannot move.
            let _quiet = Quiet::new();
            unsafe {
                gdal_sys::OCTTransform(
                    self.handle.0,
                    count,
                    x.as_mut_ptr(),
                    y.as_mut_ptr(),
                    null_mut(),
                )
            };
        }
    }

    impl Drop for Transform {
        fn drop(&mut self) {
            if !self.maker.is_here() {
                return;
            }
            let mut idle = (self.maker.idle.lock()).unwrap_or_else(PoisonError::into_inner);
            let oldest = (idle.len() >= KEPT).then(|| idle.remove(0));
            idle.push((self.names.clone(), self.handle));
            drop(idle);
            if let Some((_, oldest)) = oldest {
                let _shared = self.maker.share();
                unsafe { gdal_sys::OCTDestroyCoordinateTransformation(oldest.0) }
            }
        }
    }
}

/// Points that the calling program is asked to move from one CRS to another.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SkarvePoints {
    /// Both CRSs as the program or the raster names them, as text that ends with a 0. Without the
    /// second one, the question is which CRS with longitudes and latitudes in degrees the first one
    /// is based on.
    pub from_crs: *const c_char,
    pub to_crs: *const c_char,
    /// How many points. With 0, the only question is whether the program can do it.
    pub count: usize,
    /// The coordinates, x or longitude first. They are changed in place. A point without a place
    /// in the other CRS becomes NaN or infinite.
    pub x: *mut f64,
    pub y: *mut f64,
    /// Memory for text that ends with a 0: the reason if the program cannot do it, or the CRS that
    /// was asked for.
    pub text: *mut c_char,
    pub text_bytes: usize,
}

/// Moves points. Returns [`MOVED`], [`SAME`] or [`NAMED`]. Anything else means that it failed.
pub type MovePoints =
    unsafe extern "C" fn(context: *mut c_void, points: *const SkarvePoints) -> i32;
/// All points are moved.
pub const MOVED: i32 = 1;
/// Both names mean the same CRS.
pub const SAME: i32 = 2;
/// The text is the CRS that was asked for.
pub const NAMED: i32 = 3;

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
/// nothing but the coordinates and the text of its points.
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
        let (answer, _) = self.call(&names[0], Some(&names[1]), &mut [], &mut [])?;
        Ok((answer != SAME).then_some(Way::Caller(self, names)))
    }

    fn apply(self, [from, to]: &[CString; 2], x: &mut [f64], y: &mut [f64]) -> Result<()> {
        self.call(from, Some(to), x, y).map(|_| ())
    }

    /// The CRS that another one is based on.
    #[cfg(any(test, not(feature = "gdal")))]
    fn base(self, crs: &str) -> Result<String> {
        let (_, text) = self.call(&CString::new(crs)?, None, &mut [], &mut [])?;
        Ok(text)
    }

    /// Returns the answer and its text.
    fn call(
        self,
        from: &CStr,
        to: Option<&CStr>,
        x: &mut [f64],
        y: &mut [f64],
    ) -> Result<(i32, String)> {
        let mut text = vec![0_u8; TEXT_BYTES];
        let points = SkarvePoints {
            from_crs: from.as_ptr(),
            to_crs: to.map_or(std::ptr::null(), CStr::as_ptr),
            count: x.len(),
            x: x.as_mut_ptr(),
            y: y.as_mut_ptr(),
            text: text.as_mut_ptr().cast(),
            text_bytes: TEXT_BYTES,
        };
        let answer = unsafe { (self.move_points)(self.context, &points) };
        let text = CStr::from_bytes_until_nul(&text).unwrap_or_default();
        let text = text.to_string_lossy().into_owned();
        let expected = if to.is_some() {
            &[MOVED, SAME][..]
        } else {
            &[NAMED]
        };
        if !expected.contains(&answer) {
            ensure!(!text.is_empty(), "the program cannot do that either");
            bail!("{text}");
        }
        Ok((answer, text))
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
            let crs = (!crs.is_null()).then(|| unsafe { CStr::from_ptr(crs) });
            crs.map_or("", |crs| crs.to_str().unwrap())
        });
        let answer = |text: String| {
            let text = CString::new(text).unwrap();
            let text = text.as_bytes_with_nul();
            assert!(text.len() <= points.text_bytes);
            unsafe { points.text.copy_from(text.as_ptr().cast(), text.len()) };
        };
        let sign = match (from, to) {
            ("TEST:1", "TEST:2") => 1.,
            ("TEST:2", "TEST:1") => -1.,
            ("TEST:1", "TEST:ONE") => return SAME,
            ("TEST:1", "") => {
                answer("EPSG:4258".into());
                return NAMED;
            }
            _ => {
                // Other tests may ask as well, with longer names.
                answer(format!("no way from {from:.40}"));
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
    fn a_crs_has_a_short_name() {
        let wkt = r#"PROJCRS["OSGB36 / British National Grid",BASEGEOGCRS["OSGB36"]]"#;
        let json = r#"{"type": "ProjectedCRS", "name": "ETRS89 / LAEA", "base_crs": {}}"#;
        for (crs, name) in [
            ("EPSG:4326", "EPSG:4326"),
            ("urn:ogc:def:crs:EPSG::32631", "EPSG:32631"),
            ("urn:ogc:def:crs:OGC:1.3:CRS84", "OGC:CRS84"),
            ("+proj=utm +zone=31", "+proj=utm +zone=31"),
            (wkt, "OSGB36 / British National Grid"),
            (json, "ETRS89 / LAEA"),
            ("[", "["),
        ] {
            assert_eq!(title(crs), name);
        }
    }

    #[test]
    fn names_with_the_same_code_mean_the_same_crs() {
        for other in [
            "epsg:3035",
            "urn:ogc:def:crs:EPSG::3035",
            "urn:ogc:def:crs:EPSG:9.9:3035",
            "http://www.opengis.net/def/crs/EPSG/0/3035",
        ] {
            assert!(is_same("EPSG:3035", other).unwrap(), "{other}");
        }
        assert!(is_same("EPSG:4326", "urn:ogc:def:crs:OGC:1.3:CRS84").unwrap());
        assert!(!is_same("EPSG:4326", "urn:ogc:def:crs:EPSG::32631").unwrap());
    }

    /// PROJ has a context for each thread, and forgets that the parts of some projections use it.
    #[cfg(feature = "gdal")]
    #[test]
    fn nothing_writes_into_the_memory_of_a_thread_that_has_ended() {
        let move_point = |from: &str, to: &str| {
            let mut points = [Coord { x: 1000., y: 2000. }];
            let mut projection = Projection::new(from, to).unwrap().unwrap();
            projection.apply(&mut points).unwrap();
            points[0]
        };
        let homolosine = "+proj=igh +lon_0=0 +datum=WGS84 +units=m +no_defs";
        for _ in 0..3 {
            let first = move || move_point(homolosine, "OGC:CRS84");
            let place = std::thread::spawn(first).join().unwrap();
            assert!((place.x - 0.009).abs() < 1e-4 && (place.y - 0.018).abs() < 1e-4);
            // With the memory allocator of Linux, this one usually gets the memory of the first one.
            let second = move || {
                let sizes = (0..40_000).map(|i| 16 + 8 * (i % 160));
                let blocks: Vec<_> = sizes.map(|size| vec![u8::MAX; size]).collect();
                // So many others that nobody keeps the first transformation.
                for zone in (32601..=32660).chain(32701..=32760) {
                    let zone = format!("EPSG:{zone}");
                    move_point(&zone, "OGC:CRS84");
                    move_point("OGC:CRS84", &zone);
                }
                blocks.iter().flatten().all(|byte| *byte == u8::MAX)
            };
            assert!(std::thread::spawn(second).join().unwrap());
        }
    }

    #[cfg(not(feature = "gdal"))]
    #[test]
    fn longitudes_and_latitudes_are_their_own_base() {
        let moon = "GEOGCS[\"Moon\",DATUM[\"Moon\",SPHEROID[\"Moon\",1737400,0]],\
                    PRIMEM[\"Greenwich\",0],UNIT[\"degree\",0.0174532925199433]]";
        for crs in [moon, "EPSG:4258", "+proj=longlat +ellps=bessel"] {
            assert_eq!(geographic(crs).unwrap(), crs);
        }
        // Nobody can tell what the last one was turned from.
        let turned = "+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +lon_0=18 +ellps=bessel";
        for crs in ["EPSG:4326", "EPSG:32631", turned] {
            assert_eq!(geographic(crs).unwrap(), "EPSG:4326");
        }
    }

    #[cfg(feature = "gdal")]
    #[test]
    fn a_crs_is_based_on_longitudes_and_latitudes() {
        for (crs, base) in [
            ("EPSG:4326", "WGS 84"),
            ("EPSG:32631", "WGS 84"),
            ("EPSG:27700", "OSGB36"),
            ("EPSG:5070", "NAD83"),
        ] {
            let found = geographic(crs).unwrap();
            assert!(title(&found).starts_with(base), "{crs}: {found}");
        }
        // A turned CRS has poles of its own, but its base has those of the Earth.
        let turned = "+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +o_lon_p=0 +lon_0=18 \
                      +ellps=bessel";
        let base = geographic(turned).unwrap();
        assert!(
            base.contains("6377397.155") && !base.contains("39.25"),
            "{base}"
        );
        let mut points = [Coord { x: 0., y: 0. }];
        let way = Projection::new(turned, &base).unwrap();
        way.unwrap().apply(&mut points).unwrap();
        let [Coord { x, y }] = points;
        assert!(
            (x - 18.).abs() < 1e-9 && (y - 50.75).abs() < 1e-9,
            "{x} {y}"
        );
        // Some maps of France are based on grads.
        assert_eq!(geographic("EPSG:27572").unwrap(), "EPSG:4326");
        let site = r#"LOCAL_CS["site",UNIT["metre",1]]"#;
        let error = geographic(site).unwrap_err().to_string();
        assert!(error.contains("not tied to the Earth"), "{error}");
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
        assert_eq!(caller().unwrap().base("TEST:1").unwrap(), "EPSG:4258");
        let fault = caller().unwrap().base("TEST:3").unwrap_err().to_string();
        assert_eq!(fault, "no way from TEST:3");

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
