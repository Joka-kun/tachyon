//! Portable synchronization primitives shared by store and platform modules.
//!
//! Keep target-specific atomic compatibility here so platform adapters do not depend on store.

use std::sync::atomic::Ordering;

#[cfg(any(not(target_has_atomic = "64"), test))]
struct FallbackAtomicU64(std::sync::Mutex<u64>);

#[cfg(any(not(target_has_atomic = "64"), test))]
impl FallbackAtomicU64 {
    const fn new(val: u64) -> Self {
        Self(std::sync::Mutex::new(val))
    }

    fn load(&self, _order: Ordering) -> u64 {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn store(&self, val: u64, _order: Ordering) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = val;
    }

    fn fetch_add(&self, val: u64, _order: Ordering) -> u64 {
        let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let prev = *guard;
        *guard = prev.wrapping_add(val);
        prev
    }
}

/// Drop-in `AtomicU64` wrapper that uses native `std::sync::atomic::AtomicU64`
/// when `target_has_atomic = "64"` and falls back to `Mutex<u64>` on MIPS32.
pub struct PortableAtomicU64(
    #[cfg(target_has_atomic = "64")] std::sync::atomic::AtomicU64,
    #[cfg(not(target_has_atomic = "64"))] FallbackAtomicU64,
);

impl Default for PortableAtomicU64 {
    fn default() -> Self {
        Self::new(0)
    }
}

impl PortableAtomicU64 {
    pub const fn new(val: u64) -> Self {
        #[cfg(target_has_atomic = "64")]
        {
            Self(std::sync::atomic::AtomicU64::new(val))
        }
        #[cfg(not(target_has_atomic = "64"))]
        {
            Self(FallbackAtomicU64::new(val))
        }
    }

    pub fn load(&self, order: Ordering) -> u64 {
        self.0.load(order)
    }

    pub fn store(&self, val: u64, order: Ordering) {
        self.0.store(val, order);
    }

    pub fn fetch_add(&self, val: u64, order: Ordering) -> u64 {
        self.0.fetch_add(val, order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_portable_and_fallback_atomic_u64() {
        let p = PortableAtomicU64::default();
        assert_eq!(p.load(Ordering::Acquire), 0);
        p.store(42, Ordering::Release);
        assert_eq!(p.load(Ordering::Acquire), 42);
        assert_eq!(p.fetch_add(8, Ordering::AcqRel), 42);
        assert_eq!(p.load(Ordering::Acquire), 50);

        let fb = FallbackAtomicU64::new(u64::MAX - 1);
        assert_eq!(fb.load(Ordering::Acquire), u64::MAX - 1);
        assert_eq!(fb.fetch_add(1, Ordering::AcqRel), u64::MAX - 1);
        assert_eq!(fb.load(Ordering::Acquire), u64::MAX);
        assert_eq!(fb.fetch_add(2, Ordering::AcqRel), u64::MAX);
        assert_eq!(fb.load(Ordering::Acquire), 1);
        fb.store(99, Ordering::Release);
        assert_eq!(fb.load(Ordering::Acquire), 99);
    }
}
