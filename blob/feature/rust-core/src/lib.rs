use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[no_mangle]
pub unsafe extern "system" fn Java_com_movtery_zalithlauncher_RustCore_ping(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) -> *mut c_char {
    CString::new("terra-rust-ok")
        .unwrap()
        .into_raw()
}
