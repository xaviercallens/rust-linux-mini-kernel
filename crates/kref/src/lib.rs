#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Reference counting
//!
//! This module implements kref functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel lib

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn kref_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn kref_exit() {
}

#[no_mangle]
pub static KREF_INITIALIZED: bool = false;
