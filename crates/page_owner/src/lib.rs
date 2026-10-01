#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Page ownership tracking
//!
//! This module implements page_owner functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/page_owner.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn page_owner_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn page_owner_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static PAGE_OWNER_INITIALIZED: bool = false;
