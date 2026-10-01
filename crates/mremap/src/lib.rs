#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Memory remapping
//!
//! This module implements mremap functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/mremap.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn mremap_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn mremap_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static MREMAP_INITIALIZED: bool = false;
