//! What GDAL says when something goes wrong.
use anyhow::{Result, bail};
use gdal_sys::CPLErr;
use std::ffi::{CStr, c_char};

/// While it exists, GDAL does not print what goes wrong in this thread. It is in the errors.
pub(crate) struct Quiet;

impl Quiet {
    pub fn new() -> Self {
        unsafe {
            gdal_sys::CPLPushErrorHandler(Some(gdal_sys::CPLQuietErrorHandler));
            gdal_sys::CPLErrorReset();
        }
        Self
    }

    /// Fails if something went wrong that no function has returned as an error.
    pub fn check(&self) -> Result<()> {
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

/// A text that belongs to GDAL.
pub(crate) fn text(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}
