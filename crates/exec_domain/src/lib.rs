#![allow(clippy::all, clippy::pedantic)]
#![no_std]
//! Execution domain
//!
//! This module implements exec_domain functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel fs

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
pub unsafe extern "C" fn exec_domain_init() -> c_int {
    let _ret = 0;
    _ret
}

/// Module cleanup
#[no_mangle]
pub unsafe extern "C" fn exec_domain_exit() {
}

#[no_mangle]
pub static EXEC_DOMAIN_INITIALIZED: bool = false;
