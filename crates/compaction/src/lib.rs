#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Memory compaction
//!
//! This module implements compaction functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/compaction.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn compaction_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn compaction_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static COMPACTION_INITIALIZED: bool = false;
