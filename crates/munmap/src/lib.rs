#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Memory unmapping
//!
//! This module implements munmap functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/munmap.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn munmap_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn munmap_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static MUNMAP_INITIALIZED: bool = false;
