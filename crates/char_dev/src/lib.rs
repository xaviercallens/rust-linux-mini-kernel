#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Character device operations
//!
//! This module implements char_dev functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel fs

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn char_dev_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn char_dev_exit() {
}

#[no_mangle]
pub static CHAR_DEV_INITIALIZED: bool = false;
