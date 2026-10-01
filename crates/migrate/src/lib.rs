#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Page migration
//!
//! This module implements migrate functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/migrate.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn migrate_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn migrate_exit() {
}

// Implementation deferred.
#[no_mangle]
pub static MIGRATE_INITIALIZED: bool = false;
