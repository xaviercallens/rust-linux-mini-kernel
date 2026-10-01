#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Kernel object infrastructure
//!
//! This module implements kobject functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel lib

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn kobject_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn kobject_exit() {
}

#[no_mangle]
pub static KOBJECT_INITIALIZED: bool = false;
