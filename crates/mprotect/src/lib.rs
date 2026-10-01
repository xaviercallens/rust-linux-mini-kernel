#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Memory protection
//!
//! This module implements mprotect functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/mprotect.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn mprotect_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn mprotect_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static MPROTECT_INITIALIZED: bool = false;
