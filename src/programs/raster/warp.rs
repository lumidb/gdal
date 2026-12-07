use std::{
    borrow::Borrow,
    ffi::{c_char, c_int, CString},
    path::Path,
    ptr::{null, null_mut},
};

use gdal_sys::GDALWarpAppOptions;

use crate::{
    errors::*,
    utils::{_last_null_pointer_err, _path_to_c_string},
    Dataset,
};

/// Wraps a [GDALWarpAppOptions] object.
///
/// [GDALWarpAppOptions]: https://gdal.org/api/gdal_utils.html#_CPPv418GDALWarpAppOptions
pub struct WarpOptions {
    c_options: *mut GDALWarpAppOptions,
}

impl WarpOptions {
    /// See [GDALWarpAppOptionsNew]; `args` are those of the `gdalwarp` program.
    ///
    /// [GDALWarpAppOptionsNew]: https://gdal.org/api/gdal_utils.html#_CPPv421GDALWarpAppOptionsNewPPcP27GDALWarpAppOptionsForBinary
    pub fn new<S: Into<Vec<u8>>, I: IntoIterator<Item = S>>(args: I) -> Result<Self> {
        let cstr_args = args
            .into_iter()
            .map(CString::new)
            .collect::<std::result::Result<Vec<_>, _>>()?;

        // The C API doesn't modify the strings; it just isn't const-correct
        let mut c_args = cstr_args
            .iter()
            .map(|x| x.as_ptr() as *mut c_char)
            .chain(std::iter::once(null_mut()))
            .collect::<Vec<_>>();

        let c_options = unsafe { gdal_sys::GDALWarpAppOptionsNew(c_args.as_mut_ptr(), null_mut()) };
        if c_options.is_null() {
            return Err(_last_null_pointer_err("GDALWarpAppOptionsNew"));
        }
        Ok(Self { c_options })
    }

    /// Returns the wrapped C pointer
    ///
    /// # Safety
    /// This method returns a raw C pointer
    pub unsafe fn c_options(&self) -> *mut GDALWarpAppOptions {
        self.c_options
    }
}

impl Drop for WarpOptions {
    fn drop(&mut self) {
        unsafe {
            gdal_sys::GDALWarpAppOptionsFree(self.c_options);
        }
    }
}

/// Warps `datasets` into a new dataset at `dest`.
/// Wraps [GDALWarp].
/// See the [program docs] for more details.
///
/// [GDALWarp]: https://gdal.org/api/gdal_utils.html#_CPPv48GDALWarpPKc12GDALDatasetHiP12GDALDatasetHPK18GDALWarpAppOptionsPi
/// [program docs]: https://gdal.org/programs/gdalwarp.html
pub fn warp<D: Borrow<Dataset>>(
    dest: &Path,
    datasets: &[D],
    options: Option<&WarpOptions>,
) -> Result<Dataset> {
    let dest = _path_to_c_string(dest)?;
    let c_options = options
        .map(|x| x.c_options as *const GDALWarpAppOptions)
        .unwrap_or(null());
    let dataset_out = unsafe {
        let mut datasets_raw: Vec<gdal_sys::GDALDatasetH> =
            datasets.iter().map(|x| x.borrow().c_dataset()).collect();
        gdal_sys::GDALWarp(
            dest.as_ptr(),
            null_mut(),
            datasets_raw.len() as c_int,
            datasets_raw.as_mut_ptr(),
            c_options,
            null_mut(),
        )
    };
    if dataset_out.is_null() {
        return Err(_last_null_pointer_err("GDALWarp"));
    }
    Ok(unsafe { Dataset::from_c_dataset(dataset_out) })
}
