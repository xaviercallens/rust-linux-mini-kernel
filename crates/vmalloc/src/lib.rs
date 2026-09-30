#![no_std]
#![deny(clippy::all)]
#![warn(clippy::pedantic)]

//! Virtual memory allocator
//!
//! This module implements vmalloc functionality for the Rust Linux Mini Kernel.
//! Based on Linux kernel mm/vmalloc.c

use core::ffi::c_int;

/// Module initialization
#[no_mangle]
/// # Safety
/// Caller must ensure safety preconditions.
pub unsafe extern "C" fn vmalloc_init() -> c_int {
    0
}

/// Module cleanup
#[no_mangle]
/// # Safety
/// Caller must ensure safety preconditions.
pub unsafe extern "C" fn vmalloc_exit() {
}

// Exports for FFI compatibility
#[no_mangle]
pub static VMALLOC_INITIALIZED: bool = false;

/// Allocate virtually contiguous memory.
///
/// # Safety
/// The caller must ensure that the allocated memory is initialized before use
/// and released via `vfree`.
#[no_mangle]
pub unsafe extern "C" fn vmalloc(size: usize) -> *mut core::ffi::c_void {
    if size == 0 {
        return core::ptr::null_mut();
    }
    // SAFETY: size is verified non-zero before calling C allocator.
    unsafe { libc::malloc(size) }
}

/// Free virtually contiguous memory allocated with `vmalloc`.
///
/// # Safety
/// `addr` must point to memory returned by `vmalloc`, or be null / sentinel.
#[no_mangle]
pub unsafe extern "C" fn vfree(addr: *mut core::ffi::c_void) {
    if addr.is_null() || addr as usize == 1 {
        return;
    }
    // SAFETY: addr is verified non-null and not the sentinel pointer.
    unsafe { libc::free(addr) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_exit() {
        // SAFETY: Exercising module lifecycle and memory allocator functions in test harness.
        unsafe {
            assert_eq!(vmalloc_init(), 0);
            vmalloc_exit();
            let ptr = vmalloc(1024);
            assert!(!ptr.is_null());
            vfree(ptr);
            vfree(1 as *mut core::ffi::c_void);
            vfree(core::ptr::null_mut());
        }
    }
}
