#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Memory locking
//!
//! This module implements mlock functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/mlock.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn mlock_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn mlock_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static MLOCK_INITIALIZED: bool = false;
