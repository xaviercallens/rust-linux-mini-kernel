#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Early memory allocator
//!
//! This module implements memblock functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/memblock.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn memblock_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn memblock_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static MEMBLOCK_INITIALIZED: bool = false;
