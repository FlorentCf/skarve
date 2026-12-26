//! Points in one coordinate reference system (CRS), and the same places in another.
//!
//! The engine does the calculations itself. Others are asked for two reasons: they may know a CRS
//! that the engine does not understand, and they may have grids, which tell more about the
//! differences between datums. That is GDAL in builds with it, and then the calling program: the
//! Python package asks pyproj. The coordinates always have x first, or longitude.
use crate::crs::{Crs, Transformation};
use anyhow::{Context, Result, anyhow, bail, ensure};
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
    Own(Box<Transformation>),
    #[cfg(feature = "gdal")]
    Gdal(gdal_way::Transform),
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
        let way = match own_way(from, to) {
            Ok(Some(way)) => {
                let better = way
                    .may_be_better
                    .then(|| other_way(from, to, true).ok())
                    .flatten();
                Some(better.flatten().unwrap_or_else(|| Way::Own(Box::new(way))))
            }
            Ok(None) => None,
            Err(fault) => match other_way(from, to, false) {
                Ok(way) => way,
                Err(reason) => bail!(
                    "cannot move points from {} to {}: {fault:#}; {reason:#}",
                    title(from),
                    title(to)
                ),
            },
        };
        Ok(way.map(|way| Self {
            way,
            x: Vec::new(),
            y: Vec::new(),
        }))
    }

    /// Move points. Those that have no place in the other CRS become NaN.
    pub fn apply(&mut self, points: &mut [Coord<f64>]) -> Result<()> {
        if let Way::Own(way) = &self.way {
            for point in points {
                *point = way.apply(*point).unwrap_or((f64::NAN, f64::NAN).into());
            }
            return Ok(());
        }
        for points in points.chunks_mut(CHUNK) {
            self.x.clear();
            self.y.clear();
            self.x.extend(points.iter().map(|p| p.x));
            self.y.extend(points.iter().map(|p| p.y));
            let (x, y) = (&mut self.x[..], &mut self.y[..]);
            match &self.way {
                Way::Own(_) => unreachable!("it moves one point after the other"),
                #[cfg(feature = "gdal")]
                Way::Gdal(transform) => transform.apply(x, y),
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

/// The way from one CRS to another that the engine knows. `None` if both are the same.
fn own_way(from: &str, to: &str) -> Result<Option<Transformation>> {
    let read =
        |crs| Crs::read(crs).with_context(|| format!("the CRS {} is not understood", title(crs)));
    let (from, to) = (read(from)?, read(to)?);
    let is_same = from.is_same(&to);
    (!is_same)
        .then(|| Transformation::new(&from, &to))
        .transpose()
}

/// The way that GDAL or the calling program knows. With `only_grids`, the engine only wants to know
/// about one that is more exact than its own.
fn other_way(from: &str, to: &str, only_grids: bool) -> Result<Option<Way>> {
    #[cfg(feature = "gdal")]
    let fault = if only_grids && !gdal_way::has_grids() {
        anyhow!("PROJ has no grids")
    } else {
        match gdal_way::Transform::new(from, to) {
            Ok(way) => return Ok(way.map(Way::Gdal)),
            Err(fault) => fault,
        }
    };
    #[cfg(not(feature = "gdal"))]
    let fault = anyhow!("a build of Skarve with GDAL may know more");
    let Some(caller) = caller() else {
        return Err(fault);
    };
    caller.way(from, to, only_grids)
}

/// Whether both names mean the same CRS.
pub(crate) fn is_same(one: &str, other: &str) -> Result<bool> {
    if one == other {
        return Ok(true);
    }
    if let (Ok(one), Ok(other)) = (Crs::read(one), Crs::read(other)) {
        return Ok(one.is_same(&other));
    }
    let Some(Projection { way, .. }) = Projection::new(one, other)? else {
        return Ok(true);
    };
    // The calling program may know this better than GDAL.
    let is_asked = matches!(way, Way::Caller(..));
    let caller = caller().filter(|_| !is_asked);
    Ok(caller.is_some_and(|caller| matches!(caller.way(one, other, false), Ok(None))))
}

/// What a CRS is called: its code, or the name that its description starts with.
pub(crate) fn title(crs: &str) -> Cow<'_, str> {
    // Such as `urn:ogc:def:crs:EPSG::4326`, with a version between the last two colons.
    let words: Vec<&str> = crs.splitn(8, ':').collect();
    if let ["urn", "ogc", "def", "crs", authority, _, code] = words[..] {
        return format!("{authority}:{code}").into();
    }
    // A short name stays as it is.
    if !crs.contains(':') || crs.len() > 40 {
        if let Some(code) = crate::crs::code(crs) {
            return code.into();
        }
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
    let fault = match Crs::read(crs) {
        Ok(known) if known.is_base() => return Ok(crs.to_owned()),
        Ok(known) => return Ok(known.base()),
        Err(fault) => fault,
    };
    let base = others_base(crs).and_then(|base| Ok(Crs::read(&base)?.base()));
    base.with_context(|| format!("the CRS {} is not understood: {fault:#}", title(crs)))
}

/// The same from GDAL or the calling program. It may be in other units.
fn others_base(crs: &str) -> Result<String> {
    #[cfg(feature = "gdal")]
    let fault = match gdal_way::parse(crs).and_then(|crs| Ok(crs.geog_cs()?.to_wkt()?)) {
        Ok(base) => return Ok(base),
        Err(fault) => fault,
    };
    #[cfg(not(feature = "gdal"))]
    let fault = anyhow!("a build of Skarve with GDAL may know more");
    let Some(caller) = caller() else {
        return Err(fault);
    };
    caller.base(crs)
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
            Arc, Mutex, OnceLock, PoisonError, RwLock, RwLockReadGuard,
            mpsc::{Receiver, Sender, channel},
        },
    };

    /// How many transformations wait for their next use.
    const KEPT: usize = 64;

    pub fn parse(crs: &str) -> Result<SpatialRef> {
        Ok(SpatialRef::from_definition(crs)?)
    }

    /// Whether PROJ has any grids, or may load them.
    pub fn has_grids() -> bool {
        let find = || unsafe {
            let folders = gdal_sys::OSRGetPROJSearchPaths();
            let mut found = gdal_sys::OSRGetPROJEnableNetwork() != 0;
            for at in 0.. {
                // The list ends with a null.
                if folders.is_null() || (*folders.add(at)).is_null() {
                    break;
                }
                let folder = CStr::from_ptr(*folders.add(at)).to_string_lossy();
                let files = std::fs::read_dir(&*folder).into_iter().flatten().flatten();
                found |= files.map(|file| file.path()).any(|path| {
                    let suffix = path.extension().unwrap_or_default();
                    ["tif", "gsb"]
                        .iter()
                        .any(|known| suffix.eq_ignore_ascii_case(known))
                });
            }
            gdal_sys::CSLDestroy(folders);
            found
        };
        *MAKER.get().has_grids.get_or_init(find)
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
        /// See [`has_grids`].
        has_grids: OnceLock<bool>,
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
    /// Not 0 if the engine knows a way itself, but none with grids. The program should only move
    /// the points if it has grids for them, and fail otherwise. Then the engine does it.
    pub only_grids: i32,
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
    fn way(self, from: &str, to: &str, only_grids: bool) -> Result<Option<Way>> {
        let names = [CString::new(from)?, CString::new(to)?];
        let (answer, _) = self.call(&names[0], Some(&names[1]), only_grids, &mut [], &mut [])?;
        Ok((answer != SAME).then_some(Way::Caller(self, names)))
    }

    fn apply(self, [from, to]: &[CString; 2], x: &mut [f64], y: &mut [f64]) -> Result<()> {
        self.call(from, Some(to), false, x, y).map(|_| ())
    }

    /// The CRS that another one is based on.
    fn base(self, crs: &str) -> Result<String> {
        let (_, text) = self.call(&CString::new(crs)?, None, false, &mut [], &mut [])?;
        Ok(text)
    }

    /// Returns the answer and its text.
    fn call(
        self,
        from: &CStr,
        to: Option<&CStr>,
        only_grids: bool,
        x: &mut [f64],
        y: &mut [f64],
    ) -> Result<(i32, String)> {
        let mut text = vec![0_u8; TEXT_BYTES];
        let points = SkarvePoints {
            from_crs: from.as_ptr(),
            to_crs: to.map_or(std::ptr::null(), CStr::as_ptr),
            only_grids: only_grids.into(),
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
            // It has a grid for Bern.
            ("EPSG:4801", "EPSG:4150") => 0.,
            _ if points.only_grids != 0 => return 0,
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
            ("OGC:CRS84", "OGC:CRS84"),
            ("+proj=utm +zone=31", "+proj=utm +zone=31"),
            ("+proj=utm +zone=31 +datum=WGS84", "EPSG:32631"),
            ("2154", "EPSG:2154"),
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
            let (mut x, mut y) = ([1000.], [2000.]);
            let transform = gdal_way::Transform::new(from, to).unwrap().unwrap();
            transform.apply(&mut x, &mut y);
            (x[0], y[0])
        };
        let homolosine = "+proj=igh +lon_0=0 +datum=WGS84 +units=m +no_defs";
        for _ in 0..3 {
            let first = move || move_point(homolosine, "OGC:CRS84");
            let (x, y) = std::thread::spawn(first).join().unwrap();
            assert!((x - 0.009).abs() < 1e-4 && (y - 0.018).abs() < 1e-4);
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

    #[test]
    fn a_crs_is_based_on_longitudes_and_latitudes() {
        let moon = "GEOGCS[\"Moon\",DATUM[\"Moon\",SPHEROID[\"Moon\",1737400,0]],\
                    PRIMEM[\"Greenwich\",0],UNIT[\"degree\",0.0174532925199433]]";
        for (crs, base) in [
            (moon, moon),
            ("EPSG:4258", "EPSG:4258"),
            ("+proj=longlat +ellps=bessel", "+proj=longlat +ellps=bessel"),
            ("EPSG:4326", "EPSG:4326"),
            ("EPSG:32631", "EPSG:4326"),
            ("EPSG:27700", "EPSG:4277"),
            ("EPSG:5070", "EPSG:4269"),
        ] {
            assert_eq!(geographic(crs).unwrap(), base, "{crs}");
        }
        // A turned CRS has poles of its own, but its base has those of the Earth.
        let turned = "+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +o_lon_p=0 +lon_0=18 \
                      +ellps=bessel";
        let base = geographic(turned).unwrap();
        let is_bessel = base.contains("6377397.155,299.1528128");
        assert!(is_bessel && !base.contains("39.25"), "{base}");
        let mut points = [Coord { x: 0., y: 0. }];
        let way = Projection::new(turned, &base).unwrap();
        way.unwrap().apply(&mut points).unwrap();
        let [Coord { x, y }] = points;
        assert!(
            (x - 18.).abs() < 1e-9 && (y - 50.75).abs() < 1e-9,
            "{x} {y}"
        );
        // Some maps of France are based on grads, and their longitudes start in Paris.
        let base = geographic("EPSG:27572").unwrap();
        assert!(base.contains(",2.33722917],UNIT[\"degree\","), "{base}");
        assert_eq!(geographic(&base).unwrap(), base);

        let site = r#"LOCAL_CS["site",UNIT["metre",1]]"#;
        for crs in [site, "EPSG:999999", "somewhere"] {
            let error = format!("{:#}", geographic(crs).unwrap_err());
            let is_named = error.starts_with(&format!("the CRS {} is not underst", title(crs)));
            assert!(is_named, "{error}");
        }
        let error = format!("{:#}", geographic(site).unwrap_err());
        assert!(error.contains("not tied to the Earth"), "{error}");
    }

    #[test]
    fn a_way_is_the_same_in_all_builds_if_the_datum_is() {
        let find = |from: &str, to: &str, (x, y): (f64, f64)| {
            let mut points = [Coord { x, y }];
            let way = Projection::new(from, to).unwrap().unwrap();
            assert!(matches!(way.way, Way::Own(_)), "{from} {to}");
            let mut way = way;
            way.apply(&mut points).unwrap();
            (points[0].x, points[0].y)
        };
        // The Eiffel tower, as PROJ sees it.
        let tower = (2.2945, 48.8584);
        let is_near = |one: (f64, f64), other: (f64, f64), most: f64| {
            (one.0 - other.0).abs() < most && (one.1 - other.1).abs() < most
        };
        let map = find("EPSG:4171", "EPSG:2154", tower);
        assert!(
            is_near(map, (648_237.301_546, 6_862_271.681_545), 1e-5),
            "{map:?}"
        );
        assert!(is_near(find("EPSG:2154", "EPSG:4171", map), tower, 1e-11));
        // Nobody knows a difference between this datum and WGS 84.
        assert_eq!(find("EPSG:4326", "EPSG:2154", tower), map);
        // This datum is another one, and the way without grids is right to about two metres.
        let own = own_way("EPSG:4326", "EPSG:27572").unwrap().unwrap();
        let old = own.apply(tower.into()).unwrap();
        assert!(
            is_near(old.x_y(), (596_916.0226, 2_428_896.9261), 1e-3),
            "{old:?}"
        );
        // Places that are not on the map.
        let nowhere = find("EPSG:4326", "EPSG:2154", (2., -90.));
        assert!(nowhere.0.is_nan() && nowhere.1.is_nan());
    }

    #[test]
    fn the_calling_program_can_move_points() {
        let find = |from, to| Projection::new(from, to).map(|way| way.is_some());
        assert!(find("EPSG:4326", "EPSG:32631").unwrap());
        assert!(find("TEST:1", "TEST:2").is_err());
        unsafe { set_caller(Some(move_points), std::ptr::null_mut()) };
        assert!(find("TEST:1", "TEST:2").unwrap());
        assert!(!find("TEST:1", "TEST:ONE").unwrap());
        let fault = find("TEST:3", "TEST:2").unwrap_err().to_string();
        let expected = "cannot move points from TEST:3 to TEST:2: the CRS TEST:3 is not understood: \
                        nobody knows a CRS with this name; no way from TEST:3";
        assert_eq!(fault, expected);
        assert_eq!(caller().unwrap().base("TEST:1").unwrap(), "EPSG:4258");
        assert_eq!(geographic("TEST:1").unwrap(), "EPSG:4258");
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
        // It is asked for its grids, but only used if it has some.
        let way = |from, to| Projection::new(from, to).unwrap().unwrap().way;
        if cfg!(not(feature = "gdal")) {
            assert!(matches!(way("EPSG:4801", "EPSG:4150"), Way::Caller(..)));
            assert!(matches!(way("EPSG:4149", "EPSG:4150"), Way::Own(_)));
        }
        unsafe { set_caller(None, std::ptr::null_mut()) };
        assert!(find("TEST:1", "TEST:2").is_err());
    }
}
