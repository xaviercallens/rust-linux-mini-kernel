# RunuX reuse inventory

What can be reused from this repository in the RunuX kernel, measured on commit
`2813b68` with rustc 1.97.1 and Lean `v4.29.1` (from `specs/lean4/lean-toolchain`).

## Crates

| Crate | Lines in `src/lib.rs` | `unsafe` (code) | `#![no_std]`, builds for `x86_64-unknown-none` | `cargo test -p` | Content | Reuse |
|---|---:|---:|---|---|---|---|
| `driver_pci_core` | 232 | 5 | yes | **fails to compile** (E0425) | ID types, config-read trait, small GPU ID table; init/exit are stubs | already in RunuX |
| `driver_pci_access` | 247 | 9 | yes | **fails to compile** (E0425) | real `0xCF8`/`0xCFC` access and 32-bit BAR sizing; `pci_read_config` always targets 00:00.0 | already in RunuX |
| `driver_pci_probe` | 155 | 7 | yes | 3 passed (1 unit, 2 replay) | real flat bus scan; `pci_probe_device` is a mock | already in RunuX |
| `iommu_vtd` | 311 | 0 | yes | 4 passed | in-memory model; no hardware registers or page-table walk | not as is (defects 1-3) |
| `gpu_memory` | 160 | 0 | yes | 3 passed | fixed table of 512 descriptors; no memory is allocated or copied | bookkeeping idea only (defect 4) |
| `gpu_scheduler` | 117 | 0 | yes | 1 passed | MIG partition table with overlap checks; does not schedule anything | partition check is reusable |
| `gpu_ioctl` | 119 | 0 | yes | 1 passed | dispatcher with invented physical addresses; no user pointers, no hardware | no (defect 5) |
| `gpu_types` (dependency) | 339 | 0 | yes | 5 passed | `repr(C)` types, checked DMA bounds, ring index, fence counter | DMA bounds check and ring index are reusable |
| `drm_core` (dependency) | 167 | 0 | yes | 2 passed | software ring buffer and fence counter | ring buffer is reusable |

The `unsafe` column counts the keyword after removing `//` comments, so it
includes `unsafe fn` declarations and uses in tests.

The two compile failures have one cause: the `#[cfg(test)]` module calls
`driver_pci_*_init` without importing it.

### PCI crates and RunuX

RunuX (`xaviercallens/runux`, commit `b9873bb`) already carries these three
crates. Its copies differ by having removed the `*_init` / `*_exit` stubs and
their tests, and by adding tests for `pci_enumerate`. There is nothing to copy
from here to there.

## Defects confirmed by test

Each is asserted by a probe test below; all five probes pass, meaning the
behaviour is present.

1. `IommuDomain::map_page` checks the **IOVA** against the domain's allowed slot,
   not the host physical address. Any `hpa` below `0xFFFF_8000_0000_0000` is
   accepted. That constant is a virtual-address boundary, so comparing physical
   addresses with it does not protect kernel memory.
2. The same IOVA can be mapped twice.
3. `VtdContextEntry::configure` puts the domain ID in the low qword and the table
   pointer in the high qword. The VT-d legacy format is the other way round.
4. `HmmManager::map_page` rejects a repeated virtual address but lets two virtual
   addresses share one physical frame.
5. `DRM_IOCTL_EXECBUFFER` advances the fence at submission, so
   `DRM_IOCTL_SYNC_FENCE` reports completion before the packet is consumed.

## Lean: `specs/lean4/MVK/Phase13/GpuCompute.lean`

- `lake build MVK.Phase13.GpuCompute` succeeds.
- No `sorry`, `admit`, `axiom` or `native_decide` in the file (the word `sorry`
  appears once, in the header comment).
- `#print axioms` reports no axiom dependency for any of the 8 theorems.
- The theorems are about a model over `Nat`. Nothing connects them to the Rust
  code: defects 1-5 coexist with a successful build. Theorem 13.2 is about a
  transaction's `target_addr`; it says nothing about the address an IOVA
  translates to. Theorems 13.5-13.7 are `Nat.mod_lt` and `Nat.le_trans`.

## Reproduce

From the repository root:

```bash
for c in iommu_vtd gpu_memory gpu_scheduler gpu_ioctl driver_pci_core \
         driver_pci_access driver_pci_probe gpu_types drm_core; do
  echo "== $c"
  wc -l crates/$c/src/lib.rs
  cat $(find crates/$c -name '*.rs') | sed 's@//.*@@' | grep -ow unsafe | wc -l
  cargo test -p $c
  cargo build -p $c --target x86_64-unknown-none
done
```

Lean (the axiom check writes its input to a temporary file):

```bash
cd specs/lean4
lake build MVK.Phase13.GpuCompute
grep -nwE 'sorry|admit|axiom|native_decide' MVK/Phase13/GpuCompute.lean
f=$(mktemp --suffix=.lean)
{ echo 'import MVK.Phase13.GpuCompute'
  for t in $(grep -oP '^theorem \K\w+' MVK/Phase13/GpuCompute.lean); do
    echo "#print axioms MVK.Phase13.GpuCompute.$t"
  done; } > "$f"
lake env lean "$f"
```

Probe tests: create a `probe/` directory at the repository root (do not commit
it) with an empty `src/lib.rs` and the two files below, then run
`cargo test` inside it.

`probe/Cargo.toml`:

```toml
[package]
name = "probe"
version = "0.0.0"
edition = "2021"
[dependencies]
iommu_vtd = { path = "../crates/iommu_vtd" }
gpu_memory = { path = "../crates/gpu_memory" }
gpu_types = { path = "../crates/gpu_types" }
drm_core = { path = "../crates/drm_core" }
gpu_ioctl = { path = "../crates/gpu_ioctl" }
[workspace]
```

`probe/tests/p.rs`:

```rust
use gpu_ioctl::*;
#[test]
fn hpa_is_not_checked_against_slot() {
    let mut d = iommu_vtd::IommuDomain::new(1, 1, 0x1000_0000, 0x10_0000).unwrap();
    assert_eq!(d.map_page(0x1000_0000, 0x10_0000, true), Ok(()));
}
#[test]
fn same_iova_mapped_twice() {
    let mut d = iommu_vtd::IommuDomain::new(1, 1, 0x1000_0000, 0x10_0000).unwrap();
    assert!(d.map_page(0x1000_0000, 0x2000, true).is_ok() && d.map_page(0x1000_0000, 0x3000, true).is_ok());
}
#[test]
fn context_entry_layout_is_swapped() {
    let mut c = iommu_vtd::VtdContextEntry::empty();
    c.configure(42, 0x2000_0000);
    // VT-d legacy format: table pointer in the low qword, domain id in high bits 23:8.
    assert_eq!((c.lower, c.upper), (0x2a01, 0x2000_0000));
}
#[test]
fn two_vaddrs_share_one_frame() {
    let mut h = gpu_memory::HmmManager::new();
    let l = gpu_types::PageLocation::HostRam;
    assert!(h.map_page(0x1000, 0x9000, l, true).is_ok() && h.map_page(0x2000, 0x9000, l, true).is_ok());
}
#[test]
fn fence_is_complete_at_submission() {
    let mut h = gpu_memory::HmmManager::new();
    let mut r = drm_core::DrmRingBuffer::<4>::new().unwrap();
    let mut n = RenderNode::new(&mut h, &mut r, 1);
    let f = n.ioctl(DRM_IOCTL_EXECBUFFER, 0x1000, 64).unwrap();
    assert_eq!(n.ioctl(DRM_IOCTL_SYNC_FENCE, f, 0), Ok(0));
    assert!(r.consume().is_some()); // the packet was never consumed before the fence reported done
}
```
