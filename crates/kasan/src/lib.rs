#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Kernel Address Sanitizer
//!
//! This module implements kasan functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/kasan.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn kasan_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn kasan_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static KASAN_INITIALIZED: bool = false;
