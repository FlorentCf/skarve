//! What belongs to one process, such as its threads.
//!
//! A forked process gets a copy of the memory of the first one, but none of its threads. Whoever
//! waits for one of them waits forever, and so does whoever needs a lock that one of them held at
//! that moment. So a forked process makes everything of this kind for itself. On Linux, Python's
//! `multiprocessing` forks, by default up to Python 3.13.
use anyhow::Result;
use std::{
    mem::ManuallyDrop,
    ops::Deref,
    process,
    ptr::null_mut,
    sync::atomic::{AtomicPtr, Ordering},
};

/// How many forks this process is away from the first one that called this.
#[cfg(feature = "gdal")]
pub(crate) fn generation() -> u32 {
    use std::sync::atomic::AtomicU64;
    /// The number of the last process that called this, and its generation in the lower half.
    static LAST: AtomicU64 = AtomicU64::new(0);
    let (yes, no) = (Ordering::AcqRel, Ordering::Acquire);
    let known = LAST.load(no);
    if (known >> 32) as u32 == process::id() {
        return known as u32;
    }
    let generation = if known == 0 { 0 } else { known as u32 + 1 };
    let new = u64::from(process::id()) << 32 | u64::from(generation);
    // Another thread of this process may have been faster, with the same result.
    let _ = LAST.compare_exchange(known, new, yes, no);
    generation
}

/// Keep this shared library mapped until process exit on Windows once process-wide worker threads
/// or FFI handles are active, so FFI loaders such as Koffi (`FreeLibrary` in N-API env cleanup)
/// never unmap `.text` out from under parked `PerProcess` worker threads (`STATUS_ACCESS_VIOLATION`).
#[cfg(windows)]
pub(crate) fn pin_library() {
    use std::sync::Once;
    static PIN: Once = Once::new();
    PIN.call_once(|| {
        const GET_MODULE_HANDLE_EX_FLAG_PIN: u32 = 0x0000_0001;
        const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;
        unsafe extern "system" {
            fn GetModuleHandleExW(
                dw_flags: u32,
                lp_module_name: *const u16,
                ph_module: *mut *mut core::ffi::c_void,
            ) -> i32;
        }
        let mut module: *mut core::ffi::c_void = null_mut();
        let addr = std::ptr::from_ref(&PIN).cast::<u16>();
        let _ = unsafe {
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
                addr,
                &mut module,
            )
        };
    });
}

#[cfg(not(windows))]
#[inline]
pub(crate) fn pin_library() {}

/// A value that every process makes when it first needs it, and then keeps.
pub(crate) struct PerProcess<T: 'static> {
    /// With the number of the process that made it. It is never freed.
    made: AtomicPtr<(u32, T)>,
}

impl<T: Default + Send + Sync> PerProcess<T> {
    pub const fn new() -> Self {
        Self {
            made: AtomicPtr::new(null_mut()),
        }
    }

    pub fn get(&self) -> &'static T {
        let process = process::id();
        let known = self.made.load(Ordering::Acquire);
        if let Some((owner, value)) = unsafe { known.as_ref() }
            && *owner == process
        {
            return value;
        }
        pin_library();
        let new = Box::into_raw(Box::new((process, T::default())));
        let (yes, no) = (Ordering::AcqRel, Ordering::Acquire);
        let made = match self.made.compare_exchange(known, new, yes, no) {
            Ok(_) => new,
            // Another thread was faster.
            Err(made) => {
                drop(unsafe { Box::from_raw(new) });
                made
            }
        };
        &unsafe { &*made }.1
    }
}

/// A value that works only in the process that made it. A forked process needs another one, and
/// leaves this one alone: even to free it could mean to wait for a thread.
pub(crate) struct Own<T> {
    process: u32,
    value: ManuallyDrop<T>,
}

impl<T> Own<T> {
    pub fn new(value: T) -> Self {
        Self {
            process: process::id(),
            value: ManuallyDrop::new(value),
        }
    }

    fn is_ours(&self) -> bool {
        self.process == process::id()
    }

    /// Make the value again if this process is not the one that made it.
    pub fn renew(&mut self, make: impl FnOnce() -> Result<T>) -> Result<&T> {
        if !self.is_ours() {
            *self = Self::new(make()?);
        }
        Ok(&self.value)
    }
}

impl<T> Deref for Own<T> {
    type Target = T;

    fn deref(&self) -> &T {
        debug_assert!(self.is_ours(), "the value of another process");
        &self.value
    }
}

impl<T> Drop for Own<T> {
    fn drop(&mut self) {
        if self.is_ours() {
            unsafe { ManuallyDrop::drop(&mut self.value) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    };

    #[test]
    fn all_threads_share_one_value() {
        static SEEN: PerProcess<Mutex<Vec<usize>>> = PerProcess::new();
        std::thread::scope(|scope| {
            for i in 0..8 {
                scope.spawn(move || SEEN.get().lock().unwrap().push(i));
            }
        });
        let mut seen = SEEN.get().lock().unwrap().clone();
        seen.sort();
        assert_eq!(seen, (0..8).collect::<Vec<_>>());
    }

    #[test]
    fn the_value_of_another_process_is_replaced_and_not_freed() {
        static FREED: AtomicUsize = AtomicUsize::new(0);
        struct Counted(&'static str);
        impl Drop for Counted {
            fn drop(&mut self) {
                FREED.fetch_add(1, Relaxed);
            }
        }
        let mut value = Own::new(Counted("first"));
        assert_eq!(value.renew(|| unreachable!()).unwrap().0, "first");
        value.process ^= 1;
        assert!(value.renew(|| anyhow::bail!("not now")).is_err());
        assert_eq!(value.renew(|| Ok(Counted("second"))).unwrap().0, "second");
        assert_eq!((value.0, FREED.load(Relaxed)), ("second", 0));
        drop(value);
        assert_eq!(FREED.load(Relaxed), 1);
    }
}
