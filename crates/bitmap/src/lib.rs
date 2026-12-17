#![allow(clippy::pedantic)]
#![no_std]
//! Bitmap module
//!
//! Substantive kernel definitions for bitmap in the Rust Linux Mini Kernel.

use core::ffi::c_int;

/// Kernel descriptor struct for bitmap
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitmapDescriptor {
    pub bits_count: u64,
    pub flags: u32,
    pub active: bool,
}

impl BitmapDescriptor {
    pub const fn new(bits_count: u64, flags: u32) -> Self {
        Self {
            bits_count,
            flags,
            active: true,
        }
    }

    pub fn is_aligned(&self) -> bool {
        self.active && self.bits_count > 0
    }
}

/// Safe `#[no_std]` fixed-capacity kernel bitmap with bounds-checked bit operations.
///
/// Advances RunuX `ROADMAP.md` Track T1 (memory-safety evidence: zero `unsafe` in bit manipulation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelBitmap<const WORDS: usize> {
    words: [u64; WORDS],
    nbits: usize,
}

impl<const WORDS: usize> KernelBitmap<WORDS> {
    /// Compute the exact number of 64-bit words needed for `nbits` (overflow-safe).
    pub const fn words_for_bits(nbits: usize) -> usize {
        nbits.div_ceil(64)
    }

    /// Construct a zeroed bitmap for `nbits` bits, returning `None` if `nbits > WORDS * 64`.
    pub const fn new(nbits: usize) -> Option<Self> {
        if Self::words_for_bits(nbits) > WORDS {
            return None;
        }
        Some(Self {
            words: [0u64; WORDS],
            nbits,
        })
    }

    /// Bit capacity of this bitmap.
    pub const fn len(&self) -> usize {
        self.nbits
    }

    /// Return `true` when `nbits == 0`.
    pub const fn is_empty(&self) -> bool {
        self.nbits == 0
    }

    /// Set bit `idx` to 1; returns `false` if `idx >= self.nbits` (fail-closed bounds check).
    pub fn set(&mut self, idx: usize) -> bool {
        if idx >= self.nbits {
            return false;
        }
        self.words[idx / 64] |= 1u64 << (idx % 64);
        true
    }

    /// Clear bit `idx` to 0; returns `false` if `idx >= self.nbits`.
    pub fn clear(&mut self, idx: usize) -> bool {
        if idx >= self.nbits {
            return false;
        }
        self.words[idx / 64] &= !(1u64 << (idx % 64));
        true
    }

    /// Test whether bit `idx` is set; returns `None` if `idx >= self.nbits`.
    pub fn test(&self, idx: usize) -> Option<bool> {
        if idx >= self.nbits {
            return None;
        }
        Some(((self.words[idx / 64] >> (idx % 64)) & 1u64) != 0)
    }

    /// Count total set bits across `[0, self.nbits)`.
    pub fn count_ones(&self) -> usize {
        let mut total = 0usize;
        let mut w = 0usize;
        while w < WORDS {
            total += self.words[w].count_ones() as usize;
            w += 1;
        }
        total
    }

    /// Find the lowest-index unset bit in `[0, self.nbits)`, or `None` if completely full.
    pub fn find_first_zero(&self) -> Option<usize> {
        let mut w = 0usize;
        while w < WORDS {
            let inverted = !self.words[w];
            if inverted != 0 {
                let bit = w * 64 + (inverted.trailing_zeros() as usize);
                if bit < self.nbits {
                    return Some(bit);
                }
                return None;
            }
            w += 1;
        }
        None
    }
}

/// Module initialization.
///
/// # Safety
/// Must be called from kernel module initialization context with no concurrent
/// teardown of the bitmap subsystem.
#[no_mangle]
pub unsafe extern "C" fn bitmap_init() -> c_int {
    0
}

/// Module cleanup.
///
/// # Safety
/// Must be called once during kernel module teardown after all bitmap users
/// have stopped.
#[no_mangle]
pub unsafe extern "C" fn bitmap_exit() {}

#[no_mangle]
pub static BITMAP_INITIALIZED: bool = false;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitmap_descriptor_creation() {
        let desc = BitmapDescriptor::new(42, 0x1);
        assert!(desc.is_aligned());
        assert_eq!(desc.bits_count, 42);
    }

    #[test]
    fn test_bitmap_descriptor_inactive() {
        let mut desc = BitmapDescriptor::new(0, 0x0);
        desc.active = false;
        assert!(!desc.is_aligned());
    }

    #[test]
    fn test_bitmap_init() {
        // SAFETY: Direct invocation of C-ABI module init in test runner
        unsafe {
            assert_eq!(bitmap_init(), 0);
        }
    }

    #[test]
    fn test_kernel_bitmap_set_clear_find_and_bounds_negative_controls() {
        assert!(KernelBitmap::<1>::new(65).is_none());
        let mut bm = KernelBitmap::<2>::new(70).expect("70 bits fits in 2x64=128 bits");
        assert_eq!(bm.len(), 70);
        assert_eq!(bm.count_ones(), 0);
        assert_eq!(bm.find_first_zero(), Some(0));

        assert!(bm.set(0));
        assert!(bm.set(63));
        assert!(bm.set(64));
        assert!(bm.set(69));
        // Out-of-bounds fail-closed negative controls
        assert!(!bm.set(70));
        assert!(!bm.clear(70));
        assert_eq!(bm.test(70), None);

        assert_eq!(bm.test(64), Some(true));
        assert_eq!(bm.count_ones(), 4);
        assert_eq!(bm.find_first_zero(), Some(1));

        assert!(bm.clear(64));
        assert_eq!(bm.test(64), Some(false));
        assert_eq!(bm.count_ones(), 3);

        // Fill all 70 bits and confirm find_first_zero stops at nbits (does not leak into unused bits 70..127)
        for i in 0..70 {
            assert!(bm.set(i));
        }
        assert_eq!(bm.count_ones(), 70);
        assert_eq!(bm.find_first_zero(), None);
    }
}
