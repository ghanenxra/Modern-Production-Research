/// Wraps a value aligned to a 64-byte cache line to prevent false sharing.
#[repr(align(64))]
#[derive(Debug, Default)]
pub struct CachePadded<T>(pub T);

impl<T> CachePadded<T> {
    pub const fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T> std::ops::Deref for CachePadded<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub mod backpressure;
pub mod cache;
pub mod concurrency;
pub mod load_shedding;
pub mod rate_limit;
pub mod resilience;
pub mod routing;
pub mod runtime;
pub mod telemetry;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    #[test]
    fn cache_padded_atomic_is_64_byte_aligned() {
        assert_eq!(std::mem::align_of::<CachePadded<AtomicU64>>(), 64);
        assert!(std::mem::size_of::<CachePadded<AtomicU64>>() >= 64);
    }
}
